package dev.harrix.hsk.visitedplaces

import android.content.ContentValues
import android.database.sqlite.SQLiteDatabase

/** One Live GPS sample that the filter rejected (kept for stats / recovery). */
data class LiveReject(
    val id: Long,
    val latitude: Double,
    val longitude: Double,
    val accuracyMeters: Float?,
    val timeMs: Long,
    val reason: String,
)

/** Accepted vs rejected Live samples for a period, with reject reasons. */
data class LiveSampleStats(
    val acceptedCount: Int,
    val rejectedCount: Int,
    val rejectsByReason: Map<String, Int>,
    /** Accepted samples whose cell had an earlier accepted hit, including on previous days. */
    val repeatCount: Int = 0,
) {
    val totalCount: Int get() = acceptedCount + rejectedCount

    /** Reject share in 0..100, or null when there are no samples. */
    val rejectPercent: Int?
        get() =
            if (totalCount == 0) {
                null
            } else {
                ((rejectedCount * 100L) / totalCount).toInt()
            }
}

/**
 * SQLite helpers for rejected Live samples (`live_reject`).
 *
 * Rejects stay off the map; they exist so urban filter false-positives can be measured
 * and optionally promoted back onto the trail.
 */
internal object VisitedPlacesLiveRejects {
    /**
     * Reasons worth promoting after a filter mistake.
     *
     * Includes `too_close` rows from older versions with minimum-distance filters.
     */
    val RestorableReasons: Set<String> = setOf("accuracy", "jump", "speed", "too_close")

    private const val RetainMs = 30L * 24L * 60L * 60L * 1000L

    fun createTable(db: SQLiteDatabase) {
        db.execSQL(
            """
            CREATE TABLE IF NOT EXISTS live_reject (
              id INTEGER PRIMARY KEY AUTOINCREMENT,
              lat REAL NOT NULL,
              lng REAL NOT NULL,
              accuracy_m REAL,
              time_ms INTEGER NOT NULL,
              reason TEXT NOT NULL
            )
            """.trimIndent(),
        )
        db.execSQL(
            "CREATE INDEX IF NOT EXISTS idx_live_reject_time ON live_reject(time_ms DESC)",
        )
        db.execSQL(
            "CREATE INDEX IF NOT EXISTS idx_live_reject_reason_time ON live_reject(reason, time_ms DESC)",
        )
    }

    fun insert(
        db: SQLiteDatabase,
        latitude: Double,
        longitude: Double,
        accuracyMeters: Float?,
        timeMs: Long,
        reason: String,
    ) {
        val values =
            ContentValues().apply {
                put("lat", latitude)
                put("lng", longitude)
                if (accuracyMeters == null) {
                    putNull("accuracy_m")
                } else {
                    put("accuracy_m", accuracyMeters)
                }
                put("time_ms", timeMs)
                put("reason", reason)
            }
        db.insert("live_reject", null, values)
        pruneOlderThan(db, System.currentTimeMillis() - RetainMs)
    }

    fun clear(db: SQLiteDatabase) {
        db.delete("live_reject", null, null)
    }

    private fun acceptedAndRepeatCounts(
        db: SQLiteDatabase,
        startMs: Long?,
        endExclusiveMs: Long?,
    ): Pair<Int, Int> {
        val (where, args) = timeClause("time_ms", startMs, endExclusiveMs)
        // Only group the selected interval. Probe the (cell_id, time_ms) index once per cell
        // to decide whether even its first hit here was already a repeat.
        db
            .rawQuery(
                """
                SELECT COALESCE(SUM(n), 0),
                       COALESCE(SUM(n - CASE WHEN EXISTS (
                           SELECT 1 FROM live_hit earlier
                           WHERE earlier.cell_id = period.cell_id AND earlier.time_ms < period.first_ms
                       ) THEN 0 ELSE 1 END), 0)
                FROM (
                    SELECT cell_id, COUNT(*) AS n, MIN(time_ms) AS first_ms
                    FROM live_hit
                    ${if (where.isEmpty()) "" else "WHERE $where"}
                    GROUP BY cell_id
                ) period
                """.trimIndent(),
                args,
            ).use { cursor ->
                cursor.moveToFirst()
                return cursor.getInt(0) to cursor.getInt(1)
            }
    }

