package dev.harrix.hsk.visitedplaces

import android.database.sqlite.SQLiteDatabase

/** SQLite helpers for photo shoot history (`photo_hit`) filtered by period. */
internal object VisitedPlacesPhotoHits {
    fun ensureTakenIndexes(db: SQLiteDatabase) {
        db.execSQL(
            "CREATE INDEX IF NOT EXISTS idx_photo_hit_taken ON photo_hit(taken_ms)",
        )
        db.execSQL(
            "CREATE INDEX IF NOT EXISTS idx_photo_hit_cell_taken ON photo_hit(cell_id, taken_ms)",
        )
    }

    /**
     * Photos cells that have at least one hit in `[startMs, endExclusiveMs)`.
     *
     * Counts and first/last times are scoped to that period.
     */
    fun listCellsForPeriod(
        db: SQLiteDatabase,
        startMs: Long,
        endExclusiveMs: Long,
    ): List<VisitedCell> {
        db
            .rawQuery(
                """
                SELECT
                  c.cell_id,
                  c.lat,
                  c.lng,
                  c.manual,
                  MIN(h.taken_ms) AS period_first,
                  MAX(h.taken_ms) AS period_last,
                  COUNT(h.media_id) AS period_count
                FROM visited_cell c
                INNER JOIN photo_hit h ON h.cell_id = c.cell_id
                WHERE c.source = ?
                  AND h.taken_ms >= ?
                  AND h.taken_ms < ?
                GROUP BY c.cell_id
                ORDER BY period_last DESC
                """.trimIndent(),
                arrayOf(
                    VisitSource.Photos.storageKey,
                    startMs.toString(),
                    endExclusiveMs.toString(),
                ),
            ).use { cursor ->
                val out = mutableListOf<VisitedCell>()
                while (cursor.moveToNext()) {
                    out +=
                        VisitedCell(
                            cellId = cursor.getString(cursor.getColumnIndexOrThrow("cell_id")),
                            source = VisitSource.Photos,
                            lat = cursor.getDouble(cursor.getColumnIndexOrThrow("lat")),
                            lng = cursor.getDouble(cursor.getColumnIndexOrThrow("lng")),
                            visitCount = cursor.getInt(cursor.getColumnIndexOrThrow("period_count")),
                            totalDwellMs = 0L,
                            firstSeenMs = cursor.getLong(cursor.getColumnIndexOrThrow("period_first")),
                            lastSeenMs = cursor.getLong(cursor.getColumnIndexOrThrow("period_last")),
                            manual = cursor.getInt(cursor.getColumnIndexOrThrow("manual")) != 0,
                        )
                }
                return out
            }
    }

    fun listForCell(
        db: SQLiteDatabase,
        cellId: String,
    ): List<PhotoHit> {
        db
            .query(
                "photo_hit",
                arrayOf("media_id", "cell_id", "taken_ms"),
                "cell_id = ?",
                arrayOf(cellId),
                null,
                null,
                "taken_ms DESC",
            ).use { cursor ->
                return readHits(cursor)
            }
    }

    fun listForCellInPeriod(
        db: SQLiteDatabase,
        cellId: String,
        startMs: Long,
        endExclusiveMs: Long,
    ): List<PhotoHit> {
        db
            .query(
                "photo_hit",
                arrayOf("media_id", "cell_id", "taken_ms"),
                "cell_id = ? AND taken_ms >= ? AND taken_ms < ?",
                arrayOf(cellId, startMs.toString(), endExclusiveMs.toString()),
                null,
                null,
                "taken_ms DESC",
            ).use { cursor ->
                return readHits(cursor)
            }
    }

    fun listDaySummaries(db: SQLiteDatabase): List<PhotoDaySummary> {
        val byDay = linkedMapOf<Long, Pair<Int, MutableSet<String>>>()
        db
            .query(
                "photo_hit",
                arrayOf("cell_id", "taken_ms"),
                null,
                null,
                null,
                null,
                "taken_ms DESC",
            ).use { cursor ->
                while (cursor.moveToNext()) {
                    val cellId = cursor.getString(0)
                    val takenMs = cursor.getLong(1)
                    val dayStart = VisitDay.startOfDay(takenMs)
                    val entry = byDay.getOrPut(dayStart) { 0 to mutableSetOf() }
                    entry.second += cellId
                    byDay[dayStart] = (entry.first + 1) to entry.second
                }
            }
        return byDay.map { (dayStart, stats) ->
            PhotoDaySummary(
                dayStartMs = dayStart,
                hitCount = stats.first,
                cellCount = stats.second.size,
            )
        }
    }

    private fun readHits(cursor: android.database.Cursor): List<PhotoHit> {
        val out = mutableListOf<PhotoHit>()
        while (cursor.moveToNext()) {
            out +=
                PhotoHit(
                    mediaId = cursor.getLong(cursor.getColumnIndexOrThrow("media_id")),
                    cellId = cursor.getString(cursor.getColumnIndexOrThrow("cell_id")),
                    takenMs = cursor.getLong(cursor.getColumnIndexOrThrow("taken_ms")),
                )
        }
        return out
    }
}

/** One calendar day that has at least one photo hit. */
data class PhotoDaySummary(
    val dayStartMs: Long,
    val hitCount: Int,
    val cellCount: Int,
)
