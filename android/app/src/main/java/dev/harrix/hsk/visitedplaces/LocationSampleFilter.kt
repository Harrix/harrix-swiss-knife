package dev.harrix.hsk.visitedplaces

/** Decision for a candidate GPS sample against the last accepted fix. */
sealed class LocationFilterResult {
    data object Accept : LocationFilterResult()

    data class Reject(
        val reason: String,
    ) : LocationFilterResult()
}

/**
 * Live-tracking reliability gates: accuracy, min move, implied speed, and short-window jumps.
 *
 * A small min-move threshold is required so GPS jitter while standing (courtyard / indoors)
 * does not paint a cloud of adjacent geohash-9 cells instead of a walking trail. Keep it
 * **below** a geohash-9 cell (~19 m): 25 m was rejecting real steps into the next cell and,
 * because [AcceptedFix] persists across days, wiped neighborhood walks that started near
 * yesterday's last point.
 *
 * After [MinMoveBypassMs] (overnight / long pause), accept even a nearby fix so a new day
 * near home can start a trail again. Overview map aggregation is separate (unique cells);
 * day trails need these spaced samples recorded.
 *
 * Do **not** use an absolute max-distance cap independent of time: after a stretch of urban
 * GPS rejects (accuracy), the walker may be kilometres from [AcceptedFix]. A hard 2 km jump
 * gate then permanently rejects every later fix and leaves only sparse clusters on the map.
 * Teleports are caught by implied speed; short-window jumps catch instant fused spikes.
 */
object LocationSampleFilter {
    // Urban canyon fused fixes often report 80–150 m; 80 was rejecting most downtown samples.
    const val MaxAccuracyMeters: Float = 150f

    // Below one geohash-9 cell so a real step into the next cell is kept; still drops ~1–8 m jitter.
    const val MinMoveMeters: Double = 12.0

    // After a pause, allow a nearby fix (new day at home / resume after sitting) so the trail
    // does not stay stuck on yesterday's lastAccepted until the walker moves 12+ m.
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
        if (distance < MinMoveMeters && dtMs < MinMoveBypassMs) {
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
