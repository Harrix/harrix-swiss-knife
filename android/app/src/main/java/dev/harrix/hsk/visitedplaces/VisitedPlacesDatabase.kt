package dev.harrix.hsk.visitedplaces

import android.content.ContentValues
import android.content.Context
import android.database.sqlite.SQLiteDatabase
import android.database.sqlite.SQLiteOpenHelper

/** SQLite persistence for aggregated visit cells and import runs. */
class VisitedPlacesDatabase(
    context: Context,
) : SQLiteOpenHelper(context.applicationContext, DB_NAME, null, DB_VERSION) {
    override fun onCreate(db: SQLiteDatabase) {
        db.execSQL(
            """
            CREATE TABLE visited_cell (
              cell_id TEXT NOT NULL,
              source TEXT NOT NULL,
              lat REAL NOT NULL,
              lng REAL NOT NULL,
              visit_count INTEGER NOT NULL DEFAULT 0,
              total_dwell_ms INTEGER NOT NULL DEFAULT 0,
              first_seen_ms INTEGER NOT NULL,
              last_seen_ms INTEGER NOT NULL,
              manual INTEGER NOT NULL DEFAULT 0,
              PRIMARY KEY(cell_id, source)
            )
            """.trimIndent(),
        )
        db.execSQL(
            """
            CREATE TABLE import_run (
              id INTEGER PRIMARY KEY AUTOINCREMENT,
              source TEXT NOT NULL,
              started_ms INTEGER NOT NULL,
              finished_ms INTEGER,
              files_note TEXT,
              points_accepted INTEGER NOT NULL DEFAULT 0,
              points_skipped INTEGER NOT NULL DEFAULT 0
            )
            """.trimIndent(),
        )
        db.execSQL("CREATE INDEX idx_visited_cell_source ON visited_cell(source)")
    }

    override fun onUpgrade(
        db: SQLiteDatabase,
        oldVersion: Int,
        newVersion: Int,
    ) {
        // v2: geohash precision 7 → 9; drop coarse cells so imports/live re-encode cleanly.
        if (oldVersion < 2) {
            db.execSQL("DELETE FROM visited_cell")
            db.execSQL("DELETE FROM import_run")
        }
    }

    fun upsertVisit(
        source: VisitSource,
        latitude: Double,
        longitude: Double,
        timeMs: Long,
        dwellMs: Long = 0L,
        visitIncrement: Int = 1,
        manual: Boolean = false,
    ): String {
        val cellId = Geohash.encode(latitude, longitude)
        val (centerLat, centerLng) = Geohash.decodeCenter(cellId)
        val db = writableDatabase
        db.beginTransaction()
        try {
            val existing = getCell(db, cellId, source)
            if (existing == null) {
                val values =
                    ContentValues().apply {
                        put("cell_id", cellId)
                        put("source", source.storageKey)
                        put("lat", centerLat)
                        put("lng", centerLng)
                        put("visit_count", visitIncrement.coerceAtLeast(1))
                        put("total_dwell_ms", dwellMs.coerceAtLeast(0L))
                        put("first_seen_ms", timeMs)
                        put("last_seen_ms", timeMs)
                        put("manual", if (manual) 1 else 0)
                    }
                db.insertWithOnConflict(
                    "visited_cell",
                    null,
                    values,
                    SQLiteDatabase.CONFLICT_REPLACE,
                )
            } else {
                val values =
                    ContentValues().apply {
                        put("visit_count", existing.visitCount + visitIncrement.coerceAtLeast(0))
                        put("total_dwell_ms", existing.totalDwellMs + dwellMs.coerceAtLeast(0L))
                        put("first_seen_ms", minOf(existing.firstSeenMs, timeMs))
                        put("last_seen_ms", maxOf(existing.lastSeenMs, timeMs))
                        put("manual", if (manual || existing.manual) 1 else 0)
                    }
                db.update(
                    "visited_cell",
                    values,
                    "cell_id = ? AND source = ?",
                    arrayOf(cellId, source.storageKey),
                )
            }
            db.setTransactionSuccessful()
        } finally {
            db.endTransaction()
        }
        return cellId
    }

    fun listCells(sources: Set<VisitSource>): List<VisitedCell> {
        if (sources.isEmpty()) {
            return emptyList()
        }
        val placeholders = sources.joinToString(",") { "?" }
        val args = sources.map { it.storageKey }.toTypedArray()
        readableDatabase
            .query(
                "visited_cell",
                null,
                "source IN ($placeholders)",
                args,
                null,
                null,
                "last_seen_ms DESC",
            ).use { cursor ->
                val out = mutableListOf<VisitedCell>()
                while (cursor.moveToNext()) {
                    out +=
                        VisitedCell(
                            cellId = cursor.getString(cursor.getColumnIndexOrThrow("cell_id")),
                            source =
                            VisitSource.fromStorageKey(
                                cursor.getString(cursor.getColumnIndexOrThrow("source")),
                            ),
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
                return out
            }
    }

    fun countBySource(source: VisitSource): Int {
        readableDatabase
            .rawQuery(
                "SELECT COUNT(*) FROM visited_cell WHERE source = ?",
                arrayOf(source.storageKey),
            ).use { cursor ->
                return if (cursor.moveToFirst()) cursor.getInt(0) else 0
            }
    }

    fun clearSource(source: VisitSource) {
        writableDatabase.delete(
            "visited_cell",
            "source = ?",
            arrayOf(source.storageKey),
        )
    }

    fun beginImportRun(source: VisitSource): Long {
        val values =
            ContentValues().apply {
                put("source", source.storageKey)
                put("started_ms", System.currentTimeMillis())
                put("points_accepted", 0)
                put("points_skipped", 0)
            }
        return writableDatabase.insert("import_run", null, values)
    }

    fun finishImportRun(
        id: Long,
        accepted: Int,
        skipped: Int,
        filesNote: String?,
    ) {
        val values =
            ContentValues().apply {
                put("finished_ms", System.currentTimeMillis())
                put("points_accepted", accepted)
                put("points_skipped", skipped)
                put("files_note", filesNote)
            }
        writableDatabase.update("import_run", values, "id = ?", arrayOf(id.toString()))
    }

    fun lastImportRun(source: VisitSource): ImportRun? {
        readableDatabase
            .query(
                "import_run",
                null,
                "source = ?",
                arrayOf(source.storageKey),
                null,
                null,
                "id DESC",
                "1",
            ).use { cursor ->
                if (!cursor.moveToFirst()) {
                    return null
                }
                return ImportRun(
                    id = cursor.getLong(cursor.getColumnIndexOrThrow("id")),
                    source =
                    VisitSource.fromStorageKey(
                        cursor.getString(cursor.getColumnIndexOrThrow("source")),
                    ),
                    startedMs = cursor.getLong(cursor.getColumnIndexOrThrow("started_ms")),
                    finishedMs =
                    if (cursor.isNull(cursor.getColumnIndexOrThrow("finished_ms"))) {
                        null
                    } else {
                        cursor.getLong(cursor.getColumnIndexOrThrow("finished_ms"))
                    },
                    filesNote = cursor.getString(cursor.getColumnIndexOrThrow("files_note")),
                    pointsAccepted =
                    cursor.getInt(cursor.getColumnIndexOrThrow("points_accepted")),
                    pointsSkipped = cursor.getInt(cursor.getColumnIndexOrThrow("points_skipped")),
                )
            }
    }

    private fun getCell(
        db: SQLiteDatabase,
        cellId: String,
        source: VisitSource,
    ): VisitedCell? {
        db
            .query(
                "visited_cell",
                null,
                "cell_id = ? AND source = ?",
                arrayOf(cellId, source.storageKey),
                null,
                null,
                null,
                "1",
            ).use { cursor ->
                if (!cursor.moveToFirst()) {
                    return null
                }
                return VisitedCell(
                    cellId = cellId,
                    source = source,
                    lat = cursor.getDouble(cursor.getColumnIndexOrThrow("lat")),
                    lng = cursor.getDouble(cursor.getColumnIndexOrThrow("lng")),
                    visitCount = cursor.getInt(cursor.getColumnIndexOrThrow("visit_count")),
                    totalDwellMs = cursor.getLong(cursor.getColumnIndexOrThrow("total_dwell_ms")),
                    firstSeenMs = cursor.getLong(cursor.getColumnIndexOrThrow("first_seen_ms")),
                    lastSeenMs = cursor.getLong(cursor.getColumnIndexOrThrow("last_seen_ms")),
                    manual = cursor.getInt(cursor.getColumnIndexOrThrow("manual")) != 0,
                )
            }
    }

    companion object {
        private const val DB_NAME = "visited_places.db"
        private const val DB_VERSION = 2
    }
}

data class ImportRun(
    val id: Long,
    val source: VisitSource,
    val startedMs: Long,
    val finishedMs: Long?,
    val filesNote: String?,
    val pointsAccepted: Int,
    val pointsSkipped: Int,
)
