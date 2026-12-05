package dev.harrix.hsk.visitedplaces

import android.content.ContentValues
import android.database.sqlite.SQLiteDatabase

/** SQLite helpers for Live sample history (`live_hit`). */
internal object VisitedPlacesLiveHits {
    fun createTable(db: SQLiteDatabase) {
        db.execSQL(
            """
            CREATE TABLE IF NOT EXISTS live_hit (
              id INTEGER PRIMARY KEY AUTOINCREMENT,
              cell_id TEXT NOT NULL,
              time_ms INTEGER NOT NULL,
              manual INTEGER NOT NULL DEFAULT 0
            )
            """.trimIndent(),
        )
        db.execSQL(
            "CREATE INDEX IF NOT EXISTS idx_live_hit_cell_time ON live_hit(cell_id, time_ms DESC)",
        )
        db.execSQL(
            "CREATE INDEX IF NOT EXISTS idx_live_hit_time ON live_hit(time_ms DESC)",
        )
    }

    fun backfillFromCells(db: SQLiteDatabase) {
        db.execSQL(
            """
            INSERT INTO live_hit (cell_id, time_ms, manual)
            SELECT cell_id, first_seen_ms, manual
            FROM visited_cell
            WHERE source = 'live'
            """.trimIndent(),
        )
        db.execSQL(
            """
            INSERT INTO live_hit (cell_id, time_ms, manual)
            SELECT cell_id, last_seen_ms, manual
            FROM visited_cell
            WHERE source = 'live' AND last_seen_ms > first_seen_ms
            """.trimIndent(),
        )
    }

    fun insert(
        db: SQLiteDatabase,
        cellId: String,
        timeMs: Long,
        manual: Boolean,
    ) {
        val values =
            ContentValues().apply {
                put("cell_id", cellId)
                put("time_ms", timeMs)
                put("manual", if (manual) 1 else 0)
            }
        db.insert("live_hit", null, values)
    }

    fun listForCell(
        db: SQLiteDatabase,
        cellId: String,
    ): List<LiveHit> {
        db
            .query(
                "live_hit",
                arrayOf("id", "cell_id", "time_ms", "manual"),
                "cell_id = ?",
                arrayOf(cellId),
                null,
                null,
                "time_ms DESC",
            ).use { cursor ->
                val out = mutableListOf<LiveHit>()
                while (cursor.moveToNext()) {
                    out +=
                        LiveHit(
                            id = cursor.getLong(cursor.getColumnIndexOrThrow("id")),
                            cellId = cursor.getString(cursor.getColumnIndexOrThrow("cell_id")),
                            timeMs = cursor.getLong(cursor.getColumnIndexOrThrow("time_ms")),
                            manual = cursor.getInt(cursor.getColumnIndexOrThrow("manual")) != 0,
                        )
                }
                return out
            }
    }

    fun listDaySummaries(db: SQLiteDatabase): List<LiveDaySummary> {
        val byDay = linkedMapOf<Long, Pair<Int, MutableSet<String>>>()
        db
            .query(
                "live_hit",
                arrayOf("cell_id", "time_ms"),
                null,
                null,
                null,
                null,
                "time_ms DESC",
            ).use { cursor ->
                while (cursor.moveToNext()) {
                    val cellId = cursor.getString(0)
                    val timeMs = cursor.getLong(1)
                    val dayStart = VisitDay.startOfDay(timeMs)
                    val entry = byDay.getOrPut(dayStart) { 0 to mutableSetOf() }
                    entry.second += cellId
                    byDay[dayStart] = (entry.first + 1) to entry.second
                }
            }
        return byDay.map { (dayStart, stats) ->
            LiveDaySummary(
                dayStartMs = dayStart,
                hitCount = stats.first,
                cellCount = stats.second.size,
            )
        }
    }

    fun listCellsForDay(
        db: SQLiteDatabase,
        dayStartMs: Long,
        dayEndMs: Long,
    ): List<VisitedCell> = listCellsForPeriod(db, dayStartMs, dayEndMs)

    /**
     * Live cells that have at least one hit in `[startMs, endExclusiveMs)`.
     *
     * `firstSeenMs` / `lastSeenMs` / `visitCount` are scoped to that period so a single-day
     * trail order matches the walk that day.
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
                  MIN(h.time_ms) AS period_first,
                  MAX(h.time_ms) AS period_last,
                  COUNT(h.id) AS period_count
                FROM visited_cell c
                INNER JOIN live_hit h ON h.cell_id = c.cell_id
                WHERE c.source = ?
                  AND h.time_ms >= ?
                  AND h.time_ms < ?
                GROUP BY c.cell_id
                ORDER BY period_first ASC
                """.trimIndent(),
                arrayOf(
                    VisitSource.Live.storageKey,
                    startMs.toString(),
                    endExclusiveMs.toString(),
                ),
            ).use { cursor ->
                val out = mutableListOf<VisitedCell>()
                while (cursor.moveToNext()) {
                    out +=
                        VisitedCell(
                            cellId = cursor.getString(cursor.getColumnIndexOrThrow("cell_id")),
                            source = VisitSource.Live,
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

    fun listForCellInPeriod(
        db: SQLiteDatabase,
        cellId: String,
        startMs: Long,
        endExclusiveMs: Long,
    ): List<LiveHit> {
        db
            .query(
                "live_hit",
                arrayOf("id", "cell_id", "time_ms", "manual"),
                "cell_id = ? AND time_ms >= ? AND time_ms < ?",
                arrayOf(cellId, startMs.toString(), endExclusiveMs.toString()),
                null,
                null,
                "time_ms DESC",
            ).use { cursor ->
                val out = mutableListOf<LiveHit>()
                while (cursor.moveToNext()) {
                    out +=
                        LiveHit(
                            id = cursor.getLong(cursor.getColumnIndexOrThrow("id")),
                            cellId = cursor.getString(cursor.getColumnIndexOrThrow("cell_id")),
                            timeMs = cursor.getLong(cursor.getColumnIndexOrThrow("time_ms")),
                            manual = cursor.getInt(cursor.getColumnIndexOrThrow("manual")) != 0,
                        )
                }
                return out
            }
    }
}
