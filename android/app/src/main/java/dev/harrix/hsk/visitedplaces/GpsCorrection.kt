package dev.harrix.hsk.visitedplaces

import kotlin.math.cos

/**
 * Constant GPS bias captured when the user marks their true place on the map.
 *
 * Later fixes keep the same north/east offset, so the trail follows movement from that
 * marked point. [apply] is a no-op when correction is off.
 */
object GpsCorrection {
    private const val METERS_PER_DEGREE_LAT = 111_320.0

    data class Anchor(
        val gpsLatitude: Double,
        val gpsLongitude: Double,
        val trueLatitude: Double,
        val trueLongitude: Double,
    )

    fun apply(
        anchor: Anchor?,
        latitude: Double,
        longitude: Double,
    ): Pair<Double, Double> {
        if (anchor == null) {
            return latitude to longitude
        }
        val northMeters = (anchor.trueLatitude - anchor.gpsLatitude) * METERS_PER_DEGREE_LAT
        val eastMeters =
            (anchor.trueLongitude - anchor.gpsLongitude) *
                METERS_PER_DEGREE_LAT *
                cos(Math.toRadians(anchor.gpsLatitude))
        val outLat = latitude + northMeters / METERS_PER_DEGREE_LAT
        val cosLat = cos(Math.toRadians(latitude)).coerceAtLeast(0.01)
        val outLng = longitude + eastMeters / (METERS_PER_DEGREE_LAT * cosLat)
        return outLat to outLng
    }
}
