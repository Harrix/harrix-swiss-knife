package dev.harrix.hsk.visitedplaces

import android.Manifest
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.location.LocationManager
import android.os.Build
import android.os.UserManager
import androidx.annotation.MainThread
import androidx.core.content.ContextCompat
import androidx.core.location.LocationManagerCompat

/** Reconcile the saved opt-in while an activity is visible; never enables tracking. */
object VisitedPlacesTrackingBootstrap {
    @MainThread
    fun ensureRunning(context: Context) {
        VisitedPlacesLocationService.start(context)
    }
}

internal fun Context.isTrackerUserUnlocked(): Boolean = getSystemService(UserManager::class.java)?.isUserUnlocked == true

// The opt-in is in credential-encrypted storage. Do not even open it during direct boot.
internal fun Context.isTrackingRequested(): Boolean = isTrackerUserUnlocked() && VisitedPlacesPreferences(this).trackingEnabled

internal data class TrackingAccess(val precise: Boolean, val locationEnabled: Boolean, val background: Boolean) {
    fun allowsStart(fromBackground: Boolean): Boolean = precise && locationEnabled && (!fromBackground || background)
}

internal fun Context.trackingAccess(): TrackingAccess {
    fun granted(permission: String) = ContextCompat.checkSelfPermission(this, permission) == PackageManager.PERMISSION_GRANTED
    val manager = getSystemService(LocationManager::class.java)
    return TrackingAccess(
        precise = granted(Manifest.permission.ACCESS_FINE_LOCATION),
        locationEnabled = manager != null && LocationManagerCompat.isLocationEnabled(manager),
        background = Build.VERSION.SDK_INT < Build.VERSION_CODES.Q || granted(Manifest.permission.ACCESS_BACKGROUND_LOCATION),
    )
}

/** System-only, post-unlock restore; while-in-use permission alone is not enough here. */
class VisitedPlacesBootReceiver : BroadcastReceiver() {
    override fun onReceive(
        context: Context,
        intent: Intent?,
    ) {
        when (intent?.action) {
            Intent.ACTION_BOOT_COMPLETED,
            Intent.ACTION_MY_PACKAGE_REPLACED,
            -> VisitedPlacesLocationService.requestStart(context, fromBackground = true)

            else -> Unit
        }
    }
}

/** Notification action: opt out without launching a service if the collector is already gone. */
class VisitedPlacesStopReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent?) {
        if (intent?.action == VisitedPlacesLocationService.ACTION_STOP) VisitedPlacesLocationService.stop(context)
    }
}
