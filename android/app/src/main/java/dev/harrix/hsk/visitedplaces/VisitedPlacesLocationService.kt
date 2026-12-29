package dev.harrix.hsk.visitedplaces

import android.Manifest
import android.annotation.SuppressLint
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.content.pm.ServiceInfo
import android.database.sqlite.SQLiteException
import android.location.Location
import android.os.Build
import android.os.Handler
import android.os.IBinder
import android.os.Looper
import android.os.SystemClock
import android.util.Log
import androidx.annotation.MainThread
import androidx.core.app.NotificationCompat
import androidx.core.content.ContextCompat
import com.google.android.gms.location.LocationAvailability
import com.google.android.gms.location.LocationCallback
import com.google.android.gms.location.LocationRequest
import com.google.android.gms.location.LocationResult
import com.google.android.gms.location.LocationServices
import com.google.android.gms.location.Priority
import dev.harrix.hsk.MainActivity
import dev.harrix.hsk.R
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import java.lang.ref.WeakReference

/** Actual state in this process, independent of the persisted tracking opt-in. */
enum class TrackingState { Stopped, Starting, WaitingForFix, Recording, Unavailable }

/** All timestamps here use elapsed realtime, including time spent asleep. */
internal class TrackingFixMonitor(private val startedMs: Long) {
    var registered = false
    private var lastFixMs: Long? = null

    fun noteFix(fixMs: Long, nowMs: Long): Boolean {
        if (fixMs <= 0L || nowMs - fixMs !in 0L..FRESH_FIX_MS) return false
        lastFixMs = maxOf(lastFixMs ?: fixMs, fixMs)
        return true
    }

    fun providerUnavailable() {
        lastFixMs = null
    }

    fun state(nowMs: Long): TrackingState {
        val latest = lastFixMs
        return when {
            !registered && nowMs - startedMs >= START_TIMEOUT_MS -> TrackingState.Unavailable
            !registered -> TrackingState.Starting
            latest != null && nowMs - latest in 0L..FRESH_FIX_MS -> TrackingState.Recording
            else -> TrackingState.WaitingForFix
        }
    }

    companion object {
        const val START_TIMEOUT_MS = 60_000L
        private const val FRESH_FIX_MS = 60_000L
    }
}

/** Foreground fused-location collector. Start, stop and provider events are serialized on main. */
class VisitedPlacesLocationService : Service() {
    private val fused by lazy { LocationServices.getFusedLocationProviderClient(this) }
    private val databaseDelegate = lazy { VisitedPlacesDatabase(this) }
    private val database by databaseDelegate
    private val preferences by lazy { VisitedPlacesPreferences(this) }
    private val ingest by lazy { LiveVisitIngest(database, preferences) }
    private var previousRawFix: RawLiveFix? = null
    private var callback: LocationCallback? = null
    private lateinit var monitor: TrackingFixMonitor
    private var notificationDay: Long? = null
    private var latestStartId = 0

    private val heartbeat =
        object : Runnable {
            override fun run() {
                if (callback == null || !canContinue()) return
                val next = monitor.state(SystemClock.elapsedRealtime())
                if (next == TrackingState.Unavailable) {
                    fail("location registration timed out")
                    return
                }
                mutableState.value = next
                refreshNotification() // Also rolls the local day over when no fixes arrive.
                handler.postDelayed(this, HEALTH_INTERVAL_MS)
            }
        }

    private fun createCallback() = object : LocationCallback() {
        override fun onLocationAvailability(availability: LocationAvailability) {
            if (callback === this && !availability.isLocationAvailable) {
                monitor.providerUnavailable()
                mutableState.value = monitor.state(SystemClock.elapsedRealtime())
            }
        }

        override fun onLocationResult(result: LocationResult) {
            if (callback !== this || !canContinue()) return
            val now = SystemClock.elapsedRealtime()
            val wallTime = System.currentTimeMillis()
            try {
                for (location in result.locations) {
                    val fixTime = location.elapsedRealtimeNanos / 1_000_000L
                    val accuracy = if (location.hasAccuracy()) location.accuracy else null
                    val sampleTime = if (fixTime in 1L..now) wallTime - (now - fixTime) else wallTime
                    if (monitor.noteFix(fixTime, now)) {
                        publishRawFix(location, accuracy, sampleTime)
                        ingest.onLocation(location.latitude, location.longitude, accuracy, sampleTime)
                    } else {
                        // Keep the diagnostic, without turning a cached fix into a current visit.
                        ingest.recordReject(location.latitude, location.longitude, accuracy, sampleTime, "stale")
                    }
                }
                mutableState.value = monitor.state(now)
                if (result.locations.isNotEmpty()) refreshNotification(force = true)
            } catch (e: SQLiteException) {
                fail("could not save live location", e)
            }
        }
    }

    private fun canContinue(): Boolean {
        if (!isTrackingRequested()) {
            finishTracking(TrackingState.Stopped)
            return false
        }
        if (!trackingAccess().allowsStart(fromBackground = false)) {
            fail("location access lost")
            return false
        }
        return true
    }

