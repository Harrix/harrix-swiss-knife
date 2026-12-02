package dev.harrix.hsk.visitedplaces

import android.util.Log

/**
 * Applies live filters and upserts accepted visits.
 *
 * Every accepted fix writes the cell immediately (no multi-sample dwell gate), so a short
 * walk still paints a trail. Accuracy/speed/jump filters still reject GPS spikes.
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
            preferences.saveLastReject(filter.reason, timeMs)
            Log.d(TAG, "reject ${filter.reason} acc=$accuracyMeters t=$timeMs")
            return false
        }
        val cellId = Geohash.encode(latitude, longitude)
        val dwellMs =
            if (manual || last == null) {
                0L
            } else {
                (timeMs - last.timeMs).coerceAtLeast(0L)
            }
        database.upsertVisit(
            source = VisitSource.Live,
            latitude = latitude,
            longitude = longitude,
            timeMs = timeMs,
            dwellMs = dwellMs,
            visitIncrement = 1,
            manual = manual,
        )
        database.insertLiveHit(
            cellId = cellId,
            timeMs = timeMs,
            manual = manual,
        )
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

    companion object {
        private const val TAG = "VisitedPlacesTrack"
    }
}
