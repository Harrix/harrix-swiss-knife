package dev.harrix.hsk.visitedplaces

import kotlin.math.asin
import kotlin.math.cos
import kotlin.math.floor
import kotlin.math.pow
import kotlin.math.sin
import kotlin.math.sqrt

/**
 * Visit aggregation into a fixed local-meter grid.
 *
 * Default cell size is 10 m — between geohash-8 (~19–38 m) and geohash-9 (~5 m).
 * Cell ids look like `m10:<northIndex>:<eastIndex>` so upgrades never collide with old geohashes.
 */
object Geohash {
    const val CELL_SIZE_METERS: Double = 10.0

    /** Kept for call-site compatibility; grid size is [CELL_SIZE_METERS], not geohash length. */
    const val DEFAULT_PRECISION: Int = 10

    private const val METERS_PER_DEG_LAT = 111_320.0
    private const val ID_PREFIX = "m10:"

    fun encode(
        latitude: Double,
        longitude: Double,
        @Suppress("UNUSED_PARAMETER") precision: Int = DEFAULT_PRECISION,
    ): String {
        val northIndex = floor(latitude * METERS_PER_DEG_LAT / CELL_SIZE_METERS).toLong()
        val latForLonScale = (northIndex + 0.5) * CELL_SIZE_METERS / METERS_PER_DEG_LAT
        val metersPerDegLon =
            (METERS_PER_DEG_LAT * cos(Math.toRadians(latForLonScale))).coerceAtLeast(1e-6)
        val eastIndex = floor(longitude * metersPerDegLon / CELL_SIZE_METERS).toLong()
        return "$ID_PREFIX$northIndex:$eastIndex"
    }

    fun decodeCenter(cellId: String): Pair<Double, Double> {
        val body = cellId.removePrefix(ID_PREFIX)
        val parts = body.split(':')
        require(parts.size == 2) { "invalid visit cell id: $cellId" }
        val northIndex = parts[0].toLong()
        val eastIndex = parts[1].toLong()
        val northMeters = (northIndex + 0.5) * CELL_SIZE_METERS
        val latitude = northMeters / METERS_PER_DEG_LAT
        val metersPerDegLon =
            (METERS_PER_DEG_LAT * cos(Math.toRadians(latitude))).coerceAtLeast(1e-6)
        val eastMeters = (eastIndex + 0.5) * CELL_SIZE_METERS
        val longitude = eastMeters / metersPerDegLon
        return latitude to longitude
    }

    fun haversineMeters(
        lat1: Double,
        lon1: Double,
        lat2: Double,
        lon2: Double,
    ): Double {
        val r = 6_371_000.0
        val dLat = Math.toRadians(lat2 - lat1)
        val dLon = Math.toRadians(lon2 - lon1)
        val a =
            sin(dLat / 2).pow(2) +
                cos(Math.toRadians(lat1)) *
                cos(Math.toRadians(lat2)) *
                sin(dLon / 2).pow(2)
        return 2 * r * asin(sqrt(a))
    }
}
