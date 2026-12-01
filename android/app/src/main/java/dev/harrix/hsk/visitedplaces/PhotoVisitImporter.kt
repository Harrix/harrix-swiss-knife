package dev.harrix.hsk.visitedplaces

import android.content.Context
import android.provider.MediaStore
import androidx.exifinterface.media.ExifInterface
import java.io.IOException

/** Scans MediaStore images with GPS EXIF into `source=photos` cells. */
class PhotoVisitImporter(
    private val context: Context,
    private val database: VisitedPlacesDatabase,
    private val preferences: VisitedPlacesPreferences,
) {
    data class Result(
        val accepted: Int,
        val skipped: Int,
    )

    fun scanAll(): Result {
        // Rebuild photos layer from EXIF so precision / filter changes apply cleanly.
        database.clearSource(VisitSource.Photos)
        val runId = database.beginImportRun(VisitSource.Photos)
        val result =
            database.withTransaction {
                var accepted = 0
                var skipped = 0
                val projection =
                    arrayOf(
                        MediaStore.Images.Media._ID,
                        MediaStore.Images.Media.DATE_TAKEN,
                        MediaStore.Images.Media.DATE_ADDED,
                    )
                context.contentResolver
                    .query(
                        MediaStore.Images.Media.EXTERNAL_CONTENT_URI,
                        projection,
                        null,
                        null,
                        "${MediaStore.Images.Media.DATE_TAKEN} DESC",
                    )?.use { cursor ->
                        val idIdx = cursor.getColumnIndexOrThrow(MediaStore.Images.Media._ID)
                        val takenIdx = cursor.getColumnIndexOrThrow(MediaStore.Images.Media.DATE_TAKEN)
                        val addedIdx = cursor.getColumnIndexOrThrow(MediaStore.Images.Media.DATE_ADDED)
                        while (cursor.moveToNext()) {
                            val id = cursor.getLong(idIdx)
                            val uri =
                                android.content.ContentUris.withAppendedId(
                                    MediaStore.Images.Media.EXTERNAL_CONTENT_URI,
                                    id,
                                )
                            val taken = cursor.getLong(takenIdx)
                            val addedSec = cursor.getLong(addedIdx)
                            val timeMs =
                                when {
                                    taken > 0L -> taken
                                    addedSec > 0L -> addedSec * 1000L
                                    else -> System.currentTimeMillis()
                                }
                            val coords = readExifLatLng(uri)
                            if (coords == null) {
                                skipped++
                            } else {
                                val cellId =
                                    database.upsertVisit(
                                        source = VisitSource.Photos,
                                        latitude = coords.first,
                                        longitude = coords.second,
                                        timeMs = timeMs,
                                        visitIncrement = 1,
                                    )
                                database.insertPhotoHit(
                                    mediaId = id,
                                    cellId = cellId,
                                    takenMs = timeMs,
                                )
                                accepted++
                            }
                        }
                    }
                Result(accepted = accepted, skipped = skipped)
            }
        preferences.lastPhotoScanMs = System.currentTimeMillis()
        database.finishImportRun(runId, result.accepted, result.skipped, "mediastore")
        return result
    }

    private fun readExifLatLng(uri: android.net.Uri): Pair<Double, Double>? {
        return try {
            context.contentResolver.openInputStream(uri)?.use { stream ->
                val exif = ExifInterface(stream)
                val latLong = FloatArray(2)
                if (!exif.getLatLong(latLong)) {
                    return null
                }
                val lat = latLong[0].toDouble()
                val lng = latLong[1].toDouble()
                if (lat == 0.0 && lng == 0.0) {
                    null
                } else {
                    lat to lng
                }
            }
        } catch (_: IOException) {
            null
        } catch (_: SecurityException) {
            null
        }
    }
}
