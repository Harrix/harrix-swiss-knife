package dev.harrix.hsk.visitedplaces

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
    }

    @Test
    fun live_rejectsTeleportJump() {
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
                timeMs = 2_000L,
                lastAccepted = last,
            )
        assertTrue(result is LocationFilterResult.Reject)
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
        val result =
            LocationSampleFilter.evaluateLive(
                latitude = 55.7560,
                longitude = 37.6175,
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
