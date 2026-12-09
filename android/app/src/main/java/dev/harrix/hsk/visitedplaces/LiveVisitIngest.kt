package dev.harrix.hsk.visitedplaces

import android.util.Log

/**
 * Applies live filters and upserts accepted visits.
 *
 * Every accepted fix writes the cell immediately (no multi-sample dwell gate), so a short
 * walk still paints a trail. Repeated coordinates belong to the day history just like new
 * cells; only the overview is grouped by cell.
 */
class LiveVisitIngest(
    private val database: VisitedPlacesDatabase,
    private val preferences: VisitedPlacesPreferences,
) {
    fun onLocation(
        latitude: Double,
        longitude: Double,
        accuracyMeters: Float?,
        timeMs: Long,
        manual: Boolean = false,
    ): Boolean {
        val last = preferences.lastAcceptedFix()
        val filter =
            if (manual) {
                LocationFilterResult.Accept
            } else {
                LocationSampleFilter.evaluateLive(
                    latitude = latitude,
                    longitude = longitude,
                    accuracyMeters = accuracyMeters,
                    timeMs = timeMs,
                    lastAccepted = last,
                )
            }
        if (filter is LocationFilterResult.Reject) {
            recordReject(latitude, longitude, accuracyMeters, timeMs, filter.reason)
            return false
        }
        val dwellMs =
            if (manual || last == null) {
                0L
            } else {
                (timeMs - last.timeMs).coerceAtLeast(0L)
            }
        val cellId = database.recordLiveHit(latitude, longitude, timeMs, dwellMs, manual)
        preferences.saveAcceptedFix(
            LocationSampleFilter.AcceptedFix(
                latitude = latitude,
                longitude = longitude,
                timeMs = timeMs,
                cellId = cellId,
            ),
        )
        preferences.clearLastReject()
        return true
    }

    internal fun recordReject(latitude: Double, longitude: Double, accuracyMeters: Float?, timeMs: Long, reason: String) {
        database.insertLiveReject(latitude, longitude, accuracyMeters, timeMs, reason)
        preferences.saveLastReject(reason, timeMs)
        Log.d(TAG, "reject $reason acc=$accuracyMeters t=$timeMs")
    }

    /**
     * Promotes restorable rejects (`accuracy` / `jump` / `speed` / `too_close`) in the period
     * onto the Live trail as recorded. History, coverage, and reject removal commit together.
     */
    fun restoreRejectsInPeriod(
        startMs: Long,
        endExclusiveMs: Long,
    ): Int = database.withTransaction {
        val rejects = database.listRestorableLiveRejects(startMs, endExclusiveMs)
        for (reject in rejects) {
            database.recordLiveHit(reject.latitude, reject.longitude, reject.timeMs)
        }
        database.deleteLiveRejects(rejects.map { it.id })
        rejects.size
    }

    companion object {
        private const val TAG = "VisitedPlacesTrack"
    }
}
