package dev.harrix.hsk.visitedplaces

import android.content.Context
import android.database.Cursor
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
        val already: Int,
        val processed: Int,
        val total: Int,
        val cancelled: Boolean,
    )

    data class Progress(
        val processed: Int,
        val total: Int,
        val accepted: Int,
        val skipped: Int,
        val already: Int,
        val elapsedMs: Long,
    )

    private data class Counters(
        var accepted: Int = 0,
        var skipped: Int = 0,
        var already: Int = 0,
        var processed: Int = 0,
    )

    /**
     * Incremental MediaStore scan: already-seen image ids are skipped without EXIF work.
     *
     * Does not clear the Photos layer. Deleted/suppressed cells stay suppressed; only new
     * (or never-finished) images are examined.
     */
    suspend fun scanAll(
        isCancelled: () -> Boolean = { false },
        onProgress: (Progress) -> Unit = {},
    ): Result = withContext(Dispatchers.IO) {
        val suppressed = database.suppressedCellIds(VisitSource.Photos)
        val known = database.knownPhotoMediaIds().toMutableSet()
        val runId = database.beginImportRun(VisitSource.Photos)
        val startedAt = System.currentTimeMillis()
        val counters = Counters()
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
                emitProgress(onProgress, counters, total, startedAt)
                val idIdx = cursor.getColumnIndexOrThrow(MediaStore.Images.Media._ID)
                val takenIdx = cursor.getColumnIndexOrThrow(MediaStore.Images.Media.DATE_TAKEN)
                val addedIdx = cursor.getColumnIndexOrThrow(MediaStore.Images.Media.DATE_ADDED)
                while (!cancelled && cursor.moveToNext()) {
                    if (isCancelled()) {
                        cancelled = true
                    } else {
                        processRow(
                            cursor = cursor,
                            idIdx = idIdx,
                            takenIdx = takenIdx,
                            addedIdx = addedIdx,
                            known = known,
                            suppressed = suppressed,
                            counters = counters,
                        )
                        if (
                            counters.processed == 1 ||
                            counters.processed == total ||
                            counters.processed % PROGRESS_EVERY == 0
                        ) {
                            emitProgress(onProgress, counters, total, startedAt)
                        }
                    }
                }
            }
        emitProgress(onProgress, counters, total.coerceAtLeast(counters.processed), startedAt)
        if (!cancelled) {
            preferences.lastPhotoScanMs = System.currentTimeMillis()
        }
        database.finishImportRun(
            runId,
            counters.accepted,
            counters.skipped + counters.already,
            if (cancelled) {
                "mediastore-incremental-cancelled"
            } else {
                "mediastore-incremental"
            },
        )
        Result(
            accepted = counters.accepted,
            skipped = counters.skipped,
            already = counters.already,
            processed = counters.processed,
            total = total.coerceAtLeast(counters.processed),
            cancelled = cancelled,
        )
    }

    private fun processRow(
        cursor: Cursor,
        idIdx: Int,
        takenIdx: Int,
        addedIdx: Int,
        known: MutableSet<Long>,
        suppressed: Set<String>,
        counters: Counters,
    ) {
        val id = cursor.getLong(idIdx)
        counters.processed++
        if (id in known) {
            counters.already++
            return
        }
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
            counters.skipped++
            database.markPhotoScanned(id)
        } else {
            val cellId = Geohash.encode(coords.first, coords.second)
            if (cellId in suppressed) {
                counters.skipped++
                database.markPhotoScanned(id)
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
                counters.accepted++
            }
        }
        known += id
    }

    private fun emitProgress(
        onProgress: (Progress) -> Unit,
        counters: Counters,
        total: Int,
        startedAt: Long,
    ) {
        onProgress(
            Progress(
                processed = counters.processed,
                total = total,
                accepted = counters.accepted,
                skipped = counters.skipped,
                already = counters.already,
                elapsedMs = System.currentTimeMillis() - startedAt,
            ),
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
