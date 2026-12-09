package dev.harrix.hsk.visitedplaces

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.os.Build
import android.os.IBinder
import android.os.Looper
import android.os.SystemClock
import android.util.Log
import androidx.core.app.NotificationCompat
import androidx.core.content.ContextCompat
import com.google.android.gms.location.LocationCallback
import com.google.android.gms.location.LocationRequest
import com.google.android.gms.location.LocationResult
import com.google.android.gms.location.LocationServices
import com.google.android.gms.location.Priority
import dev.harrix.hsk.MainActivity
import dev.harrix.hsk.R

/** Foreground fused-location collector for live visit cells. */
class VisitedPlacesLocationService : Service() {
    private val fused by lazy { LocationServices.getFusedLocationProviderClient(this) }
    private lateinit var preferences: VisitedPlacesPreferences
    private lateinit var database: VisitedPlacesDatabase
    private lateinit var ingest: LiveVisitIngest

    private val callback =
        object : LocationCallback() {
            override fun onLocationResult(result: LocationResult) {
                val locations = result.locations.ifEmpty { listOfNotNull(result.lastLocation) }
                var changed = false
                for (location in locations) {
                    val accepted =
                        ingest.onLocation(
                            latitude = location.latitude,
                            longitude = location.longitude,
                            accuracyMeters = if (location.hasAccuracy()) location.accuracy else null,
                            // Wall-clock receive time: location.time is often a stale cached fix
                            // that sorts before the last manual/"I'm here" and false-rejects speed.
                            timeMs = receiveTimeMs(location),
                        )
                    changed = true
                    if (!accepted) {
                        Log.d(TAG, "live sample rejected: ${preferences.lastRejectReason}")
                    }
                }
                if (changed) {
                    refreshNotification()
                }
            }
        }

    override fun onCreate() {
        super.onCreate()
        preferences = VisitedPlacesPreferences(this)
        database = VisitedPlacesDatabase(this)
        ingest = LiveVisitIngest(database, preferences)
        ensureChannel()
    }

    override fun onStartCommand(
        intent: Intent?,
        flags: Int,
        startId: Int,
    ): Int {
        when (intent?.action) {
            ACTION_STOP -> {
                stopTracking(userRequested = true)
                return START_NOT_STICKY
            }

            else -> startTracking()
        }
        // Sticky so Android restarts us after a kill while tracking stays enabled.
        return START_STICKY
    }

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onDestroy() {
        runCatching { fused.removeLocationUpdates(callback) }
        super.onDestroy()
    }

    private fun startTracking() {
        preferences.trackingEnabled = true
        val notification = buildNotification(todayStats())
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            startForeground(
                NOTIFICATION_ID,
                notification,
                ServiceInfo.FOREGROUND_SERVICE_TYPE_LOCATION,
            )
        } else {
            startForeground(NOTIFICATION_ID, notification)
        }
        val request =
            LocationRequest
                .Builder(Priority.PRIORITY_HIGH_ACCURACY, INTERVAL_MS)
                .setMinUpdateIntervalMillis(MIN_INTERVAL_MS)
                .setMinUpdateDistanceMeters(MIN_DISTANCE_METERS)
                .setWaitForAccurateLocation(false)
                .build()
        try {
            fused.requestLocationUpdates(request, callback, Looper.getMainLooper())
        } catch (_: SecurityException) {
            Log.w(TAG, "location permission missing; stopping tracking")
            stopTracking(userRequested = true)
        }
    }

    private fun stopTracking(userRequested: Boolean) {
        if (userRequested) {
            preferences.trackingEnabled = false
        }
        runCatching { fused.removeLocationUpdates(callback) }
        stopForeground(STOP_FOREGROUND_REMOVE)
        stopSelf()
    }

    private fun ensureChannel() {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.O) {
            return
        }
        val manager = getSystemService(NotificationManager::class.java) ?: return
        val channel =
            NotificationChannel(
                CHANNEL_ID,
                getString(R.string.visited_places_notification_channel),
                NotificationManager.IMPORTANCE_LOW,
            ).apply {
                description = getString(R.string.visited_places_notification_channel_desc)
                setShowBadge(false)
            }
        manager.createNotificationChannel(channel)
    }

    private fun todayStats(): LiveSampleStats {
        val start = VisitDay.startOfDay(System.currentTimeMillis())
        return database.liveSampleStats(start, VisitDay.endOfDay(start))
    }

    private fun refreshNotification() {
        val manager = getSystemService(NotificationManager::class.java) ?: return
        manager.notify(NOTIFICATION_ID, buildNotification(todayStats()))
    }

    private fun buildNotification(stats: LiveSampleStats): Notification {
        val openIntent =
            PendingIntent.getActivity(
                this,
                0,
                Intent(this, MainActivity::class.java),
                PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
            )
        val stopIntent =
            PendingIntent.getService(
                this,
                1,
                Intent(this, VisitedPlacesLocationService::class.java).setAction(ACTION_STOP),
                PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
            )
        val tooClose = stats.rejectsByReason["too_close"] ?: 0
        val otherRejected = (stats.rejectedCount - tooClose).coerceAtLeast(0)
        val text =
            getString(
                R.string.visited_places_notification_stats,
                stats.acceptedCount,
                stats.rejectedCount,
                tooClose,
                otherRejected,
            )
        return NotificationCompat
            .Builder(this, CHANNEL_ID)
            .setSmallIcon(R.mipmap.ic_launcher)
            .setContentTitle(getString(R.string.visited_places_notification_title))
            .setContentText(text)
            .setStyle(NotificationCompat.BigTextStyle().bigText(text))
            .setContentIntent(openIntent)
            .setOngoing(true)
            .setOnlyAlertOnce(true)
            .setForegroundServiceBehavior(NotificationCompat.FOREGROUND_SERVICE_IMMEDIATE)
            .addAction(
                0,
                getString(R.string.visited_places_notification_stop),
                stopIntent,
            )
            .build()
    }

    private fun receiveTimeMs(location: android.location.Location): Long {
        val now = System.currentTimeMillis()
        val elapsedNanos = location.elapsedRealtimeNanos
        if (elapsedNanos > 0L) {
            val ageMs =
                ((SystemClock.elapsedRealtimeNanos() - elapsedNanos) / 1_000_000L).coerceAtLeast(0L)
            // Drop absurd ages; otherwise stamp with wall clock minus age.
            if (ageMs <= MAX_FIX_AGE_MS) {
                return now - ageMs
            }
        }
        return now
    }

    companion object {
        const val ACTION_STOP: String = "dev.harrix.hsk.visitedplaces.STOP"
        private const val TAG = "VisitedPlacesTrack"
        private const val CHANNEL_ID = "visited_places_tracking"
        private const val NOTIFICATION_ID = 47201
        private const val MAX_FIX_AGE_MS = 60_000L

        // Dense enough for a neighborhood walk trail (geohash-9 ≈ 19 m cells).
        private const val INTERVAL_MS = 5_000L
        private const val MIN_INTERVAL_MS = 2_000L

        // Deliver short walking steps; ingest only drops ~3 m standing jitter.
        private const val MIN_DISTANCE_METERS = 5f

        fun start(context: Context) {
            val intent = Intent(context, VisitedPlacesLocationService::class.java)
            ContextCompat.startForegroundService(context, intent)
        }

        fun stop(context: Context) {
            val intent =
                Intent(context, VisitedPlacesLocationService::class.java).setAction(ACTION_STOP)
            context.startService(intent)
        }
    }
}
