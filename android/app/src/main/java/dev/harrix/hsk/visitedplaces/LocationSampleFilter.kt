package dev.harrix.hsk.visitedplaces

/** Decision for a candidate GPS sample against the last accepted fix. */
sealed class LocationFilterResult {
    data object Accept : LocationFilterResult()

    data class Reject(
        val reason: String,
    ) : LocationFilterResult()
}

/**
 * Live-tracking reliability gates: accuracy, min move, implied speed, and hard jump distance.
 *
 * A small min-move threshold is required so GPS jitter while standing (courtyard / indoors)
 * does not paint a cloud of adjacent geohash-9 cells instead of a walking trail.
 */
object LocationSampleFilter {
    const val MaxAccuracyMeters: Float = 80f

    // ~one geohash-9 step; below this, fused GPS wander fills the map without real movement.
    const val MinMoveMeters: Double = 25.0

    // Allow GPS jitter between short updates; still filters car/teleport spikes.
    const val MaxSpeedMetersPerSecond: Double = 40.0 * 1000.0 / 3600.0 // 40 km/h
    const val MaxJumpMeters: Double = 2_000.0
    const val SoftGoogleMaxSpeedMetersPerSecond: Double = 80.0 * 1000.0 / 3600.0 // 80 km/h
    const val SoftGoogleMaxJumpMeters: Double = 50_000.0
    const val DwellSampleCount: Int = 2
    const val DwellMinMs: Long = 60_000L

    fun evaluateLive(
        latitude: Double,
        longitude: Double,
        accuracyMeters: Float?,
        timeMs: Long,
        lastAccepted: AcceptedFix?,
    ): LocationFilterResult {
        if (latitude == 0.0 && longitude == 0.0) {
            return LocationFilterResult.Reject("null_island")
        }
        if (accuracyMeters != null && accuracyMeters > MaxAccuracyMeters) {
            return LocationFilterResult.Reject("accuracy")
        }
        if (lastAccepted == null) {
            return LocationFilterResult.Accept
        }
        // Out-of-order / cached fused fixes must not use dt=1 ms — that false-triggers "speed".
        if (timeMs <= lastAccepted.timeMs) {
            return LocationFilterResult.Reject("stale")
        }
        val dtMs = timeMs - lastAccepted.timeMs
        val distance =
            Geohash.haversineMeters(
                lastAccepted.latitude,
                lastAccepted.longitude,
                latitude,
                longitude,
            )
        if (distance < MinMoveMeters) {
            return LocationFilterResult.Reject("too_close")
        }
        if (distance > MaxJumpMeters) {
            return LocationFilterResult.Reject("jump")
        }
        val speed = distance / (dtMs / 1000.0)
        if (speed > MaxSpeedMetersPerSecond) {
            return LocationFilterResult.Reject("speed")
        }
        return LocationFilterResult.Accept
    }

    fun evaluateGoogleImport(
        latitude: Double,
        longitude: Double,
        timeMs: Long,
        lastAccepted: AcceptedFix?,
    ): LocationFilterResult {
        if (latitude == 0.0 && longitude == 0.0) {
            return LocationFilterResult.Reject("null_island")
        }
        if (lastAccepted == null) {
            return LocationFilterResult.Accept
        }
        val dtMs = (timeMs - lastAccepted.timeMs).coerceAtLeast(1L)
        val distance =
            Geohash.haversineMeters(
                lastAccepted.latitude,
                lastAccepted.longitude,
                latitude,
                longitude,
            )
        if (distance > SoftGoogleMaxJumpMeters) {
            return LocationFilterResult.Reject("jump")
        }
        val speed = distance / (dtMs / 1000.0)
        if (dtMs < 60_000L && speed > SoftGoogleMaxSpeedMetersPerSecond) {
            return LocationFilterResult.Reject("speed")
        }
        return LocationFilterResult.Accept
    }

    data class AcceptedFix(
        val latitude: Double,
        val longitude: Double,
        val timeMs: Long,
        val cellId: String,
    )
}

/**
 * Requires multiple accepted samples (or enough dwell) in the same cell before counting a visit.
 */
class CellDwellGate(
    private val sampleCount: Int = LocationSampleFilter.DwellSampleCount,
    private val minDwellMs: Long = LocationSampleFilter.DwellMinMs,
) {
    private var cellId: String? = null
    private var firstMs: Long = 0L
    private var count: Int = 0

    /** Returns true when this sample should bump the cell visit count. */
    fun onAcceptedSample(
        cellId: String,
        timeMs: Long,
    ): Boolean {
        if (this.cellId != cellId) {
            this.cellId = cellId
            firstMs = timeMs
            count = 1
            return false
        }
        count++
        val dwell = timeMs - firstMs
        return count >= sampleCount || dwell >= minDwellMs
    }

    fun reset() {
        cellId = null
        firstMs = 0L
        count = 0
    }
}
