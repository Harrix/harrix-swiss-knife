package dev.harrix.hsk.visitedplaces

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class GeohashTest {
    @Test
    fun encode_moscow_precision7_isStable() {
        val cell = Geohash.encode(55.7558, 37.6173, 7)
        assertEquals(7, cell.length)
        val (lat, lng) = Geohash.decodeCenter(cell)
        assertTrue(kotlin.math.abs(lat - 55.7558) < 0.02)
        assertTrue(kotlin.math.abs(lng - 37.6173) < 0.02)
        assertEquals(cell, Geohash.encode(lat, lng, 7))
    }

    @Test
    fun haversine_samePoint_isZero() {
        assertEquals(0.0, Geohash.haversineMeters(10.0, 20.0, 10.0, 20.0), 0.001)
    }
}
