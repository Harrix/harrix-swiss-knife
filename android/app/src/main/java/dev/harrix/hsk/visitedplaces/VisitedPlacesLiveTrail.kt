package dev.harrix.hsk.visitedplaces

import android.content.ContentValues
import android.database.sqlite.SQLiteDatabase

/** One-shot thinning of dense Live GPS jitter into a spaced walking trail. */
internal object VisitedPlacesLiveTrail {
    private const val MetaLiveTrailThinned = "live_trail_thinned_v7"

    fun ensureThinned(db: SQLiteDatabase) {
        db.execSQL(
            """
            CREATE TABLE IF NOT EXISTS meta_flag (
              key TEXT PRIMARY KEY NOT NULL,
              value INTEGER NOT NULL
            )
            """.trimIndent(),
        )
        db
            .rawQuery(
                "SELECT value FROM meta_flag WHERE key = ? LIMIT 1",
                arrayOf(MetaLiveTrailThinned),
            ).use { cursor ->
                if (cursor.moveToFirst() && cursor.getInt(0) == 1) {
                    return
                }
            }
        thin(db, LocationSampleFilter.MinMoveMeters)
        val values =
            ContentValues().apply {
                put("key", MetaLiveTrailThinned)
                put("value", 1)
            }
        db.insertWithOnConflict("meta_flag", null, values, SQLiteDatabase.CONFLICT_REPLACE)
    }

    fun thin(
        db: SQLiteDatabase,
        minMoveMeters: Double,
    ): Int {
        val cells = mutableListOf<VisitedCell>()
        db
            .query(
                "visited_cell",
                null,
                "source = ?",
                arrayOf(VisitSource.Live.storageKey),
                null,
                null,
                "first_seen_ms ASC",
            ).use { cursor ->
                while (cursor.moveToNext()) {
                    cells +=
                        VisitedCell(
                            cellId = cursor.getString(cursor.getColumnIndexOrThrow("cell_id")),
                            source = VisitSource.Live,
                            lat = cursor.getDouble(cursor.getColumnIndexOrThrow("lat")),
                            lng = cursor.getDouble(cursor.getColumnIndexOrThrow("lng")),
                            visitCount = cursor.getInt(cursor.getColumnIndexOrThrow("visit_count")),
                            totalDwellMs =
                            cursor.getLong(cursor.getColumnIndexOrThrow("total_dwell_ms")),
                            firstSeenMs =
                            cursor.getLong(cursor.getColumnIndexOrThrow("first_seen_ms")),
                            lastSeenMs = cursor.getLong(cursor.getColumnIndexOrThrow("last_seen_ms")),
                            manual = cursor.getInt(cursor.getColumnIndexOrThrow("manual")) != 0,
                        )
                }
            }
        if (cells.isEmpty()) {
            return 0
        }
        val keepIds = linkedSetOf<String>()
        var lastKept: VisitedCell? = null
        for (cell in cells) {
            val previous = lastKept
            val farEnough =
                previous == null ||
                    Geohash.haversineMeters(
                        previous.lat,
                        previous.lng,
                        cell.lat,
                        cell.lng,
                    ) >= minMoveMeters
            if (cell.manual || farEnough) {
                keepIds += cell.cellId
                lastKept = cell
            }
        }
        val deleteIds = cells.map { it.cellId }.filterNot { it in keepIds }
        if (deleteIds.isEmpty()) {
            return 0
        }
        db.beginTransaction()
        try {
            for (cellId in deleteIds) {
                db.delete("live_hit", "cell_id = ?", arrayOf(cellId))
                db.delete(
                    "visited_cell",
                    "cell_id = ? AND source = ?",
                    arrayOf(cellId, VisitSource.Live.storageKey),
                )
            }
            db.setTransactionSuccessful()
        } finally {
            db.endTransaction()
        }
        return deleteIds.size
    }
}
