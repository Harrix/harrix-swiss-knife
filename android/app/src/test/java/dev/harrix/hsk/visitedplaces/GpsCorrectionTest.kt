package dev.harrix.hsk.visitedplaces

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class GpsCorrectionTest {
    @Test
    fun apply_withoutAnchorLeavesFixUnchanged() {
        val (lat, lng) = GpsCorrection.apply(null, 55.75, 37.62)
        assertEquals(55.75, lat, 0.0)
        assertEquals(37.62, lng, 0.0)
    }

    @Test
    fun apply_shiftsLaterFixesByTheMarkedOffset() {
        val anchor =
            GpsCorrection.Anchor(
                gpsLatitude = 55.7500,
                gpsLongitude = 37.6200,
                trueLatitude = 55.7510,
                trueLongitude = 37.6210,
            )
        val (lat, lng) = GpsCorrection.apply(anchor, 55.7505, 37.6204)
        assertEquals(55.7515, lat, 1e-6)
        assertEquals(37.6214, lng, 1e-5)
        val moved =
            Geohash.haversineMeters(anchor.trueLatitude, anchor.trueLongitude, lat, lng)
        val rawMove = Geohash.haversineMeters(55.7500, 37.6200, 55.7505, 37.6204)
        assertEquals(rawMove, moved, 2.0)
        assertTrue(moved > 20.0)
    }

    @Test
    fun heading_fromEastwardMovePointsEast() {
        val heading = LiveHeading.bearingDegrees(55.75, 37.62, 55.75, 37.63)
        assertEquals(90f, heading, 2f)
    }
}
