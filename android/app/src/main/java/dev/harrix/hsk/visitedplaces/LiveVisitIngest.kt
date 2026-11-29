package dev.harrix.hsk.visitedplaces

/** Applies live filters + dwell gate and upserts accepted visits. */
class LiveVisitIngest(
    private val database: VisitedPlacesDatabase,
    private val preferences: VisitedPlacesPreferences,
    private val dwellGate: CellDwellGate = CellDwellGate(),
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
            return false
        }
        val cellId = Geohash.encode(latitude, longitude)
        val bump =
            if (manual) {
                true
            } else {
                dwellGate.onAcceptedSample(cellId, timeMs)
            }
        if (bump) {
            database.upsertVisit(
                source = VisitSource.Live,
                latitude = latitude,
                longitude = longitude,
                timeMs = timeMs,
                dwellMs = if (manual) 0L else LocationSampleFilter.DwellMinMs / 2,
                visitIncrement = 1,
                manual = manual,
            )
        }
        preferences.saveAcceptedFix(
            LocationSampleFilter.AcceptedFix(
                latitude = latitude,
                longitude = longitude,
                timeMs = timeMs,
                cellId = cellId,
            ),
        )
        return bump
    }
}