    override fun onStartCommand(
        intent: Intent?,
        flags: Int,
        startId: Int,
    ): Int {
        latestStartId = startId
        if (intent?.action == ACTION_STOP) {
            clearOptIn(this)
            finishTracking(TrackingState.Stopped)
            return START_NOT_STICKY
        }
        if (intent != null) clearPendingLaunch()
        if (callback != null) return if (canContinue()) START_STICKY else START_NOT_STICKY
        val requested = isTrackingRequested()
        val background = intent?.getBooleanExtra(EXTRA_BACKGROUND, false) ?: true // Sticky restart.
        val eligible = requested && trackingAccess().allowsStart(background)
        try {
            // A dispatched startForegroundService must be acknowledged promptly, even if a
            // rapid toggle already turned it off. Never open/migrate SQLite before promotion.
            if (intent != null || eligible) promote()
            if (eligible) {
                subscribe()
                return START_STICKY
            }
            finishTracking(if (requested) TrackingState.Unavailable else TrackingState.Stopped)
        } catch (e: SecurityException) {
            fail("location foreground service permission rejected", e)
        } catch (e: IllegalStateException) {
            fail("foreground start or location request rejected", e)
        }
        return START_NOT_STICKY
    }

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onDestroy() {
        releaseSubscription()
        if (active === this) {
            active = null
            mutableState.value = TrackingState.Stopped
        }
        if (databaseDelegate.isInitialized()) database.close()
        super.onDestroy()
    }

