package dev.harrix.hsk.visitedplaces

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class LocationSampleFilterTest {
    @Test
    fun live_rejectsPoorAccuracy() {
        val result =
            LocationSampleFilter.evaluateLive(
                latitude = 55.0,
                longitude = 37.0,
                accuracyMeters = 200f,
                timeMs = 1_000L,
                lastAccepted = null,
            )
        assertTrue(result is LocationFilterResult.Reject)
        assertEquals("accuracy", (result as LocationFilterResult.Reject).reason)
    }

    @Test
    fun live_rejectsShortWindowTeleportJump() {
        val last =
            LocationSampleFilter.AcceptedFix(
                latitude = 55.0,
                longitude = 37.0,
                timeMs = 1_000L,
                cellId = "u8v",
            )
        val result =
            LocationSampleFilter.evaluateLive(
                latitude = 59.9,
                longitude = 30.3,
                accuracyMeters = 20f,
                timeMs = 1_000L + 30_000L,
                lastAccepted = last,
            )
        assertTrue(result is LocationFilterResult.Reject)
        assertEquals("jump", (result as LocationFilterResult.Reject).reason)
    }

    @Test
    fun live_acceptsLongGapAfterUrbanGpsOutage() {
        val last =
            LocationSampleFilter.AcceptedFix(
                latitude = 55.70,
                longitude = 37.55,
                timeMs = 1_000L,
                cellId = "ucfv0",
            )
        // ~3.5 km away after 40 minutes of rejected downtown fixes — must resume the trail.
        val result =
            LocationSampleFilter.evaluateLive(
                latitude = 55.73,
                longitude = 37.58,
                accuracyMeters = 40f,
                timeMs = 1_000L + 40L * 60_000L,
                lastAccepted = last,
            )
        assertTrue(result is LocationFilterResult.Accept)
    }

    @Test
    fun live_acceptsUrbanAccuracyUnder150m() {
        val result =
            LocationSampleFilter.evaluateLive(
                latitude = 55.75,
                longitude = 37.62,
                accuracyMeters = 120f,
                timeMs = 1_000L,
                lastAccepted = null,
            )
        assertTrue(result is LocationFilterResult.Accept)
    }

    @Test
    fun live_rejectsStaleTimestampInsteadOfFalseSpeed() {
        val last =
            LocationSampleFilter.AcceptedFix(
                latitude = 55.7558,
                longitude = 37.6173,
                timeMs = 10_000L,
                cellId = "ucfv0",
            )
        // Cached fused fix older than last manual/"I'm here" — must not look like 1000 km/h.
        val result =
            LocationSampleFilter.evaluateLive(
                latitude = 55.7560,
                longitude = 37.6175,
                accuracyMeters = 15f,
                timeMs = 9_000L,
                lastAccepted = last,
            )
        assertTrue(result is LocationFilterResult.Reject)
        assertEquals("stale", (result as LocationFilterResult.Reject).reason)
    }

    @Test
    fun live_rejectsStandingJitterUnderMinMoveWithoutNeedingDbNoise() {
        val last =
            LocationSampleFilter.AcceptedFix(
                latitude = 55.7558,
                longitude = 37.6173,
                timeMs = 1_000L,
                cellId = "ucfv0",
            )
        val same =
            LocationSampleFilter.evaluateLive(
                latitude = last.latitude,
                longitude = last.longitude,
                accuracyMeters = 15f,
                timeMs = 1_000L + 5_000L,
                lastAccepted = last,
            )
        assertEquals("too_close", (same as LocationFilterResult.Reject).reason)
        // ~11 m east — still under MinMoveMeters (20).
        val near =
            LocationSampleFilter.evaluateLive(
                latitude = last.latitude,
                longitude = last.longitude + 0.00015,
                accuracyMeters = 15f,
                timeMs = 1_000L + 10_000L,
                lastAccepted = last,
            )
        assertEquals("too_close", (near as LocationFilterResult.Reject).reason)
        // ~28 m east — enough to record the next trail step.
        val moved =
            LocationSampleFilter.evaluateLive(
                latitude = last.latitude,
                longitude = last.longitude + 0.0004,
                accuracyMeters = 15f,
                timeMs = 1_000L + 15_000L,
                lastAccepted = last,
            )
        assertTrue(moved is LocationFilterResult.Accept)
    }

    @Test
    fun live_rejectsImplausibleSpeedBelowJumpDistance() {
        val last = LocationSampleFilter.AcceptedFix(55.0, 37.0, 1_000L, "u8v")
        val result = LocationSampleFilter.evaluateLive(55.001, 37.0, 5f, 2_000L, last)
        assertEquals(LocationFilterResult.Reject("speed"), result)
    }

    @Test
    fun live_stillRejectsSameCourtyardAfterLongPause() {
        val last =
            LocationSampleFilter.AcceptedFix(
                latitude = 55.7558,
                longitude = 37.6173,
                timeMs = 1_000L,
                cellId = "ucfv0",
            )
        // Overnight GPS at the same desk must not grow the trail or reject table.
        val result =
            LocationSampleFilter.evaluateLive(
                latitude = 55.75581,
                longitude = 37.61731,
                accuracyMeters = 15f,
                timeMs = 1_000L + 3L * 60_000L,
                lastAccepted = last,
            )
        assertEquals("too_close", (result as LocationFilterResult.Reject).reason)
    }

    @Test
    fun live_acceptsShortWalkPastMinMove() {
        val last =
            LocationSampleFilter.AcceptedFix(
                latitude = 55.7558,
                longitude = 37.6173,
                timeMs = 1_000L,
                cellId = "ucfv0",
            )
        // ~25 m courtyard step — past MinMoveMeters, keep the trail point.
        val result =
            LocationSampleFilter.evaluateLive(
                latitude = 55.75602,
                longitude = 37.6173,
                accuracyMeters = 15f,
                timeMs = 1_000L + 20_000L,
                lastAccepted = last,
            )
        assertTrue(result is LocationFilterResult.Accept)
    }

    @Test
    fun live_acceptsWalkingStep() {
        val last =
            LocationSampleFilter.AcceptedFix(
                latitude = 55.7558,
                longitude = 37.6173,
                timeMs = 1_000L,
                cellId = "ucfv0",
            )
        // ~40 m along a street over 30 s — real walk, keep the trail point.
        val result =
            LocationSampleFilter.evaluateLive(
                latitude = 55.75615,
                longitude = 37.6173,
                accuracyMeters = 15f,
                timeMs = 1_000L + 30_000L,
                lastAccepted = last,
            )
        assertTrue(result is LocationFilterResult.Accept)
    }

    @Test
    fun dwellGate_requiresSecondSample() {
        val gate = CellDwellGate(sampleCount = 2, minDwellMs = 60_000L)
        assertTrue(!gate.onAcceptedSample("abc", 1_000L))
        assertTrue(gate.onAcceptedSample("abc", 2_000L))
    }
}
