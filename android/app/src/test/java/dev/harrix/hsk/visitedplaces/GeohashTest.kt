package dev.harrix.hsk.visitedplaces

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import kotlin.math.abs

class GeohashTest {
    @Test
    fun encode_moscow_roundTripsNearCenter() {
        val cell = Geohash.encode(55.7558, 37.6173)
        assertTrue(cell.startsWith("m10:"))
        val (lat, lng) = Geohash.decodeCenter(cell)
        assertTrue(abs(lat - 55.7558) < 0.0002)
        assertTrue(abs(lng - 37.6173) < 0.0002)
        assertEquals(cell, Geohash.encode(lat, lng))
    }

    @Test
    fun encode_pointsTenMetersApart_useDifferentCells() {
        val lat = 55.7558
        val lng = 37.6173
        val base = Geohash.encode(lat, lng)
        val north =
            Geohash.encode(
                lat + (Geohash.CELL_SIZE_METERS + 1.0) / 111_320.0,
                lng,
            )
        assertNotEquals(base, north)
    }

    @Test
    fun encode_pointsInsideSameTenMeterCell_shareId() {
        val lat = 55.7558
        val lng = 37.6173
        val base = Geohash.encode(lat, lng)
        val nearby =
            Geohash.encode(
                lat + 2.0 / 111_320.0,
                lng,
            )
        assertEquals(base, nearby)
    }

    @Test
    fun haversine_samePoint_isZero() {
        assertEquals(0.0, Geohash.haversineMeters(10.0, 20.0, 10.0, 20.0), 0.001)
    }
}
