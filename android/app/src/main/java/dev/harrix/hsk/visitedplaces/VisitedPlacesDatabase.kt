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
        createPhotoHitTable(db)
        VisitedPlacesPhotoScan.createScannedTable(db)
        createSuppressedCellTable(db)
        createMetaFlagTable(db)
        VisitedPlacesLiveHits.createTable(db)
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
        // v3: per-photo hits so tapping a Photos cell can list shoot dates / open images.
        if (oldVersion < 3) {
            createPhotoHitTable(db)
            db.execSQL("DELETE FROM visited_cell WHERE source = 'photos'")
            db.execSQL("DELETE FROM import_run WHERE source = 'photos'")
        }
        // v4: switch visit cells from geohash-9 to a fixed ~10 m meter grid.
        if (oldVersion < 4) {
            db.execSQL("DELETE FROM visited_cell")
            db.execSQL("DELETE FROM photo_hit")
            db.execSQL("DELETE FROM import_run")
        }
        // v5: restore geohash-9 cells (undo fixed 10 m meter grid).
        if (oldVersion < 5) {
            db.execSQL("DELETE FROM visited_cell")
            db.execSQL("DELETE FROM photo_hit")
            db.execSQL("DELETE FROM import_run")
        }
        // v6: remember deleted photo cells so a later MediaStore rescan does not restore them.
        if (oldVersion < 6) {
            createSuppressedCellTable(db)
        }
        // v7: drop GPS-jitter Live clouds; keep a spaced walking trail.
        if (oldVersion < 7) {
            // Table shape unchanged; thinning runs after open via ensureLiveTrailThinned().
        }
        // v8: per-sample Live hits so trails can be browsed by calendar day.
        if (oldVersion < 8) {
            VisitedPlacesLiveHits.createTable(db)
            VisitedPlacesLiveHits.backfillFromCells(db)
        }
        // v9: remember every scanned MediaStore id so photo import stays incremental.
        if (oldVersion < 9) {
            VisitedPlacesPhotoScan.createScannedTable(db)
            VisitedPlacesPhotoScan.backfillScannedFromHits(db)
        }
        // v10: indexes for period filters on photo_hit.
        if (oldVersion < 10) {
            VisitedPlacesPhotoHits.ensureTakenIndexes(db)
        }
    }

    override fun onOpen(db: SQLiteDatabase) {
        super.onOpen(db)
        // One-shot cleanup for installs that already wrote dense Live jitter before MinMoveMeters.
        if (db.version >= 7) {
            ensureLiveTrailThinned(db)
        }
    }

    fun <T> withTransaction(block: () -> T): T {
        val db = writableDatabase
        db.beginTransaction()
        try {
            val result = block()
            db.setTransactionSuccessful()
            return result
        } finally {
            db.endTransaction()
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
        if (isCellSuppressed(cellId, source)) {
            return cellId
        }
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

    /**
     * Keeps Live cells that form a spaced trail (≈ [LocationSampleFilter.MinMoveMeters]) and
     * deletes courtyard GPS-jitter neighbors. Manual points are always kept.
     */
    fun thinLiveTrail(
        minMoveMeters: Double = LocationSampleFilter.MinMoveMeters,
    ): Int {
        val db = writableDatabase
        return thinLiveTrail(db, minMoveMeters)
    }

    fun clearSource(source: VisitSource) {
        val db = writableDatabase
        db.beginTransaction()
        try {
            db.delete(
                "visited_cell",
                "source = ?",
                arrayOf(source.storageKey),
            )
            if (source == VisitSource.Photos) {
                db.delete("photo_hit", null, null)
                db.delete("photo_scanned", null, null)
            }
            if (source == VisitSource.Live) {
                db.delete("live_hit", null, null)
            }
            // Keep suppressed_cell so deleted photo points stay off the map after a rescan.
            db.setTransactionSuccessful()
        } finally {
            db.endTransaction()
        }
    }

    /**
     * Removes a visit cell from the map.
     *
     * For [VisitSource.Photos], also records the cell in `suppressed_cell` so a later photo
     * scan does not recreate it.
     */
    fun deleteCell(
        cellId: String,
        source: VisitSource,
    ) {
        val db = writableDatabase
        db.beginTransaction()
        try {
            if (source == VisitSource.Photos) {
                val values =
                    ContentValues().apply {
                        put("cell_id", cellId)
                        put("source", source.storageKey)
                        put("suppressed_ms", System.currentTimeMillis())
                    }
                db.insertWithOnConflict(
                    "suppressed_cell",
                    null,
                    values,
                    SQLiteDatabase.CONFLICT_REPLACE,
                )
                db.delete("photo_hit", "cell_id = ?", arrayOf(cellId))
            }
            if (source == VisitSource.Live) {
                db.delete("live_hit", "cell_id = ?", arrayOf(cellId))
            }
            db.delete(
                "visited_cell",
                "cell_id = ? AND source = ?",
                arrayOf(cellId, source.storageKey),
            )
            db.setTransactionSuccessful()
        } finally {
            db.endTransaction()
        }
    }

    fun isCellSuppressed(
        cellId: String,
        source: VisitSource,
    ): Boolean {
        readableDatabase
            .rawQuery(
                "SELECT 1 FROM suppressed_cell WHERE cell_id = ? AND source = ? LIMIT 1",
                arrayOf(cellId, source.storageKey),
            ).use { cursor ->
                return cursor.moveToFirst()
            }
    }

    fun suppressedCellIds(source: VisitSource): Set<String> {
        readableDatabase
            .query(
                "suppressed_cell",
                arrayOf("cell_id"),
                "source = ?",
                arrayOf(source.storageKey),
                null,
                null,
                null,
            ).use { cursor ->
                val out = mutableSetOf<String>()
                while (cursor.moveToNext()) {
                    out += cursor.getString(0)
                }
                return out
            }
    }

    fun insertPhotoHit(
        mediaId: Long,
        cellId: String,
        takenMs: Long,
    ) {
        if (isCellSuppressed(cellId, VisitSource.Photos)) {
            return
        }
        val values =
            ContentValues().apply {
                put("media_id", mediaId)
                put("cell_id", cellId)
                put("taken_ms", takenMs)
            }
        writableDatabase.insertWithOnConflict(
            "photo_hit",
            null,
            values,
            SQLiteDatabase.CONFLICT_REPLACE,
        )
        markPhotoScanned(mediaId)
    }

    /** MediaStore image ids already examined by a photo scan (GPS or not). */
    fun knownPhotoMediaIds(): Set<Long> = VisitedPlacesPhotoScan.knownMediaIds(readableDatabase)

    fun markPhotoScanned(mediaId: Long) {
        VisitedPlacesPhotoScan.markScanned(writableDatabase, mediaId)
    }

    fun insertLiveHit(
        cellId: String,
        timeMs: Long,
        manual: Boolean = false,
    ) {
        VisitedPlacesLiveHits.insert(writableDatabase, cellId, timeMs, manual)
    }

    fun listLiveHits(cellId: String): List<LiveHit> = VisitedPlacesLiveHits.listForCell(readableDatabase, cellId)

    fun listLiveHitsInPeriod(
        cellId: String,
        startMs: Long,
        endExclusiveMs: Long,
    ): List<LiveHit> = VisitedPlacesLiveHits.listForCellInPeriod(
        readableDatabase,
        cellId,
        startMs,
        endExclusiveMs,
    )

    fun listLiveDaySummaries(): List<LiveDaySummary> = VisitedPlacesLiveHits.listDaySummaries(readableDatabase)

    /**
     * Live cells that have at least one hit in `[dayStartMs, dayEndMs)`.
     *
     * `firstSeenMs` / `lastSeenMs` / `visitCount` are scoped to that day so the trail
     * order matches the walk that day.
     */
    fun listLiveCellsForDay(
        dayStartMs: Long,
        dayEndMs: Long,
    ): List<VisitedCell> = VisitedPlacesLiveHits.listCellsForDay(readableDatabase, dayStartMs, dayEndMs)

    fun listLiveCellsForPeriod(
        startMs: Long,
        endExclusiveMs: Long,
    ): List<VisitedCell> = VisitedPlacesLiveHits.listCellsForPeriod(
        readableDatabase,
        startMs,
        endExclusiveMs,
    )

    fun listPhotoHits(cellId: String): List<PhotoHit> = VisitedPlacesPhotoHits.listForCell(readableDatabase, cellId)

    fun listPhotoHitsInPeriod(
        cellId: String,
        startMs: Long,
        endExclusiveMs: Long,
    ): List<PhotoHit> = VisitedPlacesPhotoHits.listForCellInPeriod(
        readableDatabase,
        cellId,
        startMs,
        endExclusiveMs,
    )

    fun listPhotoCellsForPeriod(
        startMs: Long,
        endExclusiveMs: Long,
    ): List<VisitedCell> = VisitedPlacesPhotoHits.listCellsForPeriod(
        readableDatabase,
        startMs,
        endExclusiveMs,
    )

    fun listPhotoDaySummaries(): List<PhotoDaySummary> = VisitedPlacesPhotoHits.listDaySummaries(readableDatabase)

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

    private fun ensureLiveTrailThinned(db: SQLiteDatabase) {
        // One-shot flag so we do not re-thin after the user adds dense manual picks.
        createMetaFlagTable(db)
        db
            .rawQuery(
                "SELECT value FROM meta_flag WHERE key = ? LIMIT 1",
                arrayOf(META_LIVE_TRAIL_THINNED),
            ).use { cursor ->
                if (cursor.moveToFirst() && cursor.getInt(0) == 1) {
                    return
                }
            }
        thinLiveTrail(db, LocationSampleFilter.MinMoveMeters)
        val values =
            ContentValues().apply {
                put("key", META_LIVE_TRAIL_THINNED)
                put("value", 1)
            }
        db.insertWithOnConflict("meta_flag", null, values, SQLiteDatabase.CONFLICT_REPLACE)
    }

    private fun thinLiveTrail(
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

    private fun createPhotoHitTable(db: SQLiteDatabase) {
        db.execSQL(
            """
            CREATE TABLE IF NOT EXISTS photo_hit (
              media_id INTEGER PRIMARY KEY NOT NULL,
              cell_id TEXT NOT NULL,
              taken_ms INTEGER NOT NULL
            )
            """.trimIndent(),
        )
        db.execSQL(
            "CREATE INDEX IF NOT EXISTS idx_photo_hit_cell ON photo_hit(cell_id, taken_ms DESC)",
        )
        VisitedPlacesPhotoHits.ensureTakenIndexes(db)
    }

    private fun createSuppressedCellTable(db: SQLiteDatabase) {
        db.execSQL(
            """
            CREATE TABLE IF NOT EXISTS suppressed_cell (
              cell_id TEXT NOT NULL,
              source TEXT NOT NULL,
              suppressed_ms INTEGER NOT NULL,
              PRIMARY KEY(cell_id, source)
            )
            """.trimIndent(),
        )
        db.execSQL(
            "CREATE INDEX IF NOT EXISTS idx_suppressed_cell_source ON suppressed_cell(source)",
        )
    }

    private fun createMetaFlagTable(db: SQLiteDatabase) {
        db.execSQL(
            """
            CREATE TABLE IF NOT EXISTS meta_flag (
              key TEXT PRIMARY KEY NOT NULL,
              value INTEGER NOT NULL
            )
            """.trimIndent(),
        )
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
        private const val DB_VERSION = 10
        private const val META_LIVE_TRAIL_THINNED = "live_trail_thinned_v7"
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
