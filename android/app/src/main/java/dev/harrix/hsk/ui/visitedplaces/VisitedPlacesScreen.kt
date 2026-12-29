package dev.harrix.hsk.ui.visitedplaces

import android.Manifest
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.provider.Settings
import androidx.activity.compose.BackHandler
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.DatePickerDialog
import androidx.compose.material3.DateRangePicker
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilterChip
import androidx.compose.material3.FloatingActionButton
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.SmallFloatingActionButton
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.rememberDateRangePickerState
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.unit.dp
import androidx.core.content.ContextCompat
import androidx.lifecycle.compose.LifecycleResumeEffect
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import dev.harrix.hsk.R
import dev.harrix.hsk.ui.HubUtilityIcons
import dev.harrix.hsk.ui.UtilityTopBarTitle
import dev.harrix.hsk.ui.icons.LucideIcons
import dev.harrix.hsk.ui.theme.HskTopAppBarHeight
import dev.harrix.hsk.ui.theme.hskScaffoldContainerColor
import dev.harrix.hsk.ui.theme.hskScaffoldContentWindowInsets
import dev.harrix.hsk.ui.theme.hskTopAppBarColors
import dev.harrix.hsk.ui.theme.hskTopAppBarWindowInsets
import dev.harrix.hsk.visitedplaces.AddressSearchResult
import dev.harrix.hsk.visitedplaces.LiveHit
import dev.harrix.hsk.visitedplaces.LiveSampleStats
import dev.harrix.hsk.visitedplaces.PhotoHit
import dev.harrix.hsk.visitedplaces.PhotoVisitImporter
import dev.harrix.hsk.visitedplaces.PhotosPeriodMode
import dev.harrix.hsk.visitedplaces.TrackingState
import dev.harrix.hsk.visitedplaces.VisitDay
import dev.harrix.hsk.visitedplaces.VisitPeriod
import dev.harrix.hsk.visitedplaces.VisitSource
import kotlinx.coroutines.delay
import java.text.DateFormat
import java.util.Calendar
import java.util.Date
import java.util.Locale

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun VisitedPlacesScreen(
    onClose: () -> Unit,
    modifier: Modifier = Modifier,
    viewModel: VisitedPlacesViewModel = viewModel(),
) {
    val context = LocalContext.current
    var showImports by remember { mutableStateOf(false) }
    var searchOpen by rememberSaveable { mutableStateOf(false) }
    var showLayers by remember { mutableStateOf(false) }
    var showAddMenu by remember { mutableStateOf(false) }
    val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
    val trackingState by viewModel.trackingState.collectAsStateWithLifecycle()
    val trackingController =
        rememberTrackingController(
            requested = viewModel.trackingEnabled,
            onTrackingChange = viewModel::updateTrackingEnabled,
            takeNotificationPrompt = viewModel::takeNotificationPrompt,
        )
    val dayFormat = remember { DateFormat.getDateInstance(DateFormat.MEDIUM) }

    LifecycleResumeEffect(viewModel) {
        viewModel.onScreenResumed()
        onPauseOrDispose { viewModel.onScreenPaused() }
    }

    fun hasFineLocation(): Boolean = ContextCompat.checkSelfPermission(
        context,
        Manifest.permission.ACCESS_FINE_LOCATION,
    ) == PackageManager.PERMISSION_GRANTED

    val googleImportLauncher =
        rememberLauncherForActivityResult(
            ActivityResultContracts.OpenDocument(),
        ) { uri: Uri? ->
            if (uri != null) {
                viewModel.importGoogleUri(uri)
            }
        }

    BackHandler(onBack = {
        when {
            viewModel.pickMode -> viewModel.cancelPickMode()
            searchOpen -> searchOpen = false
            else -> onClose()
        }
    })

    Scaffold(
        modifier = modifier.fillMaxSize(),
        containerColor = hskScaffoldContainerColor(),
        contentWindowInsets = hskScaffoldContentWindowInsets(),
        topBar = {
            TopAppBar(
                windowInsets = hskTopAppBarWindowInsets(),
                colors = hskTopAppBarColors(),
                expandedHeight = HskTopAppBarHeight,
                title = {
                    UtilityTopBarTitle(
                        icon = HubUtilityIcons.VisitedPlaces,
                        title = stringResource(R.string.visited_places_title),
                    )
                },
                navigationIcon = {
                    IconButton(onClick = onClose) {
                        Icon(
                            LucideIcons.ArrowBack,
                            contentDescription = stringResource(R.string.about_back),
                        )
                    }
                },
                actions = {
                    IconButton(onClick = { searchOpen = !searchOpen }) {
                        Icon(
                            if (searchOpen) LucideIcons.Close else LucideIcons.Search,
                            contentDescription = stringResource(R.string.visited_places_search_cd),
                        )
                    }
                    IconButton(onClick = { showImports = true }) {
                        Icon(
                            LucideIcons.Folder,
                            contentDescription = stringResource(R.string.visited_places_imports),
                        )
                    }
                },
            )
        },
    ) { padding ->
        Column(
            modifier =
            Modifier
                .padding(padding)
                .fillMaxSize(),
        ) {
            CompactChromeRow(
                periodLabel = periodChipLabel(viewModel.visitPeriod, dayFormat),
                periodSelected = viewModel.visitPeriod !is VisitPeriod.All,
                trackingEnabled = viewModel.trackingEnabled,
                trackingController = trackingController,
                onTrackingChange = viewModel::updateTrackingEnabled,
                onOpenCalendar = viewModel::openPeriodPicker,
                onOpenLayers = { showLayers = true },
            )
            TrackingDetails(
                requested = viewModel.trackingEnabled,
                state = trackingState,
                controller = trackingController,
                onTrackingChange = viewModel::updateTrackingEnabled,
            )
            if (viewModel.correctionActive) {
                CorrectionBanner(onRelease = viewModel::releaseCorrection)
            }

            Box(
                modifier =
                Modifier
                    .weight(1f)
                    .fillMaxWidth(),
            ) {
                VisitedPlacesMapView(
                    cells = viewModel.cells,
                    todayCells = viewModel.todayCells,
                    cameraLat = viewModel.cameraLat,
                    cameraLng = viewModel.cameraLng,
                    cameraMoveToken = viewModel.cameraMoveToken,
                    pickMode = viewModel.pickMode,
                    showLiveTrail = viewModel.showLiveTrail,
                    currentLat = viewModel.currentLat,
                    currentLng = viewModel.currentLng,
                    currentHeading = viewModel.currentHeading,
                    onMapClick = viewModel::onMapClick,
                    onCellClick = viewModel::onCellClick,
                    modifier = Modifier.fillMaxSize(),
                    fitBoundsToken = viewModel.fitBoundsToken,
                )

                if (searchOpen) {
                    Surface(
                        tonalElevation = 3.dp,
                        shadowElevation = 2.dp,
                        modifier =
                        Modifier
                            .align(Alignment.TopCenter)
                            .fillMaxWidth()
                            .padding(8.dp),
                        shape = RoundedCornerShape(12.dp),
                    ) {
                        AddressSearchField(
                            query = viewModel.addressQuery,
                            searching = viewModel.addressSearching,
                            suggestions = viewModel.addressSuggestions,
                            onQueryChange = viewModel::updateAddressQuery,
                            onSearch = viewModel::searchAddress,
                            onSelectSuggestion = {
                                viewModel.selectAddressSuggestion(it)
                                searchOpen = false
                            },
                            onClearSuggestions = viewModel::clearAddressSuggestions,
                        )
                    }
                }

                statusText(viewModel)?.let { message ->
                    Surface(
                        color = MaterialTheme.colorScheme.surface.copy(alpha = 0.92f),
                        shape = RoundedCornerShape(8.dp),
                        modifier =
                        Modifier
                            .align(Alignment.TopCenter)
                            .padding(top = if (searchOpen) 88.dp else 8.dp)
                            .padding(horizontal = 12.dp),
                    ) {
                        Row(
                            verticalAlignment = Alignment.CenterVertically,
                            modifier = Modifier.padding(horizontal = 12.dp, vertical = 8.dp),
                        ) {
                            Text(
                                text = message,
                                style = MaterialTheme.typography.bodySmall,
                                color =
                                if (viewModel.pickMode) {
                                    MaterialTheme.colorScheme.primary
                                } else {
                                    MaterialTheme.colorScheme.onSurface
                                },
                                modifier = Modifier.weight(1f),
                            )
                            if (viewModel.pickMode) {
                                TextButton(onClick = viewModel::cancelPickMode) {
                                    Text(stringResource(R.string.visited_places_cancel_pick))
                                }
                            }
                        }
                    }
                }

                Column(
                    modifier =
                    Modifier
                        .align(Alignment.BottomEnd)
                        .padding(16.dp),
                    verticalArrangement = Arrangement.spacedBy(10.dp),
                    horizontalAlignment = Alignment.End,
                ) {
                    if (viewModel.showLiveTrail &&
                        viewModel.cells.any { it.source == VisitSource.Live }
                    ) {
                        SmallFloatingActionButton(
                            onClick = viewModel::fitVisibleRoute,
                            containerColor = MaterialTheme.colorScheme.surface,
                            contentColor = MaterialTheme.colorScheme.onSurface,
                        ) {
                            Icon(
                                LucideIcons.FitScreen,
                                contentDescription = stringResource(R.string.visited_places_fit_route_cd),
                            )
                        }
                    }
                    Box {
                        FloatingActionButton(onClick = { showAddMenu = true }) {
                            Icon(
                                LucideIcons.Add,
                                contentDescription = stringResource(R.string.visited_places_add_cd),
                            )
                        }
                        DropdownMenu(
                            expanded = showAddMenu,
                            onDismissRequest = { showAddMenu = false },
                        ) {
                            DropdownMenuItem(
                                text = { Text(stringResource(R.string.visited_places_im_here)) },
                                onClick = {
                                    showAddMenu = false
                                    viewModel.markImHere()
                                },
                                leadingIcon = {
                                    Icon(LucideIcons.MapPinned, contentDescription = null)
                                },
                            )
                            DropdownMenuItem(
                                text = { Text(stringResource(R.string.visited_places_pick_on_map)) },
                                onClick = {
                                    showAddMenu = false
                                    viewModel.enablePickMode()
                                },
                                leadingIcon = {
                                    Icon(LucideIcons.Place, contentDescription = null)
                                },
                            )
                        }
                    }
                }

                viewModel.photoScanProgress?.let { progress ->
                    PhotoScanProgressCard(
                        progress = progress,
                        startedAtMs = viewModel.photoScanStartedAtMs,
                        onCancel = viewModel::cancelPhotoScan,
                        modifier =
                        Modifier
                            .align(Alignment.BottomCenter)
                            .fillMaxWidth()
                            .padding(16.dp)
                            .padding(end = 72.dp),
                    )
                }
            }
        }
    }

    if (showLayers) {
        ModalBottomSheet(
            onDismissRequest = { showLayers = false },
            sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true),
        ) {
            LayersSheetContent(
                layerLive = viewModel.layerLive,
                layerPhotos = viewModel.layerPhotos,
                layerGoogle = viewModel.layerGoogle,
                layerToday = viewModel.layerToday,
                liveCount = viewModel.liveCount,
                photoCount = viewModel.photoCount,
                googleCount = viewModel.googleCount,
                todayCount = viewModel.todayCount,
                photosMode = viewModel.photosPeriodMode,
                showPhotosMode = viewModel.layerPhotos && viewModel.visitPeriod !is VisitPeriod.All,
                onLayerChange = viewModel::setLayer,
                onTodayLayerChange = viewModel::setTodayLayer,
                onPhotosModeChange = viewModel::updatePhotosPeriodMode,
            )
            Spacer(modifier = Modifier.height(24.dp))
        }
    }

    if (viewModel.showConfirmSheet) {
        ModalBottomSheet(
            onDismissRequest = viewModel::dismissConfirmSheet,
            sheetState = sheetState,
        ) {
            Column(
                modifier =
                Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 24.dp, vertical = 8.dp),
                verticalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                Text(
                    text = stringResource(R.string.visited_places_confirm_title),
                    style = MaterialTheme.typography.titleMedium,
                )
                Text(
                    text = stringResource(R.string.visited_places_confirm_message),
                    style = MaterialTheme.typography.bodyMedium,
                )
                Button(
                    onClick = viewModel::confirmCurrentLocation,
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Text(stringResource(R.string.visited_places_confirm_ok))
                }
                OutlinedButton(
                    onClick = viewModel::enablePickMode,
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Text(stringResource(R.string.visited_places_pick_on_map))
                }
                TextButton(
                    onClick = viewModel::dismissConfirmSheet,
                    modifier = Modifier.align(Alignment.End),
                ) {
                    Text(stringResource(R.string.visited_places_confirm_dismiss))
                }
                Spacer(modifier = Modifier.height(16.dp))
            }
        }
    }

    viewModel.photoHitsForCell?.let { hits ->
        ModalBottomSheet(
            onDismissRequest = viewModel::dismissPhotoHits,
            sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true),
        ) {
            PhotoHitsSheetContent(
                hits = hits,
                openError = viewModel.photoOpenError == "missing",
                onOpenHit = { hit -> viewModel.openPhotoHit(hit) },
                onDeletePoint = viewModel::requestDeletePhotoCell,
            )
        }
    }

    viewModel.liveHitsForCell?.let { hits ->
        ModalBottomSheet(
            onDismissRequest = viewModel::dismissLiveHits,
            sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true),
        ) {
            LiveHitsSheetContent(
                hits = hits,
                onDeletePoint = viewModel::requestDeleteLiveCell,
            )
        }
    }

    if (viewModel.showPeriodPicker) {
        UnifiedPeriodCalendarDialog(
            period = viewModel.visitPeriod,
            onSelect = viewModel::selectVisitPeriod,
            onDismiss = viewModel::dismissPeriodPicker,
        )
    }

    viewModel.cellPendingDelete?.let { cell ->
        ModalBottomSheet(
            onDismissRequest = viewModel::dismissCellDelete,
            sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true),
        ) {
            DeleteCellSheetContent(
                source = cell.source,
                onConfirm = viewModel::confirmDeleteCell,
                onCancel = viewModel::dismissCellDelete,
            )
        }
    }

    if (showImports) {
        ModalBottomSheet(
            onDismissRequest = { showImports = false },
            sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true),
        ) {
            Column(
                modifier =
                Modifier
                    .fillMaxWidth()
                    .verticalScroll(rememberScrollState())
                    .padding(horizontal = 24.dp, vertical = 8.dp),
                verticalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                Text(
                    text = stringResource(R.string.visited_places_imports),
                    style = MaterialTheme.typography.titleMedium,
                )
                Button(
                    onClick = {
                        viewModel.scanPhotos()
                        showImports = false
                    },
                    enabled = !viewModel.busy,
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Text(stringResource(R.string.visited_places_scan_photos))
                }
                OutlinedButton(
                    onClick = {
                        googleImportLauncher.launch(arrayOf("application/json", "text/*", "*/*"))
                        showImports = false
                    },
                    enabled = !viewModel.busy,
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Text(stringResource(R.string.visited_places_import_google))
                }
                Text(
                    text = stringResource(R.string.visited_places_import_google_hint),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                HorizontalDivider()
                LiveRejectStatsBlock(
                    stats = viewModel.liveSampleStats,
                    periodIsAll = viewModel.visitPeriod is VisitPeriod.All,
                    restorableCount = viewModel.restorableRejectCount,
                    busy = viewModel.busy,
                    onRestore = viewModel::restoreRejectedLiveSamples,
                )
                if (!hasFineLocation()) {
                    TextButton(
                        onClick = {
                            val intent =
                                Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS).apply {
                                    data = Uri.fromParts("package", context.packageName, null)
                                }
                            context.startActivity(intent)
                        },
                    ) {
                        Text(stringResource(R.string.visited_places_open_app_settings))
                    }
                }
                Spacer(modifier = Modifier.height(24.dp))
            }
        }
    }
}

