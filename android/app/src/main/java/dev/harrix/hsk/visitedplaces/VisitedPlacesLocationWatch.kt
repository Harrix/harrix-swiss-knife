package dev.harrix.hsk.visitedplaces

import android.annotation.SuppressLint
import android.content.Context
import android.os.Looper
import com.google.android.gms.location.LocationCallback
import com.google.android.gms.location.LocationRequest
import com.google.android.gms.location.LocationResult
import com.google.android.gms.location.LocationServices
import com.google.android.gms.location.Priority

/** Foreground GPS watch so the map can show the current-location marker. */
internal class VisitedPlacesLocationWatch(
    context: Context,
) {
    private val app = context.applicationContext
    private val fused = LocationServices.getFusedLocationProviderClient(app)
    private val preferences = VisitedPlacesPreferences(app)
    private var callback: LocationCallback? = null
    private var previous: RawLiveFix? = preferences.lastRawFix()

    @SuppressLint("MissingPermission")
    fun start() {
        if (callback != null || !app.trackingAccess().precise) {
            return
        }
        val listener =
            object : LocationCallback() {
                override fun onLocationResult(result: LocationResult) {
                    val location = result.lastLocation ?: return
                    val heading =
                        LiveHeading.fromLocation(location)
                            ?: previous?.let { last ->
                                LiveHeading.fromMovement(
                                    last.latitude,
                                    last.longitude,
                                    location.latitude,
                                    location.longitude,
                                )
                            }
                    val accuracy = if (location.hasAccuracy()) location.accuracy else null
                    val fix =
                        RawLiveFix(
                            latitude = location.latitude,
                            longitude = location.longitude,
                            accuracyMeters = accuracy,
                            bearingDegrees = heading,
                            timeMs = System.currentTimeMillis(),
                        )
                    previous = fix
                    preferences.saveLastRawFix(fix)
                    VisitedPlacesLiveFixBus.publish(fix)
                }
            }
        callback = listener
        val request =
            LocationRequest
                .Builder(Priority.PRIORITY_HIGH_ACCURACY, INTERVAL_MS)
                .setMinUpdateIntervalMillis(MIN_INTERVAL_MS)
                .setMinUpdateDistanceMeters(0f)
                .setWaitForAccurateLocation(false)
                .build()
        fused.requestLocationUpdates(request, listener, Looper.getMainLooper())
    }

    fun stop() {
        val listener = callback ?: return
        callback = null
        fused.removeLocationUpdates(listener)
    }

    companion object {
        private const val INTERVAL_MS = 2_000L
        private const val MIN_INTERVAL_MS = 1_000L
    }
}
