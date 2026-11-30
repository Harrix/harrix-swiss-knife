package dev.harrix.hsk.visitedplaces

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class GeohashTest {
    @Test
    fun encode_moscow_defaultPrecision_isStable() {
        val cell = Geohash.encode(55.7558, 37.6173)
        assertEquals(Geohash.DEFAULT_PRECISION, cell.length)
        val (lat, lng) = Geohash.decodeCenter(cell)
        assertTrue(kotlin.math.abs(lat - 55.7558) < 0.001)
        assertTrue(kotlin.math.abs(lng - 37.6173) < 0.001)
        assertEquals(cell, Geohash.encode(lat, lng))
    }

    @Test
    fun haversine_samePoint_isZero() {
        assertEquals(0.0, Geohash.haversineMeters(10.0, 20.0, 10.0, 20.0), 0.001)
    }
}