    fun stats(
        db: SQLiteDatabase,
        startMs: Long?,
        endExclusiveMs: Long?,
    ): LiveSampleStats {
        val (accepted, repeats) = acceptedAndRepeatCounts(db, startMs, endExclusiveMs)
        val byReason = linkedMapOf<String, Int>()
        var rejected = 0
        val (where, args) = timeClause("time_ms", startMs, endExclusiveMs)
        db
            .rawQuery(
                """
                SELECT reason, COUNT(*) AS n
                FROM live_reject
                ${if (where.isEmpty()) "" else "WHERE $where"}
                GROUP BY reason
                ORDER BY n DESC
                """.trimIndent(),
                args,
            ).use { cursor ->
                while (cursor.moveToNext()) {
                    val reason = cursor.getString(0)
                    val count = cursor.getInt(1)
                    byReason[reason] = count
                    rejected += count
                }
            }
        return LiveSampleStats(
            acceptedCount = accepted,
            rejectedCount = rejected,
            rejectsByReason = byReason,
            repeatCount = repeats,
        )
    }

    fun listRestorableInPeriod(
        db: SQLiteDatabase,
        startMs: Long,
        endExclusiveMs: Long,
    ): List<LiveReject> {
        val placeholders = RestorableReasons.joinToString(",") { "?" }
        val args =
            buildList {
                addAll(RestorableReasons)
                add(startMs.toString())
                add(endExclusiveMs.toString())
            }.toTypedArray()
        db
            .query(
                "live_reject",
                arrayOf("id", "lat", "lng", "accuracy_m", "time_ms", "reason"),
                "reason IN ($placeholders) AND time_ms >= ? AND time_ms < ?",
                args,
                null,
                null,
                "time_ms ASC, id ASC",
            ).use { cursor ->
                return readRejects(cursor)
            }
    }

    fun deleteByIds(
        db: SQLiteDatabase,
        ids: Collection<Long>,
    ) {
        // Older Android SQLite builds allow at most 999 bound arguments per statement.
        for (chunk in ids.chunked(900)) {
            val placeholders = chunk.joinToString(",") { "?" }
            db.delete(
                "live_reject",
                "id IN ($placeholders)",
                chunk.map { it.toString() }.toTypedArray(),
            )
        }
    }

    private fun pruneOlderThan(
        db: SQLiteDatabase,
        cutoffMs: Long,
    ) {
        db.delete("live_reject", "time_ms < ?", arrayOf(cutoffMs.toString()))
    }

    private fun timeClause(
        column: String,
        startMs: Long?,
        endExclusiveMs: Long?,
    ): Pair<String, Array<String>?> {
        if (startMs == null || endExclusiveMs == null) {
            return "" to null
        }
        return "$column >= ? AND $column < ?" to
            arrayOf(startMs.toString(), endExclusiveMs.toString())
    }

    private fun readRejects(cursor: android.database.Cursor): List<LiveReject> {
        val out = mutableListOf<LiveReject>()
        val accuracyIndex = cursor.getColumnIndexOrThrow("accuracy_m")
        while (cursor.moveToNext()) {
            out +=
                LiveReject(
                    id = cursor.getLong(cursor.getColumnIndexOrThrow("id")),
                    latitude = cursor.getDouble(cursor.getColumnIndexOrThrow("lat")),
                    longitude = cursor.getDouble(cursor.getColumnIndexOrThrow("lng")),
                    accuracyMeters =
                    if (cursor.isNull(accuracyIndex)) {
                        null
                    } else {
                        cursor.getFloat(accuracyIndex)
                    },
                    timeMs = cursor.getLong(cursor.getColumnIndexOrThrow("time_ms")),
                    reason = cursor.getString(cursor.getColumnIndexOrThrow("reason")),
                )
        }
        return out
    }
}
