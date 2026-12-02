package dev.harrix.hsk.visitedplaces

import android.content.ContentValues
import android.database.sqlite.SQLiteDatabase

/** SQLite helpers for incremental MediaStore photo scanning. */
internal object VisitedPlacesPhotoScan {
    fun createScannedTable(db: SQLiteDatabase) {
        db.execSQL(
            """
            CREATE TABLE IF NOT EXISTS photo_scanned (
              media_id INTEGER PRIMARY KEY NOT NULL
            )
            """.trimIndent(),
        )
    }

    fun backfillScannedFromHits(db: SQLiteDatabase) {
        db.execSQL(
            """
            INSERT OR IGNORE INTO photo_scanned (media_id)
            SELECT media_id FROM photo_hit
            """.trimIndent(),
        )
    }

    fun knownMediaIds(db: SQLiteDatabase): Set<Long> {
        db
            .query(
                "photo_scanned",
                arrayOf("media_id"),
                null,
                null,
                null,
                null,
                null,
            ).use { cursor ->
                val out = HashSet<Long>(cursor.count.coerceAtLeast(16))
                while (cursor.moveToNext()) {
                    out += cursor.getLong(0)
                }
                return out
            }
    }

    fun markScanned(
        db: SQLiteDatabase,
        mediaId: Long,
    ) {
        val values =
            ContentValues().apply {
                put("media_id", mediaId)
            }
        db.insertWithOnConflict(
            "photo_scanned",
            null,
            values,
            SQLiteDatabase.CONFLICT_IGNORE,
        )
    }
}
