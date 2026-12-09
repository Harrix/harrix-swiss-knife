package dev.harrix.hsk.visitedplaces

/** Decision for a candidate GPS sample against the last accepted fix. */
sealed class LocationFilterResult {
    data object Accept : LocationFilterResult()

    data class Reject(
        val reason: String,
    ) : LocationFilterResult()
}

/**
 * Live-tracking reliability gates: accuracy, implied speed, and short-window jumps.
 *
 * Do **not** reject neighborhood walks as "too close". Day trails need spaced walking
 * samples; overview map aggregation is unique geohash cells (and optional display thinning).
 * Only drop tiny fused GPS jitter (~a few metres) so standing still does not spam hits.
 *
 * Do **not** use an absolute max-distance cap independent of time: after a stretch of urban
 * GPS rejects (accuracy), the walker may be kilometres from [AcceptedFix]. A hard 2 km jump
 * gate then permanently rejects every later fix and leaves only sparse clusters on the map.
 * Teleports are caught by implied speed; short-window jumps catch instant fused spikes.
 */
object LocationSampleFilter {
    // Urban canyon fused fixes often report 80–150 m; 80 was rejecting most downtown samples.
    const val MaxAccuracyMeters: Float = 150f

    /**
     * Spacing used when thinning Live cells for overview / restore — not an ingest hard gate
     * for real walking steps (geohash-9 ≈ 19 m).
     */
    const val MinMoveMeters: Double = 12.0

    // True fused jitter while standing; walks into the next cell must still be accepted.
    const val JitterMeters: Double = 3.0

    // After a pause, allow a nearby fix (new day at home / resume after sitting).
    const val MinMoveBypassMs: Long = 3L * 60_000L

    // Walking + city transit margin; teleports still fail implied speed.
    const val MaxSpeedMetersPerSecond: Double = 60.0 * 1000.0 / 3600.0 // 60 km/h

    // Only treat huge distance as a teleport when the gap between accepted fixes is short.
    const val MaxJumpMeters: Double = 2_000.0
    const val JumpWindowMs: Long = 120_000L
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
        // Keep only tiny standing jitter off the trail; real steps must record for day views.
        if (distance < JitterMeters && dtMs < MinMoveBypassMs) {
            return LocationFilterResult.Reject("too_close")
        }
        // Instant fused spikes only — long gaps after poor GPS must be allowed to resume the trail.
        if (dtMs < JumpWindowMs && distance > MaxJumpMeters) {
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
