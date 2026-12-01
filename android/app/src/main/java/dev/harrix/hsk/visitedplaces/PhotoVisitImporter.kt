package dev.harrix.hsk.visitedplaces

import android.content.Context
import android.provider.MediaStore
import androidx.exifinterface.media.ExifInterface
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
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
        val processed: Int,
        val total: Int,
        val cancelled: Boolean,
    )

    data class Progress(
        val processed: Int,
        val total: Int,
        val accepted: Int,
        val skipped: Int,
        val elapsedMs: Long,
    )

    suspend fun scanAll(
        isCancelled: () -> Boolean = { false },
        onProgress: (Progress) -> Unit = {},
    ): Result = withContext(Dispatchers.IO) {
        // Rebuild photos layer from EXIF so precision / filter changes apply cleanly.
        // suppressed_cell rows are kept so manually deleted photo points stay off the map.
        database.clearSource(VisitSource.Photos)
        val suppressed = database.suppressedCellIds(VisitSource.Photos)
        val runId = database.beginImportRun(VisitSource.Photos)
        val startedAt = System.currentTimeMillis()
        var accepted = 0
        var skipped = 0
        var processed = 0
        var total = 0
        var cancelled = false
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
                total = cursor.count.coerceAtLeast(0)
                onProgress(
                    Progress(
                        processed = 0,
                        total = total,
                        accepted = 0,
                        skipped = 0,
                        elapsedMs = 0L,
                    ),
                )
                val idIdx = cursor.getColumnIndexOrThrow(MediaStore.Images.Media._ID)
                val takenIdx = cursor.getColumnIndexOrThrow(MediaStore.Images.Media.DATE_TAKEN)
                val addedIdx = cursor.getColumnIndexOrThrow(MediaStore.Images.Media.DATE_ADDED)
                while (cursor.moveToNext()) {
                    if (isCancelled()) {
                        cancelled = true
                        break
                    }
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
                        val cellId = Geohash.encode(coords.first, coords.second)
                        if (cellId in suppressed) {
                            skipped++
                        } else {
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
                    processed++
                    if (processed == 1 || processed == total || processed % PROGRESS_EVERY == 0) {
                        onProgress(
                            Progress(
                                processed = processed,
                                total = total,
                                accepted = accepted,
                                skipped = skipped,
                                elapsedMs = System.currentTimeMillis() - startedAt,
                            ),
                        )
                    }
                }
            }
        onProgress(
            Progress(
                processed = processed,
                total = total.coerceAtLeast(processed),
                accepted = accepted,
                skipped = skipped,
                elapsedMs = System.currentTimeMillis() - startedAt,
            ),
        )
        if (!cancelled) {
            preferences.lastPhotoScanMs = System.currentTimeMillis()
        }
        database.finishImportRun(
            runId,
            accepted,
            skipped,
            if (cancelled) "mediastore-cancelled" else "mediastore",
        )
        Result(
            accepted = accepted,
            skipped = skipped,
            processed = processed,
            total = total.coerceAtLeast(processed),
            cancelled = cancelled,
        )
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

    companion object {
        private const val PROGRESS_EVERY = 20
    }
}
