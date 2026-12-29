package dev.harrix.hsk.ui.visitedplaces

import android.app.Application
import android.content.ContentUris
import android.content.Intent
import android.database.sqlite.SQLiteException
import android.location.Location
import android.net.Uri
import android.os.Handler
import android.os.Looper
import android.provider.MediaStore
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import com.google.android.gms.location.LocationServices
import com.google.android.gms.location.Priority
import com.google.android.gms.tasks.CancellationTokenSource
import dev.harrix.hsk.visitedplaces.AddressGeocoder
import dev.harrix.hsk.visitedplaces.AddressSearchResult
import dev.harrix.hsk.visitedplaces.GoogleTimelineImporter
import dev.harrix.hsk.visitedplaces.ImportRun
import dev.harrix.hsk.visitedplaces.LiveDaySummary
import dev.harrix.hsk.visitedplaces.LiveHeading
import dev.harrix.hsk.visitedplaces.LiveHit
import dev.harrix.hsk.visitedplaces.LiveSampleStats
import dev.harrix.hsk.visitedplaces.LiveVisitIngest
import dev.harrix.hsk.visitedplaces.LocationSampleFilter
import dev.harrix.hsk.visitedplaces.PhotoDaySummary
import dev.harrix.hsk.visitedplaces.PhotoHit
import dev.harrix.hsk.visitedplaces.PhotoVisitImporter
import dev.harrix.hsk.visitedplaces.PhotosPeriodMode
import dev.harrix.hsk.visitedplaces.RawLiveFix
import dev.harrix.hsk.visitedplaces.VisitDay
import dev.harrix.hsk.visitedplaces.VisitPeriod
import dev.harrix.hsk.visitedplaces.VisitSource
import dev.harrix.hsk.visitedplaces.VisitedCell
import dev.harrix.hsk.visitedplaces.VisitedPlacesDatabase
import dev.harrix.hsk.visitedplaces.VisitedPlacesLiveFixBus
import dev.harrix.hsk.visitedplaces.VisitedPlacesLiveRejects
import dev.harrix.hsk.visitedplaces.VisitedPlacesLocationService
import dev.harrix.hsk.visitedplaces.VisitedPlacesLocationWatch
import dev.harrix.hsk.visitedplaces.VisitedPlacesMapQuery
import dev.harrix.hsk.visitedplaces.VisitedPlacesPreferences
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.collect
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import kotlinx.coroutines.suspendCancellableCoroutine
import kotlinx.coroutines.withContext
import java.util.concurrent.atomic.AtomicBoolean
import kotlin.coroutines.resume
import kotlin.math.abs

