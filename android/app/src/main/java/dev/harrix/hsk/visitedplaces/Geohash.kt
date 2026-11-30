package dev.harrix.hsk.visitedplaces

import kotlin.math.asin
import kotlin.math.cos
import kotlin.math.pow
import kotlin.math.sin
import kotlin.math.sqrt

/**
 * Compact geohash encode/decode for visit aggregation.
 *
 * Precision 9 ≈ 19 m cells — dense enough for neighborhood walks / photo coverage.
 */
object Geohash {
    const val DEFAULT_PRECISION: Int = 9

    private const val Base32 = "0123456789bcdefghjkmnpqrstuvwxyz"

    fun encode(
        latitude: Double,
        longitude: Double,
        precision: Int = DEFAULT_PRECISION,
    ): String {
        require(precision in 1..12) { "precision out of range" }
        var latMin = -90.0
        var latMax = 90.0
        var lonMin = -180.0
        var lonMax = 180.0
        var bit = 0
        var ch = 0
        var even = true
        val geohash = StringBuilder(precision)
        while (geohash.length < precision) {
            if (even) {
                val mid = (lonMin + lonMax) / 2.0
                if (longitude >= mid) {
                    ch = ch or (1 shl (4 - bit))
                    lonMin = mid
                } else {
                    lonMax = mid
                }
            } else {
                val mid = (latMin + latMax) / 2.0
                if (latitude >= mid) {
                    ch = ch or (1 shl (4 - bit))
                    latMin = mid
                } else {
                    latMax = mid
                }
            }
            even = !even
            if (bit < 4) {
                bit++
            } else {
                geohash.append(Base32[ch])
                bit = 0
                ch = 0
            }
        }
        return geohash.toString()
    }

    fun decodeCenter(cellId: String): Pair<Double, Double> {
        val (latMin, latMax, lonRange) = boundingBox(cellId)
        val (lonMin, lonMax) = lonRange
        return (latMin + latMax) / 2.0 to (lonMin + lonMax) / 2.0
    }

    fun boundingBox(cellId: String): Triple<Double, Double, Pair<Double, Double>> {
        var latMin = -90.0
        var latMax = 90.0
        var lonMin = -180.0
        var lonMax = 180.0
        var even = true
        for (c in cellId) {
            val cd = Base32.indexOf(c)
            require(cd >= 0) { "invalid geohash char: $c" }
            val refined = refineBounds(cd, even, latMin, latMax, lonMin, lonMax)
            latMin = refined.latMin
            latMax = refined.latMax
            lonMin = refined.lonMin
            lonMax = refined.lonMax
            even = refined.nextEven
        }
        return Triple(latMin, latMax, lonMin to lonMax)
    }

    private data class Bounds(
        val latMin: Double,
        val latMax: Double,
        val lonMin: Double,
        val lonMax: Double,
        val nextEven: Boolean,
    )

    private fun refineBounds(
        cd: Int,
        startEven: Boolean,
        latMinIn: Double,
        latMaxIn: Double,
        lonMinIn: Double,
        lonMaxIn: Double,
    ): Bounds {
        var latMin = latMinIn
        var latMax = latMaxIn
        var lonMin = lonMinIn
        var lonMax = lonMaxIn
        var even = startEven
        for (mask in intArrayOf(16, 8, 4, 2, 1)) {
            if (even) {
                val mid = (lonMin + lonMax) / 2.0
                if ((cd and mask) != 0) lonMin = mid else lonMax = mid
            } else {
                val mid = (latMin + latMax) / 2.0
                if ((cd and mask) != 0) latMin = mid else latMax = mid
            }
            even = !even
        }
        return Bounds(latMin, latMax, lonMin, lonMax, even)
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