    private fun promote() {
        ensureChannel()
        val notification = buildNotification(stats = null)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            startForeground(
                NOTIFICATION_ID,
                notification,
                ServiceInfo.FOREGROUND_SERVICE_TYPE_LOCATION,
            )
        } else {
            startForeground(NOTIFICATION_ID, notification)
        }
    }

    @SuppressLint("MissingPermission") // Eligibility checked immediately before subscribing; revocation can race it.
    private fun subscribe() {
        active = this
        notificationDay = null
        monitor = TrackingFixMonitor(SystemClock.elapsedRealtime())
        mutableState.value = TrackingState.Starting
        val listener = createCallback()
        callback = listener
        val request =
            LocationRequest
                .Builder(Priority.PRIORITY_HIGH_ACCURACY, INTERVAL_MS)
                .setMinUpdateIntervalMillis(MIN_INTERVAL_MS)
                // Below ingest MinMoveMeters so walking steps still arrive; standing GPS often stays under this.
                .setMinUpdateDistanceMeters(MIN_DELIVERY_DISTANCE_METERS)
                .setWaitForAccurateLocation(false)
                .build()
        fused.requestLocationUpdates(request, listener, Looper.getMainLooper()).addOnCompleteListener { task ->
            if (callback !== listener) {
                // A pending registration can finish after a stop/restart. Remove only its listener.
                if (task.isSuccessful) removeListener(listener)
            } else if (task.isSuccessful) {
                monitor.registered = true
                mutableState.value = monitor.state(SystemClock.elapsedRealtime())
            } else {
                fail("location registration failed or was cancelled", task.exception)
            }
        }
        handler.post(heartbeat)
    }

    private fun publishRawFix(
        location: Location,
        accuracy: Float?,
        timeMs: Long,
    ) {
        val heading =
            LiveHeading.fromLocation(location)
                ?: previousRawFix?.let { previous ->
                    LiveHeading.fromMovement(
                        previous.latitude,
                        previous.longitude,
                        location.latitude,
                        location.longitude,
                    )
                }
        val fix =
            RawLiveFix(
                latitude = location.latitude,
                longitude = location.longitude,
                accuracyMeters = accuracy,
                bearingDegrees = heading,
                timeMs = timeMs,
            )
        previousRawFix = fix
        preferences.saveLastRawFix(fix)
        VisitedPlacesLiveFixBus.publish(fix)
    }

    private fun removeListener(listener: LocationCallback) {
        runCatching {
            fused.removeLocationUpdates(listener).addOnFailureListener {
                Log.w(TAG, "location callback removal failed", it)
            }
        }
            .onFailure { Log.w(TAG, "could not unregister location callback", it) }
    }

    private fun releaseSubscription() {
        handler.removeCallbacks(heartbeat)
        val listener = callback
        callback = null
        if (listener != null) removeListener(listener)
    }

    private fun fail(message: String, cause: Throwable? = null) {
        Log.w(TAG, message, cause)
        finishTracking(if (isTrackingRequested()) TrackingState.Unavailable else TrackingState.Stopped)
    }

    private fun finishTracking(result: TrackingState) {
        releaseSubscription()
        if (active === this) active = null
        mutableState.value = result
        stopForeground(STOP_FOREGROUND_REMOVE)
        // A newer start may already be queued in Android but not delivered to this process yet.
        stopSelfResult(latestStartId)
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

    private fun refreshNotification(force: Boolean = false) {
        val day = VisitDay.startOfDay(System.currentTimeMillis())
        if (!force && day == notificationDay) return
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU &&
            ContextCompat.checkSelfPermission(this, Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED
        ) {
            notificationDay = null
            return // Not a location/FGS prerequisite.
        }
        val manager = getSystemService(NotificationManager::class.java) ?: return
        try {
            val stats = database.liveSampleStats(day, VisitDay.endOfDay(day))
            manager.notify(NOTIFICATION_ID, buildNotification(stats))
            notificationDay = day
        } catch (e: SQLiteException) {
            Log.w(TAG, "could not query daily live stats", e)
        } catch (e: SecurityException) {
            Log.w(TAG, "notification permission changed", e)
        }
    }

    private fun buildNotification(stats: LiveSampleStats?): Notification {
        val openIntent =
            PendingIntent.getActivity(
                this,
                0,
                Intent(this, MainActivity::class.java),
                PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
            )
        val stopIntent =
            PendingIntent.getBroadcast(
                this,
                1,
                Intent(this, VisitedPlacesStopReceiver::class.java).setAction(ACTION_STOP),
                PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
            )
        return NotificationCompat
            .Builder(this, CHANNEL_ID)
            .setSmallIcon(R.mipmap.ic_launcher)
            .setContentTitle(getString(R.string.visited_places_notification_title))
            .apply {
                if (stats != null) {
                    val text =
                        getString(
                            R.string.visited_places_notification_stats,
                            stats.acceptedCount,
                            stats.repeatCount,
                            stats.rejectedCount,
                        )
                    setContentText(text)
                    setStyle(NotificationCompat.BigTextStyle().bigText(text))
                }
            }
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

    companion object {
        const val ACTION_STOP: String = "dev.harrix.hsk.visitedplaces.STOP"
        private const val TAG = "VisitedPlacesTrack"
        internal const val CHANNEL_ID = "visited_places_tracking"
        private const val NOTIFICATION_ID = 47201
        private const val EXTRA_BACKGROUND = "fromBackground"
        private const val HEALTH_INTERVAL_MS = 15_000L

        // Dense enough for a neighborhood walk trail (geohash-9 ≈ 19 m cells).
        private const val INTERVAL_MS = 5_000L
        private const val MIN_INTERVAL_MS = 2_000L
        private const val MIN_DELIVERY_DISTANCE_METERS = 10f

        private val mutableState = MutableStateFlow(TrackingState.Stopped)
        val state: StateFlow<TrackingState> = mutableState.asStateFlow()
        private val handler by lazy { Handler(Looper.getMainLooper()) }
        private var activeReference = WeakReference<VisitedPlacesLocationService>(null)
        private var active: VisitedPlacesLocationService?
            get() = activeReference.get()
            set(value) {
                activeReference = WeakReference(value)
            }
        private var launchPending = false
        private val launchTimeout = Runnable {
            launchPending = false
            if (active == null && mutableState.value == TrackingState.Starting) mutableState.value = TrackingState.Unavailable
        }

        private fun clearPendingLaunch() {
            launchPending = false
            handler.removeCallbacks(launchTimeout)
        }

        /** Called by visible UI after saving an explicit opt-in, or to resume an existing opt-in. */
        @MainThread
        fun start(context: Context) = requestStart(context, fromBackground = false)

        @MainThread
        internal fun requestStart(context: Context, fromBackground: Boolean) {
            val app = context.applicationContext
            if (!app.isTrackingRequested()) {
                active?.finishTracking(TrackingState.Stopped)
                mutableState.value = TrackingState.Stopped
                return
            }
            val access = app.trackingAccess()
            if (!access.allowsStart(fromBackground = false)) {
                active?.finishTracking(TrackingState.Unavailable)
                mutableState.value = TrackingState.Unavailable
                return
            }
            if (active != null) return
            if (launchPending) {
                mutableState.value = TrackingState.Starting
                return
            }
            if (!access.allowsStart(fromBackground)) {
                mutableState.value = TrackingState.Unavailable
                return
            }
            val intent = Intent(app, VisitedPlacesLocationService::class.java).putExtra(EXTRA_BACKGROUND, fromBackground)
            mutableState.value = TrackingState.Starting
            launchPending = true
            try {
                checkNotNull(app.startForegroundService(intent)) { "service not found" }
                handler.postDelayed(launchTimeout, TrackingFixMonitor.START_TIMEOUT_MS)
            } catch (e: SecurityException) {
                dispatchFailed(e)
            } catch (e: IllegalStateException) {
                // Includes ForegroundServiceStartNotAllowedException on Android 12+.
                dispatchFailed(e)
            }
        }

        private fun dispatchFailed(error: Exception) {
            clearPendingLaunch()
            mutableState.value = TrackingState.Unavailable
            Log.w(TAG, "location foreground service launch rejected", error)
        }

        private fun clearOptIn(context: Context) {
            if (context.isTrackerUserUnlocked()) VisitedPlacesPreferences(context).trackingEnabled = false
        }

        /** Explicit opt-out. Never start a background service just to stop it. */
        @MainThread
        fun stop(context: Context) {
            clearOptIn(context)
            active?.finishTracking(TrackingState.Stopped)
            // A not-yet-delivered FGS start will promote then immediately honor the cleared opt-in.
            mutableState.value = TrackingState.Stopped
        }
    }
}