@Composable
private fun LiveRejectStatsBlock(
    stats: LiveSampleStats,
    periodIsAll: Boolean,
    restorableCount: Int,
    busy: Boolean,
    onRestore: () -> Unit,
) {
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Text(
            text = stringResource(R.string.visited_places_live_reject_stats_title),
            style = MaterialTheme.typography.titleSmall,
        )
        if (stats.totalCount == 0) {
            Text(
                text = stringResource(R.string.visited_places_live_reject_stats_empty),
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        } else {
            val percent = stats.rejectPercent ?: 0
            Text(
                text =
                stringResource(
                    if (periodIsAll) {
                        R.string.visited_places_live_reject_stats_today
                    } else {
                        R.string.visited_places_live_reject_stats_period
                    },
                    stats.acceptedCount,
                    stats.rejectedCount,
                    percent,
                ),
                style = MaterialTheme.typography.bodyMedium,
            )
            if (stats.rejectsByReason.isNotEmpty()) {
                Text(
                    text =
                    stringResource(
                        R.string.visited_places_live_reject_reasons,
                        stats.rejectsByReason.entries.joinToString { "${it.key} ${it.value}" },
                    ),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
        }
        Text(
            text = stringResource(R.string.visited_places_live_reject_restore_hint),
            style = MaterialTheme.typography.bodySmall,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )
        OutlinedButton(
            onClick = onRestore,
            enabled = !busy && restorableCount > 0,
            modifier = Modifier.fillMaxWidth(),
        ) {
            Text(
                stringResource(R.string.visited_places_live_reject_restore) +
                    if (restorableCount > 0) " ($restorableCount)" else "",
            )
        }
    }
}

@Composable
private fun PhotoScanProgressCard(
    progress: PhotoVisitImporter.Progress,
    startedAtMs: Long,
    onCancel: () -> Unit,
    modifier: Modifier = Modifier,
) {
    var nowMs by remember { mutableLongStateOf(System.currentTimeMillis()) }
    LaunchedEffect(startedAtMs) {
        while (true) {
            nowMs = System.currentTimeMillis()
            delay(500)
        }
    }
    val elapsedMs =
        if (startedAtMs > 0L) {
            (nowMs - startedAtMs).coerceAtLeast(progress.elapsedMs)
        } else {
            progress.elapsedMs
        }
    val fraction =
        if (progress.total > 0) {
            (progress.processed.toFloat() / progress.total.toFloat()).coerceIn(0f, 1f)
        } else {
            0f
        }
    Card(
        modifier = modifier,
        shape = RoundedCornerShape(16.dp),
        elevation = CardDefaults.cardElevation(defaultElevation = 10.dp),
        colors =
        CardDefaults.cardColors(
            containerColor = MaterialTheme.colorScheme.surfaceContainerHigh,
        ),
    ) {
        Column(
            modifier =
            Modifier
                .fillMaxWidth()
                .padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            Text(
                text = stringResource(R.string.visited_places_scan_progress_title),
                style = MaterialTheme.typography.titleMedium,
            )
            if (progress.total > 0) {
                LinearProgressIndicator(
                    progress = { fraction },
                    modifier =
                    Modifier
                        .fillMaxWidth()
                        .height(8.dp),
                )
            } else {
                LinearProgressIndicator(
                    modifier =
                    Modifier
                        .fillMaxWidth()
                        .height(8.dp),
                )
            }
            Text(
                text =
                stringResource(
                    R.string.visited_places_scan_progress_counts,
                    progress.processed,
                    progress.total.coerceAtLeast(progress.processed),
                    progress.accepted,
                    progress.skipped,
                    progress.already,
                ),
                style = MaterialTheme.typography.bodyMedium,
            )
            Text(
                text =
                stringResource(
                    R.string.visited_places_scan_progress_elapsed,
                    formatElapsed(elapsedMs),
                ),
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
            OutlinedButton(
                onClick = onCancel,
                modifier = Modifier.fillMaxWidth(),
            ) {
                Text(stringResource(R.string.visited_places_scan_cancel))
            }
        }
    }
}

private fun formatElapsed(elapsedMs: Long): String {
    val totalSec = (elapsedMs / 1000L).coerceAtLeast(0L)
    val minutes = totalSec / 60L
    val seconds = totalSec % 60L
    return String.format(Locale.US, "%d:%02d", minutes, seconds)
}

@Composable
private fun statusText(viewModel: VisitedPlacesViewModel): String? {
    viewModel.statusMessage?.let { return it }
    return when (viewModel.statusMessageKey) {
        VisitedPlacesViewModel.StatusMessage.GettingLocation ->
            stringResource(R.string.visited_places_status_getting_location)

        VisitedPlacesViewModel.StatusMessage.LocationFailed ->
            stringResource(R.string.visited_places_status_location_failed)

        VisitedPlacesViewModel.StatusMessage.LivePointAdded ->
            stringResource(R.string.visited_places_status_live_added)

        VisitedPlacesViewModel.StatusMessage.PickModeOn ->
            stringResource(R.string.visited_places_pick_hint)

        VisitedPlacesViewModel.StatusMessage.PointDeleted ->
            stringResource(R.string.visited_places_status_point_deleted)

        VisitedPlacesViewModel.StatusMessage.AddressNotFound ->
            stringResource(R.string.visited_places_address_not_found)

        VisitedPlacesViewModel.StatusMessage.AddressUnavailable ->
            stringResource(R.string.visited_places_address_unavailable)

        null -> if (viewModel.pickMode) stringResource(R.string.visited_places_pick_hint) else null
    }
}

@Composable
private fun AddressSearchField(
    query: String,
    searching: Boolean,
    suggestions: List<AddressSearchResult>,
    onQueryChange: (String) -> Unit,
    onSearch: () -> Unit,
    onSelectSuggestion: (AddressSearchResult) -> Unit,
    onClearSuggestions: () -> Unit,
) {
    val focusManager = LocalFocusManager.current
    Column(
        modifier =
        Modifier
            .fillMaxWidth()
            .padding(horizontal = 12.dp, vertical = 4.dp),
        verticalArrangement = Arrangement.spacedBy(4.dp),
    ) {
        OutlinedTextField(
            value = query,
            onValueChange = onQueryChange,
            modifier = Modifier.fillMaxWidth(),
            singleLine = true,
            label = { Text(stringResource(R.string.visited_places_address_label)) },
            placeholder = { Text(stringResource(R.string.visited_places_address_hint)) },
            leadingIcon = {
                Icon(
                    imageVector = LucideIcons.Search,
                    contentDescription = null,
                    modifier = Modifier.size(20.dp),
                )
            },
            trailingIcon = {
                when {
                    searching -> {
                        CircularProgressIndicator(
                            modifier = Modifier.size(20.dp),
                            strokeWidth = 2.dp,
                        )
                    }

                    query.isNotBlank() -> {
                        IconButton(
                            onClick = {
                                focusManager.clearFocus()
                                onSearch()
                            },
                        ) {
                            Icon(
                                imageVector = LucideIcons.Place,
                                contentDescription =
                                stringResource(R.string.visited_places_address_search),
                            )
                        }
                    }
                }
            },
            keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search),
            keyboardActions =
            KeyboardActions(
                onSearch = {
                    focusManager.clearFocus()
                    onSearch()
                },
            ),
            enabled = !searching,
        )
        if (suggestions.isNotEmpty()) {
            Card(
                modifier = Modifier.fillMaxWidth(),
                shape = RoundedCornerShape(12.dp),
                colors =
                CardDefaults.cardColors(
                    containerColor = MaterialTheme.colorScheme.surfaceContainerHigh,
                ),
            ) {
                Column {
                    suggestions.forEachIndexed { index, suggestion ->
                        Row(
                            modifier =
                            Modifier
                                .fillMaxWidth()
                                .clickable {
                                    focusManager.clearFocus()
                                    onSelectSuggestion(suggestion)
                                }.padding(horizontal = 14.dp, vertical = 12.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Icon(
                                imageVector = LucideIcons.Place,
                                contentDescription = null,
                                modifier = Modifier.size(18.dp),
                                tint = MaterialTheme.colorScheme.primary,
                            )
                            Spacer(modifier = Modifier.width(10.dp))
                            Text(
                                text = suggestion.label,
                                style = MaterialTheme.typography.bodyMedium,
                                modifier = Modifier.weight(1f),
                            )
                        }
                        if (index < suggestions.lastIndex) {
                            HorizontalDivider()
                        }
                    }
                    TextButton(
                        onClick = onClearSuggestions,
                        modifier = Modifier.align(Alignment.End),
                    ) {
                        Text(stringResource(R.string.visited_places_address_dismiss))
                    }
                }
            }
        }
    }
}

@Composable
private fun DeleteCellSheetContent(
    source: VisitSource,
    onConfirm: () -> Unit,
    onCancel: () -> Unit,
) {
    val message =
        when (source) {
            VisitSource.Photos -> stringResource(R.string.visited_places_delete_photo_message)
            VisitSource.Live -> stringResource(R.string.visited_places_delete_live_message)
            VisitSource.Google -> stringResource(R.string.visited_places_delete_google_message)
        }
    Column(
        modifier =
        Modifier
            .fillMaxWidth()
            .padding(horizontal = 24.dp, vertical = 8.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Text(
            text = stringResource(R.string.visited_places_delete_title),
            style = MaterialTheme.typography.titleMedium,
        )
        Text(
            text = message,
            style = MaterialTheme.typography.bodyMedium,
        )
        Button(
            onClick = onConfirm,
            modifier = Modifier.fillMaxWidth(),
            colors =
            ButtonDefaults.buttonColors(
                containerColor = MaterialTheme.colorScheme.error,
                contentColor = MaterialTheme.colorScheme.onError,
            ),
        ) {
            Icon(
                imageVector = LucideIcons.Delete,
                contentDescription = null,
                modifier = Modifier.size(18.dp),
            )
            Spacer(modifier = Modifier.width(6.dp))
            Text(stringResource(R.string.visited_places_delete_confirm))
        }
        TextButton(
            onClick = onCancel,
            modifier = Modifier.align(Alignment.End),
        ) {
            Text(stringResource(R.string.visited_places_delete_cancel))
        }
        Spacer(modifier = Modifier.height(16.dp))
    }
}

@Composable
private fun CorrectionBanner(onRelease: () -> Unit) {
    Row(
        modifier =
        Modifier
            .fillMaxWidth()
            .padding(horizontal = 12.dp, vertical = 2.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(
            text = stringResource(R.string.visited_places_correction_active),
            style = MaterialTheme.typography.bodySmall,
            modifier = Modifier.weight(1f),
        )
        TextButton(onClick = onRelease) {
            Text(stringResource(R.string.visited_places_correction_release))
        }
    }
}

@Composable
private fun CompactChromeRow(
    periodLabel: String,
    periodSelected: Boolean,
    trackingEnabled: Boolean,
    trackingController: TrackingController,
    onTrackingChange: (Boolean) -> Unit,
    onOpenCalendar: () -> Unit,
    onOpenLayers: () -> Unit,
) {
    Row(
        modifier =
        Modifier
            .fillMaxWidth()
            .padding(horizontal = 8.dp, vertical = 4.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(4.dp),
    ) {
        FilterChip(
            selected = periodSelected,
            onClick = onOpenCalendar,
            label = { Text(periodLabel, maxLines = 1) },
            leadingIcon = {
                Icon(
                    LucideIcons.DateRange,
                    contentDescription = null,
                    modifier = Modifier.size(18.dp),
                )
            },
            modifier = Modifier.weight(1f, fill = false),
        )
        TrackingSwitch(
            requested = trackingEnabled,
            controller = trackingController,
            onTrackingChange = onTrackingChange,
        )
        IconButton(onClick = onOpenLayers) {
            Icon(
                LucideIcons.Layers,
                contentDescription = stringResource(R.string.visited_places_layers_cd),
            )
        }
    }
}

@Composable
private fun LayersSheetContent(
    layerLive: Boolean,
    layerPhotos: Boolean,
    layerGoogle: Boolean,
    layerToday: Boolean,
    liveCount: Int,
    photoCount: Int,
    googleCount: Int,
    todayCount: Int,
    photosMode: PhotosPeriodMode,
    showPhotosMode: Boolean,
    onLayerChange: (VisitSource, Boolean) -> Unit,
    onTodayLayerChange: (Boolean) -> Unit,
    onPhotosModeChange: (PhotosPeriodMode) -> Unit,
) {
    Column(
        modifier =
        Modifier
            .fillMaxWidth()
            .padding(horizontal = 24.dp, vertical = 8.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        Text(
            text = stringResource(R.string.visited_places_layers_title),
            style = MaterialTheme.typography.titleMedium,
        )
        FilterChip(
            selected = layerLive,
            onClick = { onLayerChange(VisitSource.Live, !layerLive) },
            label = { Text(stringResource(R.string.visited_places_layer_live, liveCount)) },
        )
        FilterChip(
            selected = layerPhotos,
            onClick = { onLayerChange(VisitSource.Photos, !layerPhotos) },
            label = { Text(stringResource(R.string.visited_places_layer_photos, photoCount)) },
        )
        FilterChip(
            selected = layerGoogle,
            onClick = { onLayerChange(VisitSource.Google, !layerGoogle) },
            label = { Text(stringResource(R.string.visited_places_layer_google, googleCount)) },
        )
        FilterChip(
            selected = layerToday,
            onClick = { onTodayLayerChange(!layerToday) },
            label = { Text(stringResource(R.string.visited_places_layer_today, todayCount)) },
        )
        if (showPhotosMode) {
            HorizontalDivider(modifier = Modifier.padding(vertical = 4.dp))
            FilterChip(
                selected = photosMode == PhotosPeriodMode.AllGrouped,
                onClick = { onPhotosModeChange(PhotosPeriodMode.AllGrouped) },
                label = { Text(stringResource(R.string.visited_places_photos_mode_all)) },
            )
            FilterChip(
                selected = photosMode == PhotosPeriodMode.FilteredByPeriod,
                onClick = { onPhotosModeChange(PhotosPeriodMode.FilteredByPeriod) },
                label = { Text(stringResource(R.string.visited_places_photos_mode_period)) },
            )
        }
    }
}

@Composable
private fun periodChipLabel(
    period: VisitPeriod,
    dayFormat: DateFormat,
): String = when (period) {
    VisitPeriod.All -> stringResource(R.string.visited_places_period_all)

    is VisitPeriod.SingleDay ->
        stringResource(
            R.string.visited_places_period_day_label,
            dayFormat.format(Date(period.startMs)),
        )

    is VisitPeriod.DateRange ->
        stringResource(
            R.string.visited_places_period_range_label,
            dayFormat.format(Date(period.startMs)),
            dayFormat.format(Date(period.endExclusiveMs - 1L)),
        )
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun UnifiedPeriodCalendarDialog(
    period: VisitPeriod,
    onSelect: (VisitPeriod) -> Unit,
    onDismiss: () -> Unit,
) {
    val (initialStart, initialEnd) =
        when (period) {
            is VisitPeriod.DateRange -> period.startMs to (period.endExclusiveMs - 1L)

            is VisitPeriod.SingleDay -> period.startMs to period.startMs

            VisitPeriod.All -> {
                val now = System.currentTimeMillis()
                now to now
            }
        }
    val rangePickerState =
        rememberDateRangePickerState(
            initialSelectedStartDateMillis = VisitDay.toUtcPickerMillis(initialStart),
            initialSelectedEndDateMillis = VisitDay.toUtcPickerMillis(initialEnd),
        )
    DatePickerDialog(
        onDismissRequest = onDismiss,
        confirmButton = {
            TextButton(
                onClick = {
                    val startUtc = rangePickerState.selectedStartDateMillis ?: return@TextButton
                    val start = VisitDay.fromUtcPickerMillis(startUtc)
                    val end =
                        rangePickerState.selectedEndDateMillis?.let(VisitDay::fromUtcPickerMillis)
                    onSelect(VisitPeriod.fromPickerSelection(start, end))
                },
                enabled = rangePickerState.selectedStartDateMillis != null,
            ) {
                Text(stringResource(R.string.visited_places_period_confirm))
            }
        },
        dismissButton = {
            Row {
                TextButton(onClick = { onSelect(VisitPeriod.All) }) {
                    Text(stringResource(R.string.visited_places_period_all))
                }
                TextButton(onClick = onDismiss) {
                    Text(stringResource(R.string.visited_places_period_cancel))
                }
            }
        },
    ) {
        Column {
            Text(
                text = stringResource(R.string.visited_places_period_picker_hint),
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                modifier = Modifier.padding(horizontal = 24.dp, vertical = 8.dp),
            )
            DateRangePicker(
                state = rangePickerState,
                title = {
                    Text(
                        text = stringResource(R.string.visited_places_period_picker_title),
                        modifier = Modifier.padding(horizontal = 24.dp, vertical = 8.dp),
                    )
                },
                modifier =
                Modifier
                    .fillMaxWidth()
                    .heightIn(max = 520.dp),
            )
        }
    }
}

@Composable
private fun LiveHitsSheetContent(
    hits: List<LiveHit>,
    onDeletePoint: () -> Unit,
) {
    val dateTimeFormat =
        remember {
            DateFormat.getDateTimeInstance(DateFormat.MEDIUM, DateFormat.SHORT)
        }
    Column(
        modifier =
        Modifier
            .fillMaxWidth()
            .padding(horizontal = 24.dp, vertical = 8.dp),
    ) {
        Text(
            text = stringResource(R.string.visited_places_live_hits_title, hits.size),
            style = MaterialTheme.typography.titleMedium,
        )
        Text(
            text = stringResource(R.string.visited_places_live_hits_hint),
            style = MaterialTheme.typography.bodySmall,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
            modifier = Modifier.padding(top = 4.dp, bottom = 8.dp),
        )
        LazyColumn(
            modifier =
            Modifier
                .fillMaxWidth()
                .heightIn(max = 360.dp),
        ) {
            items(hits, key = { it.id }) { hit ->
                Row(
                    modifier =
                    Modifier
                        .fillMaxWidth()
                        .padding(vertical = 12.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Icon(
                        imageVector = LucideIcons.MapPinned,
                        contentDescription = null,
                        modifier = Modifier.size(20.dp),
                        tint = MaterialTheme.colorScheme.primary,
                    )
                    Spacer(modifier = Modifier.width(12.dp))
                    Column(modifier = Modifier.weight(1f)) {
                        Text(
                            text = dateTimeFormat.format(Date(hit.timeMs)),
                            style = MaterialTheme.typography.bodyLarge,
                        )
                        if (hit.here || hit.manual) {
                            Text(
                                text =
                                stringResource(
                                    if (hit.here) {
                                        R.string.visited_places_live_hit_here
                                    } else {
                                        R.string.visited_places_live_hit_manual
                                    },
                                ),
                                style = MaterialTheme.typography.bodySmall,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                            )
                        }
                    }
                }
                HorizontalDivider()
            }
        }
        OutlinedButton(
            onClick = onDeletePoint,
            modifier =
            Modifier
                .fillMaxWidth()
                .padding(top = 12.dp),
            colors =
            ButtonDefaults.outlinedButtonColors(
                contentColor = MaterialTheme.colorScheme.error,
            ),
        ) {
            Icon(
                imageVector = LucideIcons.Delete,
                contentDescription = null,
                modifier = Modifier.size(18.dp),
            )
            Spacer(modifier = Modifier.width(6.dp))
            Text(stringResource(R.string.visited_places_delete_point))
        }
        Spacer(modifier = Modifier.height(24.dp))
    }
}

@Composable
private fun PhotoHitsSheetContent(
    hits: List<PhotoHit>,
    openError: Boolean,
    onOpenHit: (PhotoHit) -> Unit,
    onDeletePoint: () -> Unit,
) {
    val dayGroups = remember(hits) { groupPhotoHitsByDay(hits) }
    val dateFormat = remember { DateFormat.getDateInstance(DateFormat.MEDIUM) }
    Column(
        modifier =
        Modifier
            .fillMaxWidth()
            .padding(horizontal = 24.dp, vertical = 8.dp),
    ) {
        Text(
            text = stringResource(R.string.visited_places_photo_dates_title, hits.size),
            style = MaterialTheme.typography.titleMedium,
        )
        Text(
            text = stringResource(R.string.visited_places_photo_dates_hint),
            style = MaterialTheme.typography.bodySmall,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
            modifier = Modifier.padding(top = 4.dp, bottom = 8.dp),
        )
        if (openError) {
            Text(
                text = stringResource(R.string.visited_places_photo_missing),
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.error,
                modifier = Modifier.padding(bottom = 8.dp),
            )
        }
        LazyColumn(
            modifier =
            Modifier
                .fillMaxWidth()
                .heightIn(max = 360.dp),
        ) {
            items(dayGroups, key = { it.dayKey }) { group ->
                Row(
                    modifier =
                    Modifier
                        .fillMaxWidth()
                        .clickable { onOpenHit(group.newestHit) }
                        .padding(vertical = 12.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Icon(
                        imageVector = LucideIcons.PhotoLibrary,
                        contentDescription = null,
                        modifier = Modifier.size(20.dp),
                        tint = MaterialTheme.colorScheme.primary,
                    )
                    Spacer(modifier = Modifier.width(12.dp))
                    Column(modifier = Modifier.weight(1f)) {
                        Text(
                            text = dateFormat.format(Date(group.newestHit.takenMs)),
                            style = MaterialTheme.typography.bodyLarge,
                        )
                        if (group.count > 1) {
                            Text(
                                text =
                                stringResource(
                                    R.string.visited_places_photo_day_count,
                                    group.count,
                                ),
                                style = MaterialTheme.typography.bodySmall,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                            )
                        }
                    }
                }
                HorizontalDivider()
            }
        }
        OutlinedButton(
            onClick = onDeletePoint,
            modifier =
            Modifier
                .fillMaxWidth()
                .padding(top = 12.dp),
            colors =
            ButtonDefaults.outlinedButtonColors(
                contentColor = MaterialTheme.colorScheme.error,
            ),
        ) {
            Icon(
                imageVector = LucideIcons.Delete,
                contentDescription = null,
                modifier = Modifier.size(18.dp),
            )
            Spacer(modifier = Modifier.width(6.dp))
            Text(stringResource(R.string.visited_places_delete_point))
        }
        Spacer(modifier = Modifier.height(24.dp))
    }
}

private data class PhotoDayGroup(
    val dayKey: Long,
    val newestHit: PhotoHit,
    val count: Int,
)

private fun groupPhotoHitsByDay(hits: List<PhotoHit>): List<PhotoDayGroup> {
    val calendar = Calendar.getInstance()
    val grouped = linkedMapOf<Long, MutableList<PhotoHit>>()
    for (hit in hits) {
        calendar.timeInMillis = hit.takenMs
        calendar.set(Calendar.HOUR_OF_DAY, 0)
        calendar.set(Calendar.MINUTE, 0)
        calendar.set(Calendar.SECOND, 0)
        calendar.set(Calendar.MILLISECOND, 0)
        val key = calendar.timeInMillis
        grouped.getOrPut(key) { mutableListOf() }.add(hit)
    }
    return grouped.entries.map { (dayKey, dayHits) ->
        PhotoDayGroup(
            dayKey = dayKey,
            newestHit = dayHits.first(),
            count = dayHits.size,
        )
    }
}
