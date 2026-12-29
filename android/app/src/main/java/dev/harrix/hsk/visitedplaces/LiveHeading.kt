package dev.harrix.hsk.visitedplaces

import android.location.Location
import kotlin.math.atan2
import kotlin.math.cos
import kotlin.math.sin

/** Heading for the current-location marker: GPS course, otherwise recent movement. */
object LiveHeading {
    const val MIN_MOVE_METERS: Double = 8.0
    const val MIN_SPEED_MPS: Float = 0.6f

    fun fromLocation(location: Location): Float? {
        if (location.hasBearing() && location.hasSpeed() && location.speed >= MIN_SPEED_MPS) {
            return location.bearing
        }
        return null
    }

    fun fromMovement(
        previousLatitude: Double,
        previousLongitude: Double,
        latitude: Double,
        longitude: Double,
    ): Float? {
        val moved =
            Geohash.haversineMeters(
                previousLatitude,
                previousLongitude,
                latitude,
                longitude,
            )
        if (moved < MIN_MOVE_METERS) {
            return null
        }
        return bearingDegrees(previousLatitude, previousLongitude, latitude, longitude)
    }

    fun bearingDegrees(
        fromLatitude: Double,
        fromLongitude: Double,
        toLatitude: Double,
        toLongitude: Double,
    ): Float {
        val lat1 = Math.toRadians(fromLatitude)
        val lat2 = Math.toRadians(toLatitude)
        val dLon = Math.toRadians(toLongitude - fromLongitude)
        val y = sin(dLon) * cos(lat2)
        val x = cos(lat1) * sin(lat2) - sin(lat1) * cos(lat2) * cos(dLon)
        val degrees = Math.toDegrees(atan2(y, x))
        return ((degrees + 360.0) % 360.0).toFloat()
    }
}
