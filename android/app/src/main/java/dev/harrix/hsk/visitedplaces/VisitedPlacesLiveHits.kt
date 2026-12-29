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
              manual INTEGER NOT NULL DEFAULT 0,
              lat REAL,
              lng REAL,
              here INTEGER NOT NULL DEFAULT 0
            )
            """.trimIndent(),
        )
        db.execSQL(
            "CREATE INDEX IF NOT EXISTS idx_live_hit_cell_time ON live_hit(cell_id, time_ms DESC)",
        )
        db.execSQL(
            "CREATE INDEX IF NOT EXISTS idx_live_hit_time ON live_hit(time_ms DESC)",
        )
        ensureHereColumn(db)
    }

    fun ensureHereColumn(db: SQLiteDatabase) {
        db.rawQuery("PRAGMA table_info(live_hit)", null).use { cursor ->
            val nameIndex = cursor.getColumnIndexOrThrow("name")
            while (cursor.moveToNext()) {
                if (cursor.getString(nameIndex) == "here") {
                    return
                }
            }
        }
        db.execSQL("ALTER TABLE live_hit ADD COLUMN here INTEGER NOT NULL DEFAULT 0")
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
        latitude: Double,
        longitude: Double,
        here: Boolean = false,
    ) {
        val values =
            ContentValues().apply {
                put("cell_id", cellId)
                put("time_ms", timeMs)
                put("manual", if (manual) 1 else 0)
                put("lat", latitude)
                put("lng", longitude)
                put("here", if (here) 1 else 0)
            }
        db.insertOrThrow("live_hit", null, values)
    }

    fun listForCell(
        db: SQLiteDatabase,
        cellId: String,
    ): List<LiveHit> {
        db
            .query(
                "live_hit",
                arrayOf("id", "cell_id", "time_ms", "manual", "here"),
                "cell_id = ?",
                arrayOf(cellId),
                null,
                null,
                "time_ms DESC, id DESC",
            ).use { cursor ->
                val out = mutableListOf<LiveHit>()
                while (cursor.moveToNext()) {
                    out +=
                        LiveHit(
                            id = cursor.getLong(cursor.getColumnIndexOrThrow("id")),
                            cellId = cursor.getString(cursor.getColumnIndexOrThrow("cell_id")),
                            timeMs = cursor.getLong(cursor.getColumnIndexOrThrow("time_ms")),
                            manual = cursor.getInt(cursor.getColumnIndexOrThrow("manual")) != 0,
                            here = cursor.getInt(cursor.getColumnIndexOrThrow("here")) != 0,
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
    ): List<VisitedCell> = db
        .rawQuery(
            """
            SELECT h.cell_id, COALESCE(h.lat, c.lat), COALESCE(h.lng, c.lng), h.time_ms, h.manual
            FROM live_hit h
            -- Drive the join from this day's time index, not from all historical Live cells.
            CROSS JOIN visited_cell c ON c.cell_id = h.cell_id AND c.source = 'live'
            WHERE h.time_ms >= ? AND h.time_ms < ?
            ORDER BY h.time_ms, h.id
            """.trimIndent(),
            arrayOf(dayStartMs.toString(), dayEndMs.toString()),
        ).use { cursor ->
            buildList {
                while (cursor.moveToNext()) {
                    val timeMs = cursor.getLong(3)
                    add(
                        VisitedCell(
                            cellId = cursor.getString(0),
                            source = VisitSource.Live,
                            lat = cursor.getDouble(1),
                            lng = cursor.getDouble(2),
                            visitCount = 1,
                            totalDwellMs = 0L,
                            firstSeenMs = timeMs,
                            lastSeenMs = timeMs,
                            manual = cursor.getInt(4) != 0,
                        ),
                    )
                }
            }
        }

    /**
     * Live cells that have at least one hit in `[startMs, endExclusiveMs)`.
     *
     * `firstSeenMs` / `lastSeenMs` / `visitCount` are scoped to that period.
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
                arrayOf("id", "cell_id", "time_ms", "manual", "here"),
                "cell_id = ? AND time_ms >= ? AND time_ms < ?",
                arrayOf(cellId, startMs.toString(), endExclusiveMs.toString()),
                null,
                null,
                "time_ms DESC, id DESC",
            ).use { cursor ->
                val out = mutableListOf<LiveHit>()
                while (cursor.moveToNext()) {
                    out +=
                        LiveHit(
                            id = cursor.getLong(cursor.getColumnIndexOrThrow("id")),
                            cellId = cursor.getString(cursor.getColumnIndexOrThrow("cell_id")),
                            timeMs = cursor.getLong(cursor.getColumnIndexOrThrow("time_ms")),
                            manual = cursor.getInt(cursor.getColumnIndexOrThrow("manual")) != 0,
                            here = cursor.getInt(cursor.getColumnIndexOrThrow("here")) != 0,
                        )
                }
                return out
            }
    }
}
