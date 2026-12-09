package dev.harrix.hsk.visitedplaces

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.util.Log

/**
 * Restarts Live tracking after process death or device reboot when the user left tracking on.
 */
object VisitedPlacesTrackingBootstrap {
    private const val TAG = "VisitedPlacesTrack"

    fun ensureRunning(context: Context) {
        val app = context.applicationContext
        if (!VisitedPlacesPreferences(app).trackingEnabled) {
            return
        }
        Log.i(TAG, "ensuring Live tracking service is running")
        VisitedPlacesLocationService.start(app)
    }
}

/** Boot / package-replaced entry that restores the foreground location collector. */
class VisitedPlacesBootReceiver : BroadcastReceiver() {
    override fun onReceive(
        context: Context,
        intent: Intent?,
    ) {
        when (intent?.action) {
            Intent.ACTION_BOOT_COMPLETED,
            Intent.ACTION_LOCKED_BOOT_COMPLETED,
            Intent.ACTION_MY_PACKAGE_REPLACED,
            -> VisitedPlacesTrackingBootstrap.ensureRunning(context)

            else -> Unit
        }
    }
}
