package dev.harrix.hsk.visitedplaces

import android.content.Context

/** SharedPreferences for tracking toggle, layer visibility, and last live fix. */
class VisitedPlacesPreferences(
    context: Context,
) {
    private val prefs =
        context.applicationContext.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)

    var trackingEnabled: Boolean
        get() = prefs.getBoolean(KEY_TRACKING_ENABLED, false)
        set(value) {
            prefs.edit().putBoolean(KEY_TRACKING_ENABLED, value).apply()
        }

    var trackingNotificationsRequested: Boolean
        get() = prefs.getBoolean("tracking_notifications_requested", false)
        set(value) {
            prefs.edit().putBoolean("tracking_notifications_requested", value).apply()
        }

    var layerLive: Boolean
        get() = prefs.getBoolean(KEY_LAYER_LIVE, true)
        set(value) {
            prefs.edit().putBoolean(KEY_LAYER_LIVE, value).apply()
        }

    var layerPhotos: Boolean
        get() = prefs.getBoolean(KEY_LAYER_PHOTOS, true)
        set(value) {
            prefs.edit().putBoolean(KEY_LAYER_PHOTOS, value).apply()
        }

    var layerGoogle: Boolean
        get() = prefs.getBoolean(KEY_LAYER_GOOGLE, true)
        set(value) {
            prefs.edit().putBoolean(KEY_LAYER_GOOGLE, value).apply()
        }

    fun isLayerEnabled(source: VisitSource): Boolean = when (source) {
        VisitSource.Live -> layerLive
        VisitSource.Photos -> layerPhotos
        VisitSource.Google -> layerGoogle
    }

    fun setLayerEnabled(
        source: VisitSource,
        enabled: Boolean,
    ) {
        when (source) {
            VisitSource.Live -> layerLive = enabled
            VisitSource.Photos -> layerPhotos = enabled
            VisitSource.Google -> layerGoogle = enabled
        }
    }

    var lastAcceptedLatitude: Double?
        get() =
            if (prefs.contains(KEY_LAST_LAT)) {
                prefs.getFloat(KEY_LAST_LAT, 0f).toDouble()
            } else {
                null
            }
        set(value) {
            val editor = prefs.edit()
            if (value == null) {
                editor.remove(KEY_LAST_LAT)
            } else {
                editor.putFloat(KEY_LAST_LAT, value.toFloat())
            }
            editor.apply()
        }

    var lastAcceptedLongitude: Double?
        get() =
            if (prefs.contains(KEY_LAST_LNG)) {
                prefs.getFloat(KEY_LAST_LNG, 0f).toDouble()
            } else {
                null
            }
        set(value) {
            val editor = prefs.edit()
            if (value == null) {
                editor.remove(KEY_LAST_LNG)
            } else {
                editor.putFloat(KEY_LAST_LNG, value.toFloat())
            }
            editor.apply()
        }

    var lastAcceptedTimeMs: Long
        get() = prefs.getLong(KEY_LAST_TIME, 0L)
        set(value) {
            prefs.edit().putLong(KEY_LAST_TIME, value).apply()
        }

    var lastAcceptedCellId: String
        get() = prefs.getString(KEY_LAST_CELL, "").orEmpty()
        set(value) {
            prefs.edit().putString(KEY_LAST_CELL, value).apply()
        }

    var lastPhotoScanMs: Long
        get() = prefs.getLong(KEY_LAST_PHOTO_SCAN, 0L)
        set(value) {
            prefs.edit().putLong(KEY_LAST_PHOTO_SCAN, value).apply()
        }

    var lastRejectReason: String
        get() = prefs.getString(KEY_LAST_REJECT_REASON, "").orEmpty()
        set(value) {
            prefs.edit().putString(KEY_LAST_REJECT_REASON, value).apply()
        }

    var lastRejectTimeMs: Long
        get() = prefs.getLong(KEY_LAST_REJECT_TIME, 0L)
        set(value) {
            prefs.edit().putLong(KEY_LAST_REJECT_TIME, value).apply()
        }

    fun saveLastReject(
        reason: String,
        timeMs: Long,
    ) {
        prefs
            .edit()
            .putString(KEY_LAST_REJECT_REASON, reason)
            .putLong(KEY_LAST_REJECT_TIME, timeMs)
            .apply()
    }

    fun clearLastReject() {
        prefs
            .edit()
            .remove(KEY_LAST_REJECT_REASON)
            .remove(KEY_LAST_REJECT_TIME)
            .apply()
    }

    fun lastAcceptedFix(): LocationSampleFilter.AcceptedFix? {
        val lat = lastAcceptedLatitude ?: return null
        val lng = lastAcceptedLongitude ?: return null
        val cell = lastAcceptedCellId
        if (cell.isBlank()) {
            return null
        }
        return LocationSampleFilter.AcceptedFix(
            latitude = lat,
            longitude = lng,
            timeMs = lastAcceptedTimeMs,
            cellId = cell,
        )
    }

    fun saveAcceptedFix(fix: LocationSampleFilter.AcceptedFix) {
        prefs
            .edit()
            .putFloat(KEY_LAST_LAT, fix.latitude.toFloat())
            .putFloat(KEY_LAST_LNG, fix.longitude.toFloat())
            .putLong(KEY_LAST_TIME, fix.timeMs)
            .putString(KEY_LAST_CELL, fix.cellId)
            .apply()
    }

    companion object {
        private const val PREFS_NAME = "visited_places"
        private const val KEY_TRACKING_ENABLED = "tracking_enabled"
        private const val KEY_LAYER_LIVE = "layer_live"
        private const val KEY_LAYER_PHOTOS = "layer_photos"
        private const val KEY_LAYER_GOOGLE = "layer_google"
        private const val KEY_LAST_LAT = "last_lat"
        private const val KEY_LAST_LNG = "last_lng"
        private const val KEY_LAST_TIME = "last_time"
        private const val KEY_LAST_CELL = "last_cell"
        private const val KEY_LAST_PHOTO_SCAN = "last_photo_scan"
        private const val KEY_LAST_REJECT_REASON = "last_reject_reason"
        private const val KEY_LAST_REJECT_TIME = "last_reject_time"
    }
}
