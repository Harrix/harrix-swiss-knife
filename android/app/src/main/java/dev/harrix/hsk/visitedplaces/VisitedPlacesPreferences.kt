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

    var layerToday: Boolean
        get() = prefs.getBoolean(KEY_LAYER_TODAY, true)
        set(value) {
            prefs.edit().putBoolean(KEY_LAYER_TODAY, value).apply()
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

    fun lastRawFix(): RawLiveFix? {
        val lat = getDouble(KEY_RAW_LAT) ?: return null
        val lng = getDouble(KEY_RAW_LNG) ?: return null
        val bearing =
            if (prefs.contains(KEY_RAW_BEARING)) {
                prefs.getFloat(KEY_RAW_BEARING, 0f)
            } else {
                null
            }
        val accuracy =
            if (prefs.contains(KEY_RAW_ACCURACY)) {
                prefs.getFloat(KEY_RAW_ACCURACY, 0f)
            } else {
                null
            }
        return RawLiveFix(
            latitude = lat,
            longitude = lng,
            accuracyMeters = accuracy,
            bearingDegrees = bearing,
            timeMs = prefs.getLong(KEY_RAW_TIME, 0L),
        )
    }

    fun saveLastRawFix(fix: RawLiveFix) {
        val editor = prefs.edit()
        putDouble(editor, KEY_RAW_LAT, fix.latitude)
        putDouble(editor, KEY_RAW_LNG, fix.longitude)
        editor.putLong(KEY_RAW_TIME, fix.timeMs)
        if (fix.accuracyMeters == null) {
            editor.remove(KEY_RAW_ACCURACY)
        } else {
            editor.putFloat(KEY_RAW_ACCURACY, fix.accuracyMeters)
        }
        if (fix.bearingDegrees == null) {
            editor.remove(KEY_RAW_BEARING)
        } else {
            editor.putFloat(KEY_RAW_BEARING, fix.bearingDegrees)
        }
        editor.apply()
        completePendingCorrection(fix.latitude, fix.longitude)
    }

    val gpsCorrectionActive: Boolean
        get() = prefs.contains(KEY_CORR_TRUE_LAT) && prefs.contains(KEY_CORR_TRUE_LNG)

    fun gpsCorrection(): GpsCorrection.Anchor? {
        if (!gpsCorrectionActive) {
            return null
        }
        val gpsLat = getDouble(KEY_CORR_GPS_LAT) ?: return null
        val gpsLng = getDouble(KEY_CORR_GPS_LNG) ?: return null
        val trueLat = getDouble(KEY_CORR_TRUE_LAT) ?: return null
        val trueLng = getDouble(KEY_CORR_TRUE_LNG) ?: return null
        return GpsCorrection.Anchor(
            gpsLatitude = gpsLat,
            gpsLongitude = gpsLng,
            trueLatitude = trueLat,
            trueLongitude = trueLng,
        )
    }

    fun startGpsCorrection(
        trueLatitude: Double,
        trueLongitude: Double,
        gpsLatitude: Double?,
        gpsLongitude: Double?,
    ) {
        val editor = prefs.edit()
        putDouble(editor, KEY_CORR_TRUE_LAT, trueLatitude)
        putDouble(editor, KEY_CORR_TRUE_LNG, trueLongitude)
        if (gpsLatitude != null && gpsLongitude != null) {
            putDouble(editor, KEY_CORR_GPS_LAT, gpsLatitude)
            putDouble(editor, KEY_CORR_GPS_LNG, gpsLongitude)
        } else {
            editor.remove(KEY_CORR_GPS_LAT)
            editor.remove(KEY_CORR_GPS_LNG)
        }
        editor.apply()
    }

    fun clearGpsCorrection() {
        prefs
            .edit()
            .remove(KEY_CORR_TRUE_LAT)
            .remove(KEY_CORR_TRUE_LNG)
            .remove(KEY_CORR_GPS_LAT)
            .remove(KEY_CORR_GPS_LNG)
            .apply()
    }

    fun pendingCorrectionTarget(): Pair<Double, Double>? {
        if (!gpsCorrectionActive || gpsCorrection() != null) {
            return null
        }
        val trueLat = getDouble(KEY_CORR_TRUE_LAT) ?: return null
        val trueLng = getDouble(KEY_CORR_TRUE_LNG) ?: return null
        return trueLat to trueLng
    }

    fun corrected(
        latitude: Double,
        longitude: Double,
    ): Pair<Double, Double> = GpsCorrection.apply(gpsCorrection(), latitude, longitude)

    fun displayedLocation(
        latitude: Double,
        longitude: Double,
    ): Pair<Double, Double> {
        pendingCorrectionTarget()?.let { return it }
        return corrected(latitude, longitude)
    }

    private fun completePendingCorrection(
        gpsLatitude: Double,
        gpsLongitude: Double,
    ) {
        if (!gpsCorrectionActive || gpsCorrection() != null) {
            return
        }
        val editor = prefs.edit()
        putDouble(editor, KEY_CORR_GPS_LAT, gpsLatitude)
        putDouble(editor, KEY_CORR_GPS_LNG, gpsLongitude)
        editor.apply()
    }

    private fun getDouble(key: String): Double? = if (prefs.contains(key)) {
        Double.fromBits(prefs.getLong(key, 0L))
    } else {
        null
    }

    private fun putDouble(
        editor: android.content.SharedPreferences.Editor,
        key: String,
        value: Double,
    ) {
        editor.putLong(key, value.toBits())
    }

    companion object {
        private const val PREFS_NAME = "visited_places"
        private const val KEY_TRACKING_ENABLED = "tracking_enabled"
        private const val KEY_LAYER_LIVE = "layer_live"
        private const val KEY_LAYER_PHOTOS = "layer_photos"
        private const val KEY_LAYER_GOOGLE = "layer_google"
        private const val KEY_LAYER_TODAY = "layer_today"
        private const val KEY_LAST_LAT = "last_lat"
        private const val KEY_LAST_LNG = "last_lng"
        private const val KEY_LAST_TIME = "last_time"
        private const val KEY_LAST_CELL = "last_cell"
        private const val KEY_LAST_PHOTO_SCAN = "last_photo_scan"
        private const val KEY_LAST_REJECT_REASON = "last_reject_reason"
        private const val KEY_LAST_REJECT_TIME = "last_reject_time"
        private const val KEY_RAW_LAT = "raw_lat"
        private const val KEY_RAW_LNG = "raw_lng"
        private const val KEY_RAW_TIME = "raw_time"
        private const val KEY_RAW_ACCURACY = "raw_accuracy"
        private const val KEY_RAW_BEARING = "raw_bearing"
        private const val KEY_CORR_GPS_LAT = "corr_gps_lat"
        private const val KEY_CORR_GPS_LNG = "corr_gps_lng"
        private const val KEY_CORR_TRUE_LAT = "corr_true_lat"
        private const val KEY_CORR_TRUE_LNG = "corr_true_lng"
    }
}
