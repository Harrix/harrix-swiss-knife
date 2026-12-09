package dev.harrix.hsk.visitedplaces

import android.database.sqlite.SQLiteDatabase

/** Explicit thinning of dense Live GPS jitter into a spaced walking trail. */
internal object VisitedPlacesLiveTrail {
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