@Suppress("LargeClass")
class VisitedPlacesViewModel(
    application: Application,
) : AndroidViewModel(application) {
    private val preferences = VisitedPlacesPreferences(application)
    private val database = VisitedPlacesDatabase(application)
    private val mapQuery = VisitedPlacesMapQuery(database)
    private val ingest = LiveVisitIngest(database, preferences)
    private val photoImporter = PhotoVisitImporter(application, database, preferences)
    private val googleImporter = GoogleTimelineImporter(database)
    private val fused = LocationServices.getFusedLocationProviderClient(application)
    private val locationWatch = VisitedPlacesLocationWatch(application)

    var trackingEnabled by mutableStateOf(preferences.trackingEnabled)
        private set
    val trackingState = VisitedPlacesLocationService.state
    var layerLive by mutableStateOf(preferences.layerLive)
        private set
    var layerPhotos by mutableStateOf(preferences.layerPhotos)
        private set
    var layerGoogle by mutableStateOf(preferences.layerGoogle)
        private set
    var layerToday by mutableStateOf(preferences.layerToday)
        private set
    var cells by mutableStateOf<List<VisitedCell>>(emptyList())
        private set
    var todayCells by mutableStateOf<List<VisitedCell>>(emptyList())
        private set
    var cameraLat by mutableStateOf<Double?>(preferences.lastAcceptedLatitude)
        private set
    var cameraLng by mutableStateOf<Double?>(preferences.lastAcceptedLongitude)
        private set

    /** Bumped whenever the map should recenter (I'm here / pick / first fix). */
    var cameraMoveToken by mutableIntStateOf(0)
        private set

    /** Bumped when the user asks to fit today's Live trail; never from background refresh. */
    var fitBoundsToken by mutableIntStateOf(0)
        private set
    var currentLat by mutableStateOf<Double?>(null)
        private set
    var currentLng by mutableStateOf<Double?>(null)
        private set
    var currentAccuracy by mutableStateOf<Float?>(null)
        private set
    var currentHeading by mutableStateOf<Float?>(null)
        private set
    var correctionActive by mutableStateOf(preferences.gpsCorrectionActive)
        private set
    var showConfirmSheet by mutableStateOf(false)
        private set
    var pickMode by mutableStateOf(false)
        private set
    var statusMessage by mutableStateOf<String?>(null)
        private set
    var statusMessageKey by mutableStateOf<StatusMessage?>(null)
        private set
    var busy by mutableStateOf(false)
        private set
    var photoScanProgress by mutableStateOf<PhotoVisitImporter.Progress?>(null)
        private set
    var photoScanStartedAtMs by mutableLongStateOf(0L)
        private set
    private var photoScanJob: Job? = null
    private var liveRefreshJob: Job? = null
    private val photoScanCancel = AtomicBoolean(false)
    private val mainHandler = Handler(Looper.getMainLooper())
    var photoCount by mutableIntStateOf(0)
        private set
    var googleCount by mutableIntStateOf(0)
        private set
    var todayCount by mutableIntStateOf(0)
        private set
    var liveCount by mutableIntStateOf(0)
        private set
    var lastPhotoImport by mutableStateOf<ImportRun?>(null)
        private set
    var lastGoogleImport by mutableStateOf<ImportRun?>(null)
        private set
    var photoHitsForCell by mutableStateOf<List<PhotoHit>?>(null)
        private set
    var photoHitsCellId by mutableStateOf<String?>(null)
        private set
    var photoOpenError by mutableStateOf<String?>(null)
        private set
    var cellPendingDelete by mutableStateOf<VisitedCell?>(null)
        private set
    var liveHitsForCell by mutableStateOf<List<LiveHit>?>(null)
        private set
    var liveHitsCellId by mutableStateOf<String?>(null)
        private set

    /** Shared date filter for Live and Photos layers. */
    var visitPeriod by mutableStateOf<VisitPeriod>(VisitPeriod.All)
        private set

    /**
     * When [PhotosPeriodMode.FilteredByPeriod] and [visitPeriod] is not [VisitPeriod.All],
     * Photos show only cells with hits in that period.
     */
    var photosPeriodMode by mutableStateOf(PhotosPeriodMode.AllGrouped)
        private set
    var liveDaySummaries by mutableStateOf<List<LiveDaySummary>>(emptyList())
        private set
    var photoDaySummaries by mutableStateOf<List<PhotoDaySummary>>(emptyList())
        private set
    var showPeriodPicker by mutableStateOf(false)
        private set
    var liveSampleStats by mutableStateOf(LiveSampleStats(0, 0, emptyMap()))
        private set
    var restorableRejectCount by mutableIntStateOf(0)
        private set
    var addressQuery by mutableStateOf("")
        private set
    var addressSearching by mutableStateOf(false)
        private set
    var addressSuggestions by mutableStateOf<List<AddressSearchResult>>(emptyList())
        private set
    private var addressSearchJob: Job? = null

    /** Live path line is drawn only for a single selected day. */
    val showLiveTrail: Boolean
        get() = layerLive && visitPeriod.showsLiveTrail

    init {
        requestCurrentLocation(promptIfMismatch = true)
        viewModelScope.launch {
            VisitedPlacesLiveFixBus.latest.collect { fix ->
                if (fix != null) {
                    showRawFix(fix)
                }
            }
        }
    }

    fun onScreenResumed() {
        refreshFromUi()
        locationWatch.start()
        correctionActive = preferences.gpsCorrectionActive
        if (trackingEnabled) startLiveRefreshLoop()
    }

    fun onScreenPaused() {
        locationWatch.stop()
        stopLiveRefreshLoop()
    }

    fun takeNotificationPrompt(): Boolean {
        if (preferences.trackingNotificationsRequested) return false
        preferences.trackingNotificationsRequested = true
        return true
    }

    /** Reload map cells and layer counts (also used on resume / while tracking). */
    fun refreshFromUi() {
        // The user can also stop recording directly from the notification.
        trackingEnabled = preferences.trackingEnabled
        refreshCells()
        refreshStats()
    }

    fun refreshCells() {
        cells =
            mapQuery.cells(
                layerLive = layerLive,
                layerPhotos = layerPhotos,
                layerGoogle = layerGoogle,
                period = visitPeriod,
                photosMode = photosPeriodMode,
            )
        todayCells = if (layerToday) mapQuery.todayLiveCells() else emptyList()
    }

    private fun refreshStats() {
        liveCount = database.countBySource(VisitSource.Live)
        photoCount = database.countBySource(VisitSource.Photos)
        googleCount = database.countBySource(VisitSource.Google)
        val todayStart = VisitDay.startOfDay(System.currentTimeMillis())
        todayCount =
            database.liveSampleStats(
                startMs = todayStart,
                endExclusiveMs = VisitDay.endOfDay(todayStart),
            ).acceptedCount
        lastPhotoImport = database.lastImportRun(VisitSource.Photos)
        lastGoogleImport = database.lastImportRun(VisitSource.Google)
        liveDaySummaries = database.listLiveDaySummaries()
        photoDaySummaries = database.listPhotoDaySummaries()
        val bounds = statsBounds()
        liveSampleStats =
            database.liveSampleStats(
                startMs = bounds?.first,
                endExclusiveMs = bounds?.second,
            )
        restorableRejectCount =
            if (bounds == null) {
                0
            } else {
                database.listRestorableLiveRejects(bounds.first, bounds.second).size
            }
    }

    /** Period for reject stats: active date filter, or today when showing all dates. */
    private fun statsBounds(): Pair<Long, Long>? {
        visitPeriod.bounds()?.let { return it }
        val start = VisitDay.startOfDay(System.currentTimeMillis())
        return start to VisitDay.endOfDay(start)
    }

    /**
     * Promotes filter rejects that may have been false positives
     * (`accuracy` / `jump` / `speed` / `too_close`) for the active stats period onto the Live trail.
     */
    fun restoreRejectedLiveSamples() {
        if (busy) {
            return
        }
        val bounds = statsBounds() ?: return
        busy = true
        statusMessage = null
        statusMessageKey = null
        viewModelScope.launch {
            try {
                val restored = withContext(Dispatchers.IO) {
                    ingest.restoreRejectsInPeriod(bounds.first, bounds.second)
                }
                statusMessage = if (restored == 0) {
                    "No restorable Live rejects in this period"
                } else {
                    "Restored $restored Live reject(s): ${VisitedPlacesLiveRejects.RestorableReasons.joinToString()}"
                }
                refreshCells()
                refreshStats()
            } catch (e: SQLiteException) {
                statusMessage = e.localizedMessage
            } finally {
                busy = false
            }
        }
    }

    fun updateTrackingEnabled(enabled: Boolean) {
        trackingEnabled = enabled
        preferences.trackingEnabled = enabled
        val app = getApplication<Application>()
        if (enabled) {
            VisitedPlacesLocationService.start(app)
            startLiveRefreshLoop()
            refreshFromUi()
        } else {
            stopLiveRefreshLoop()
            VisitedPlacesLocationService.stop(app)
            refreshFromUi()
        }
    }

    private fun startLiveRefreshLoop() {
        if (liveRefreshJob?.isActive == true) {
            return
        }
        liveRefreshJob =
            viewModelScope.launch {
                while (isActive) {
                    delay(LIVE_REFRESH_MS)
                    refreshFromUi()
                    if (!trackingEnabled) break
                }
            }
    }

    private fun stopLiveRefreshLoop() {
        liveRefreshJob?.cancel()
        liveRefreshJob = null
    }

    override fun onCleared() {
        locationWatch.stop()
        stopLiveRefreshLoop()
        super.onCleared()
    }

    fun setLayer(
        source: VisitSource,
        enabled: Boolean,
    ) {
        preferences.setLayerEnabled(source, enabled)
        when (source) {
            VisitSource.Live -> layerLive = enabled
            VisitSource.Photos -> layerPhotos = enabled
            VisitSource.Google -> layerGoogle = enabled
        }
        refreshCells()
    }

    fun setTodayLayer(enabled: Boolean) {
        preferences.layerToday = enabled
        layerToday = enabled
        refreshCells()
    }

    fun requestCurrentLocation(promptIfMismatch: Boolean) {
        viewModelScope.launch {
            val location = fetchCurrentLocation() ?: return@launch
            val raw = rawFixFrom(location)
            preferences.saveLastRawFix(raw)
            VisitedPlacesLiveFixBus.publish(raw)
            showRawFix(raw)
            if (cameraLat == null || cameraLng == null) {
                recenterCamera(currentLat ?: raw.latitude, currentLng ?: raw.longitude)
            }
            if (promptIfMismatch) {
                maybeShowConfirm(location)
            }
        }
    }

    private suspend fun fetchCurrentLocation(): Location? = withContext(Dispatchers.IO) {
        try {
            val token = CancellationTokenSource()
            suspendCancellableCoroutine { cont ->
                fused
                    .getCurrentLocation(
                        Priority.PRIORITY_BALANCED_POWER_ACCURACY,
                        token.token,
                    ).addOnSuccessListener { location ->
                        if (cont.isActive) {
                            cont.resume(location)
                        }
                    }.addOnFailureListener {
                        if (cont.isActive) {
                            cont.resume(null)
                        }
                    }
                cont.invokeOnCancellation { token.cancel() }
            }
        } catch (_: SecurityException) {
            null
        } catch (_: Exception) {
            null
        }
    }

    private fun maybeShowConfirm(location: Location) {
        val last = preferences.lastAcceptedFix()
        val accuracyBad =
            location.hasAccuracy() &&
                location.accuracy > LocationSampleFilter.MaxAccuracyMeters
        val displayed = preferences.displayedLocation(location.latitude, location.longitude)
        val mismatch =
            if (last == null) {
                false
            } else {
                val distance =
                    FloatArray(1)
                Location.distanceBetween(
                    last.latitude,
                    last.longitude,
                    displayed.first,
                    displayed.second,
                    distance,
                )
                distance[0] > 400f
            }
        showConfirmSheet = accuracyBad || mismatch || last == null
    }

    fun dismissConfirmSheet() {
        showConfirmSheet = false
    }

    fun confirmCurrentLocation() {
        val lat = currentLat ?: return
        val lng = currentLng ?: return
        recenterCamera(lat, lng)
        showConfirmSheet = false
        pickMode = false
    }

    fun enablePickMode() {
        pickMode = true
        showConfirmSheet = false
        statusMessageKey = StatusMessage.PickModeOn
    }

    fun cancelPickMode() {
        pickMode = false
        if (statusMessageKey == StatusMessage.PickModeOn) {
            statusMessageKey = null
        }
    }

    /** Fit the selected day's Live points; no-op when the trail layer is off or empty. */
    fun fitVisibleRoute() {
        if (!showLiveTrail) {
            return
        }
        if (cells.none { it.source == VisitSource.Live }) {
            return
        }
        fitBoundsToken += 1
    }

    fun onMapClick(
        lat: Double,
        lng: Double,
    ) {
        if (!pickMode) {
            return
        }
        pickMode = false
        viewModelScope.launch {
            markHereAt(lat, lng)
        }
    }

    fun onCellClick(
        cellId: String,
        source: VisitSource,
        todayOverlay: Boolean = false,
    ) {
        if (pickMode) {
            return
        }
        if (todayOverlay) {
            openTodayLiveHits(cellId)
            return
        }
        when (source) {
            VisitSource.Photos -> {
                if (!layerPhotos) {
                    return
                }
                viewModelScope.launch {
                    val hits =
                        withContext(Dispatchers.IO) {
                            mapQuery.photoHits(cellId, visitPeriod, photosPeriodMode)
                        }
                    photoOpenError = null
                    if (hits.isNotEmpty()) {
                        photoHitsCellId = cellId
                        photoHitsForCell = hits
                    } else {
                        // Orphan photos cell with no retained hits — offer delete directly.
                        cellPendingDelete =
                            cells.firstOrNull {
                                it.cellId == cellId && it.source == VisitSource.Photos
                            }
                    }
                }
            }

            VisitSource.Live -> {
                if (!layerLive) {
                    return
                }
                viewModelScope.launch {
                    val hits =
                        withContext(Dispatchers.IO) {
                            mapQuery.liveHits(cellId, visitPeriod)
                        }
                    if (hits.isNotEmpty()) {
                        liveHitsCellId = cellId
                        liveHitsForCell = hits
                    } else {
                        cellPendingDelete =
                            cells.firstOrNull {
                                it.cellId == cellId && it.source == VisitSource.Live
                            }
                    }
                }
            }

            VisitSource.Google -> {
                if (!layerGoogle) {
                    return
                }
                cellPendingDelete =
                    cells.firstOrNull { it.cellId == cellId && it.source == source }
            }
        }
    }

    private fun openTodayLiveHits(cellId: String) {
        if (!layerToday) {
            return
        }
        viewModelScope.launch {
            val hits =
                withContext(Dispatchers.IO) {
                    mapQuery.todayLiveHits(cellId)
                }
            if (hits.isNotEmpty()) {
                liveHitsCellId = cellId
                liveHitsForCell = hits
            } else {
                cellPendingDelete =
                    todayCells.firstOrNull { it.cellId == cellId }
            }
        }
    }

    fun dismissPhotoHits() {
        photoHitsForCell = null
        photoHitsCellId = null
        photoOpenError = null
    }

    fun dismissLiveHits() {
        liveHitsForCell = null
        liveHitsCellId = null
    }

    fun openPeriodPicker() {
        liveDaySummaries = database.listLiveDaySummaries()
        photoDaySummaries = database.listPhotoDaySummaries()
        showPeriodPicker = true
    }

    fun dismissPeriodPicker() {
        showPeriodPicker = false
    }

    fun selectVisitPeriod(period: VisitPeriod) {
        visitPeriod = period
        if (period is VisitPeriod.All) {
            photosPeriodMode = PhotosPeriodMode.AllGrouped
        }
        showPeriodPicker = false
        refreshCells()
    }

    fun updatePhotosPeriodMode(mode: PhotosPeriodMode) {
        photosPeriodMode = mode
        refreshCells()
    }

    fun requestDeleteLiveCell() {
        val cellId = liveHitsCellId ?: liveHitsForCell?.firstOrNull()?.cellId ?: return
        cellPendingDelete =
            cells.firstOrNull { it.cellId == cellId && it.source == VisitSource.Live }
                ?: VisitedCell(
                    cellId = cellId,
                    source = VisitSource.Live,
                    lat = 0.0,
                    lng = 0.0,
                    visitCount = 0,
                    totalDwellMs = 0L,
                    firstSeenMs = 0L,
                    lastSeenMs = 0L,
                    manual = false,
                )
        dismissLiveHits()
    }

    fun dismissCellDelete() {
        cellPendingDelete = null
    }

    fun requestDeletePhotoCell() {
        val cellId = photoHitsCellId ?: photoHitsForCell?.firstOrNull()?.cellId ?: return
        cellPendingDelete =
            cells.firstOrNull { it.cellId == cellId && it.source == VisitSource.Photos }
                ?: VisitedCell(
                    cellId = cellId,
                    source = VisitSource.Photos,
                    lat = 0.0,
                    lng = 0.0,
                    visitCount = 0,
                    totalDwellMs = 0L,
                    firstSeenMs = 0L,
                    lastSeenMs = 0L,
                    manual = false,
                )
        // Close the dates sheet so only the delete confirmation remains.
        dismissPhotoHits()
    }

    fun confirmDeleteCell() {
        val cell = cellPendingDelete ?: return
        viewModelScope.launch {
            withContext(Dispatchers.IO) {
                database.deleteCell(cell.cellId, cell.source)
            }
            cellPendingDelete = null
            dismissPhotoHits()
            dismissLiveHits()
            statusMessageKey = StatusMessage.PointDeleted
            refreshCells()
            refreshStats()
        }
    }

    fun openPhotoHit(hit: PhotoHit): Boolean {
        val app = getApplication<Application>()
        val uri =
            ContentUris.withAppendedId(
                MediaStore.Images.Media.EXTERNAL_CONTENT_URI,
                hit.mediaId,
            )
        return try {
            app.contentResolver.openInputStream(uri)?.use { /* exists */ }
                ?: run {
                    photoOpenError = "missing"
                    return false
                }
            val intent =
                Intent(Intent.ACTION_VIEW).apply {
                    setDataAndType(uri, "image/*")
                    addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
                    addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
                }
            app.startActivity(intent)
            photoOpenError = null
            true
        } catch (_: SecurityException) {
            photoOpenError = "missing"
            false
        } catch (_: Exception) {
            photoOpenError = "missing"
            false
        }
    }

    fun markImHere() {
        pickMode = false
        statusMessage = null
        statusMessageKey = StatusMessage.GettingLocation
        viewModelScope.launch {
            val location = fetchCurrentLocation()
            if (location == null) {
                val lat = currentLat
                val lng = currentLng
                if (lat != null && lng != null) {
                    recenterCamera(lat, lng)
                    statusMessageKey = null
                    return@launch
                }
                statusMessageKey = StatusMessage.LocationFailed
                return@launch
            }
            val raw = rawFixFrom(location)
            preferences.saveLastRawFix(raw)
            VisitedPlacesLiveFixBus.publish(raw)
            showRawFix(raw)
            recenterCamera(currentLat ?: raw.latitude, currentLng ?: raw.longitude)
            statusMessageKey = null
        }
    }

    fun releaseCorrection() {
        preferences.clearGpsCorrection()
        correctionActive = false
        preferences.lastRawFix()?.let { showRawFix(it) }
    }

    private suspend fun markHereAt(
        latitude: Double,
        longitude: Double,
    ) {
        val gps =
            preferences.lastRawFix()
                ?: fetchCurrentLocation()?.let { location ->
                    rawFixFrom(location).also { raw ->
                        preferences.saveLastRawFix(raw)
                        VisitedPlacesLiveFixBus.publish(raw)
                    }
                }
        ensureLiveLayerVisible()
        ingest.onLocation(
            latitude = latitude,
            longitude = longitude,
            accuracyMeters = 5f,
            timeMs = System.currentTimeMillis(),
            manual = true,
            here = true,
        )
        preferences.startGpsCorrection(
            trueLatitude = latitude,
            trueLongitude = longitude,
            gpsLatitude = gps?.latitude,
            gpsLongitude = gps?.longitude,
        )
        correctionActive = true
        currentLat = latitude
        currentLng = longitude
        recenterCamera(latitude, longitude)
        statusMessageKey = StatusMessage.LivePointAdded
        refreshCells()
        refreshStats()
    }

    private fun showRawFix(fix: RawLiveFix) {
        val displayed = preferences.displayedLocation(fix.latitude, fix.longitude)
        currentLat = displayed.first
        currentLng = displayed.second
        currentAccuracy = fix.accuracyMeters
        currentHeading = fix.bearingDegrees
        correctionActive = preferences.gpsCorrectionActive
    }

    private fun rawFixFrom(location: Location): RawLiveFix {
        val previous = preferences.lastRawFix()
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
        return RawLiveFix(
            latitude = location.latitude,
            longitude = location.longitude,
            accuracyMeters = if (location.hasAccuracy()) location.accuracy else null,
            bearingDegrees = heading,
            timeMs = System.currentTimeMillis(),
        )
    }

    private fun ensureLiveLayerVisible() {
        if (!layerLive) {
            setLayer(VisitSource.Live, true)
        }
    }

    private fun recenterCamera(
        lat: Double,
        lng: Double,
    ) {
        cameraLat = lat
        cameraLng = lng
        cameraMoveToken += 1
    }

    fun updateAddressQuery(value: String) {
        addressQuery = value
        if (addressSuggestions.isNotEmpty()) {
            addressSuggestions = emptyList()
        }
        if (statusMessageKey == StatusMessage.AddressNotFound ||
            statusMessageKey == StatusMessage.AddressUnavailable
        ) {
            statusMessageKey = null
        }
    }

    fun searchAddress() {
        val query = addressQuery.trim()
        if (query.isEmpty() || addressSearching) {
            return
        }
        if (!android.location.Geocoder.isPresent()) {
            statusMessage = null
            statusMessageKey = StatusMessage.AddressUnavailable
            return
        }
        addressSearchJob?.cancel()
        addressSearching = true
        addressSuggestions = emptyList()
        statusMessage = null
        statusMessageKey = null
        val app = getApplication<Application>()
        addressSearchJob =
            viewModelScope.launch {
                val results =
                    withContext(Dispatchers.IO) {
                        AddressGeocoder.search(app, query)
                    }
                addressSearching = false
                when {
                    results.isEmpty() -> {
                        statusMessageKey = StatusMessage.AddressNotFound
                    }

                    results.size == 1 -> {
                        goToAddress(results.first())
                    }

                    else -> {
                        addressSuggestions = results
                    }
                }
            }
    }

    fun selectAddressSuggestion(result: AddressSearchResult) {
        goToAddress(result)
    }

    fun clearAddressSuggestions() {
        addressSuggestions = emptyList()
    }

    private fun goToAddress(result: AddressSearchResult) {
        addressQuery = result.label
        addressSuggestions = emptyList()
        statusMessageKey = null
        recenterCamera(result.latitude, result.longitude)
    }

    fun scanPhotos() {
        if (busy) {
            return
        }
        busy = true
        statusMessage = null
        statusMessageKey = null
        photoScanCancel.set(false)
        photoScanStartedAtMs = System.currentTimeMillis()
        photoScanProgress =
            PhotoVisitImporter.Progress(
                processed = 0,
                total = 0,
                accepted = 0,
                skipped = 0,
                already = 0,
                elapsedMs = 0L,
            )
        photoScanJob =
            viewModelScope.launch {
                try {
                    val result =
                        photoImporter.scanAll(
                            isCancelled = { photoScanCancel.get() },
                            onProgress = { progress ->
                                mainHandler.post { photoScanProgress = progress }
                            },
                        )
                    statusMessage =
                        if (result.cancelled) {
                            "Photos cancelled: +${result.accepted}, skipped ${result.skipped}" +
                                ", known ${result.already} (${result.processed}/${result.total})"
                        } else {
                            "Photos: +${result.accepted}, skipped ${result.skipped}" +
                                ", known ${result.already} (${result.processed}/${result.total})"
                        }
                } finally {
                    photoScanJob = null
                    photoScanProgress = null
                    busy = false
                    refreshCells()
                    refreshStats()
                }
            }
    }

    fun cancelPhotoScan() {
        // Cooperative cancel so the importer can finish the import_run row cleanly.
        photoScanCancel.set(true)
    }

    fun importGoogleUri(uri: Uri) {
        if (busy) {
            return
        }
        busy = true
        statusMessage = null
        statusMessageKey = null
        viewModelScope.launch {
            val result =
                withContext(Dispatchers.IO) {
                    getApplication<Application>().contentResolver.openInputStream(uri)?.use { stream ->
                        googleImporter.importStream(stream, uri.lastPathSegment)
                    }
                }
            statusMessage =
                if (result == null) {
                    "Could not read Google Timeline file"
                } else {
                    "Google (${result.format}): +${result.accepted}, skipped ${result.skipped}"
                }
            busy = false
            refreshCells()
            refreshStats()
        }
    }

    fun clearStatus() {
        statusMessage = null
        statusMessageKey = null
    }

    enum class StatusMessage {
        GettingLocation,
        LocationFailed,
        LivePointAdded,
        PickModeOn,
        PointDeleted,
        AddressNotFound,
        AddressUnavailable,
    }

    fun locationLooksConsistent(): Boolean {
        val last = preferences.lastAcceptedFix() ?: return false
        val lat = currentLat ?: return false
        val lng = currentLng ?: return false
        return abs(last.latitude - lat) < 0.005 && abs(last.longitude - lng) < 0.005
    }

    companion object {
        private const val LIVE_REFRESH_MS = 2_000L
    }
}
