package dev.harrix.hsk.ui.visitedplaces

import android.Manifest
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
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
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.DatePicker
import androidx.compose.material3.DatePickerDialog
import androidx.compose.material3.DateRangePicker
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilterChip
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.rememberDatePickerState
import androidx.compose.material3.rememberDateRangePickerState
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.unit.dp
import androidx.core.content.ContextCompat
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleEventObserver
import androidx.lifecycle.compose.LocalLifecycleOwner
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
    val lifecycleOwner = LocalLifecycleOwner.current
    var showImports by remember { mutableStateOf(false) }
    val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)

    DisposableEffect(lifecycleOwner) {
        val observer =
            LifecycleEventObserver { _, event ->
                if (event == Lifecycle.Event.ON_RESUME) {
                    viewModel.refreshFromUi()
                }
            }
        lifecycleOwner.lifecycle.addObserver(observer)
        onDispose { lifecycleOwner.lifecycle.removeObserver(observer) }
    }

    fun hasFineLocation(): Boolean = ContextCompat.checkSelfPermission(
        context,
        Manifest.permission.ACCESS_FINE_LOCATION,
    ) == PackageManager.PERMISSION_GRANTED

    fun hasBackgroundLocation(): Boolean = if (Build.VERSION.SDK_INT < Build.VERSION_CODES.Q) {
        true
    } else {
        ContextCompat.checkSelfPermission(
            context,
            Manifest.permission.ACCESS_BACKGROUND_LOCATION,
        ) == PackageManager.PERMISSION_GRANTED
    }

    val finePermissionLauncher =
        rememberLauncherForActivityResult(
            ActivityResultContracts.RequestMultiplePermissions(),
        ) { grants ->
            val granted =
                grants[Manifest.permission.ACCESS_FINE_LOCATION] == true ||
                    grants[Manifest.permission.ACCESS_COARSE_LOCATION] == true
            if (granted) {
                viewModel.requestCurrentLocation(promptIfMismatch = true)
            }
        }

    val backgroundPermissionLauncher =
        rememberLauncherForActivityResult(
            ActivityResultContracts.RequestPermission(),
        ) { granted ->
            if (granted && hasFineLocation()) {
                viewModel.updateTrackingEnabled(true)
            }
        }

    val googleImportLauncher =
        rememberLauncherForActivityResult(
            ActivityResultContracts.OpenDocument(),
        ) { uri: Uri? ->
            if (uri != null) {
                viewModel.importGoogleUri(uri)
            }
        }

    fun toggleTracking(enabled: Boolean) {
        if (!enabled) {
            viewModel.updateTrackingEnabled(false)
            return
        }
        if (!hasFineLocation()) {
            finePermissionLauncher.launch(
                arrayOf(
                    Manifest.permission.ACCESS_FINE_LOCATION,
                    Manifest.permission.ACCESS_COARSE_LOCATION,
                ),
            )
            return
        }
        if (!hasBackgroundLocation()) {
            backgroundPermissionLauncher.launch(Manifest.permission.ACCESS_BACKGROUND_LOCATION)
            return
        }
        viewModel.updateTrackingEnabled(true)
    }

    BackHandler(onBack = onClose)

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
            Row(
                modifier =
                Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 16.dp, vertical = 8.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Column(modifier = Modifier.weight(1f)) {
                    Text(
                        text = stringResource(R.string.visited_places_tracking),
                        style = MaterialTheme.typography.titleMedium,
                    )
                    Text(
                        text =
                        if (viewModel.trackingEnabled) {
                            stringResource(R.string.visited_places_tracking_on)
                        } else {
                            stringResource(R.string.visited_places_tracking_off)
                        },
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
                Switch(
                    checked = viewModel.trackingEnabled,
                    onCheckedChange = { toggleTracking(it) },
                )
            }

            Row(
                modifier =
                Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 12.dp),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                FilterChip(
                    selected = viewModel.layerLive,
                    onClick = {
                        viewModel.setLayer(VisitSource.Live, !viewModel.layerLive)
                    },
                    label = {
                        Text(
                            stringResource(
                                R.string.visited_places_layer_live,
                                viewModel.liveCount,
                            ),
                        )
                    },
                )
                FilterChip(
                    selected = viewModel.layerPhotos,
                    onClick = {
                        viewModel.setLayer(VisitSource.Photos, !viewModel.layerPhotos)
                    },
                    label = {
                        Text(
                            stringResource(
                                R.string.visited_places_layer_photos,
                                viewModel.photoCount,
                            ),
                        )
                    },
                )
                FilterChip(
                    selected = viewModel.layerGoogle,
                    onClick = {
                        viewModel.setLayer(VisitSource.Google, !viewModel.layerGoogle)
                    },
                    label = {
                        Text(
                            stringResource(
                                R.string.visited_places_layer_google,
                                viewModel.googleCount,
                            ),
                        )
                    },
                )
            }

            if (viewModel.layerLive || viewModel.layerPhotos) {
                PeriodFilterRow(
                    period = viewModel.visitPeriod,
                    photosMode = viewModel.photosPeriodMode,
                    showPhotosMode = viewModel.layerPhotos && viewModel.visitPeriod !is VisitPeriod.All,
                    onOpenPicker = viewModel::openPeriodPicker,
                    onClear = { viewModel.selectVisitPeriod(VisitPeriod.All) },
                    onPhotosModeChange = viewModel::updatePhotosPeriodMode,
                )
            }

            AddressSearchField(
                query = viewModel.addressQuery,
                searching = viewModel.addressSearching,
                suggestions = viewModel.addressSuggestions,
                onQueryChange = viewModel::updateAddressQuery,
                onSearch = viewModel::searchAddress,
                onSelectSuggestion = viewModel::selectAddressSuggestion,
                onClearSuggestions = viewModel::clearAddressSuggestions,
            )

            statusText(viewModel)?.let { message ->
                Text(
                    text = message,
                    modifier = Modifier.padding(horizontal = 16.dp, vertical = 4.dp),
                    style = MaterialTheme.typography.bodySmall,
                    color =
                    if (viewModel.pickMode || viewModel.statusMessageKey == VisitedPlacesViewModel.StatusMessage.PickModeOn) {
                        MaterialTheme.colorScheme.primary
                    } else {
                        MaterialTheme.colorScheme.onSurfaceVariant
                    },
                )
            }

            Box(
                modifier =
                Modifier
                    .weight(1f)
                    .fillMaxWidth()
                    .padding(top = 8.dp),
            ) {
                VisitedPlacesMapView(
                    cells = viewModel.cells,
                    cameraLat = viewModel.cameraLat,
                    cameraLng = viewModel.cameraLng,
                    cameraMoveToken = viewModel.cameraMoveToken,
                    pickMode = viewModel.pickMode,
                    showLiveTrail = viewModel.showLiveTrail,
                    onMapClick = viewModel::onMapClick,
                    onCellClick = viewModel::onCellClick,
                    modifier = Modifier.fillMaxSize(),
                )
                viewModel.photoScanProgress?.let { progress ->
                    PhotoScanProgressCard(
                        progress = progress,
                        startedAtMs = viewModel.photoScanStartedAtMs,
                        onCancel = viewModel::cancelPhotoScan,
                        modifier =
                        Modifier
                            .align(Alignment.BottomCenter)
                            .fillMaxWidth()
                            .padding(16.dp),
                    )
                }
            }

            Row(
                modifier =
                Modifier
                    .fillMaxWidth()
                    .padding(16.dp),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                OutlinedButton(
                    onClick = { viewModel.markImHere() },
                    modifier = Modifier.weight(1f),
                ) {
                    Icon(
                        LucideIcons.MapPinned,
                        contentDescription = null,
                        modifier = Modifier.size(18.dp),
                    )
                    Spacer(modifier = Modifier.width(6.dp))
                    Text(stringResource(R.string.visited_places_im_here))
                }
                if (viewModel.pickMode) {
                    Button(
                        onClick = { viewModel.enablePickMode() },
                        modifier = Modifier.weight(1f),
                    ) {
                        Text(stringResource(R.string.visited_places_pick_on_map_active))
                    }
                } else {
                    OutlinedButton(
                        onClick = { viewModel.enablePickMode() },
                        modifier = Modifier.weight(1f),
                    ) {
                        Text(stringResource(R.string.visited_places_pick_on_map))
                    }
                }
            }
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
        ModalBottomSheet(
            onDismissRequest = viewModel::dismissPeriodPicker,
            sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true),
        ) {
            PeriodPickerSheetContent(
                period = viewModel.visitPeriod,
                onSelectAll = { viewModel.selectVisitPeriod(VisitPeriod.All) },
                onSelectDay = { dayMs ->
                    viewModel.selectVisitPeriod(VisitPeriod.day(dayMs))
                },
                onSelectRange = { startMs, endInclusiveMs ->
                    viewModel.selectVisitPeriod(VisitPeriod.range(startMs, endInclusiveMs))
                },
                onDismiss = viewModel::dismissPeriodPicker,
            )
        }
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
private fun PeriodFilterRow(
    period: VisitPeriod,
    photosMode: PhotosPeriodMode,
    showPhotosMode: Boolean,
    onOpenPicker: () -> Unit,
    onClear: () -> Unit,
    onPhotosModeChange: (PhotosPeriodMode) -> Unit,
) {
    val dayFormat = remember { DateFormat.getDateInstance(DateFormat.MEDIUM) }
    Column(
        modifier =
        Modifier
            .fillMaxWidth()
            .padding(horizontal = 12.dp, vertical = 4.dp),
        verticalArrangement = Arrangement.spacedBy(4.dp),
    ) {
        Row(
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            FilterChip(
                selected = period !is VisitPeriod.All,
                onClick = onOpenPicker,
                label = {
                    Text(periodChipLabel(period, dayFormat))
                },
                leadingIcon = {
                    Icon(
                        imageVector = LucideIcons.DateRange,
                        contentDescription = null,
                        modifier = Modifier.size(18.dp),
                    )
                },
            )
            if (period !is VisitPeriod.All) {
                TextButton(onClick = onClear) {
                    Text(stringResource(R.string.visited_places_period_clear))
                }
            }
        }
        if (showPhotosMode) {
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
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
private fun PeriodPickerSheetContent(
    period: VisitPeriod,
    onSelectAll: () -> Unit,
    onSelectDay: (Long) -> Unit,
    onSelectRange: (Long, Long) -> Unit,
    onDismiss: () -> Unit,
) {
    var showDayPicker by remember { mutableStateOf(false) }
    var showRangePicker by remember { mutableStateOf(false) }
    val dayFormat = remember { DateFormat.getDateInstance(DateFormat.MEDIUM) }

    Column(
        modifier =
        Modifier
            .fillMaxWidth()
            .padding(horizontal = 24.dp, vertical = 8.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        Text(
            text = stringResource(R.string.visited_places_period_picker_title),
            style = MaterialTheme.typography.titleMedium,
        )
        Text(
            text = stringResource(R.string.visited_places_period_picker_hint),
            style = MaterialTheme.typography.bodySmall,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )
        Text(
            text = periodChipLabel(period, dayFormat),
            style = MaterialTheme.typography.bodyMedium,
            color = MaterialTheme.colorScheme.primary,
        )
        Button(
            onClick = onSelectAll,
            modifier = Modifier.fillMaxWidth(),
        ) {
            Text(stringResource(R.string.visited_places_period_all))
        }
        OutlinedButton(
            onClick = { showDayPicker = true },
            modifier = Modifier.fillMaxWidth(),
        ) {
            Text(stringResource(R.string.visited_places_period_pick_day))
        }
        OutlinedButton(
            onClick = { showRangePicker = true },
            modifier = Modifier.fillMaxWidth(),
        ) {
            Text(stringResource(R.string.visited_places_period_pick_range))
        }
        TextButton(
            onClick = onDismiss,
            modifier = Modifier.align(Alignment.End),
        ) {
            Text(stringResource(R.string.visited_places_period_cancel))
        }
        Spacer(modifier = Modifier.height(16.dp))
    }

    if (showDayPicker) {
        val initial =
            when (period) {
                is VisitPeriod.SingleDay -> period.startMs
                is VisitPeriod.DateRange -> period.startMs
                VisitPeriod.All -> System.currentTimeMillis()
            }
        val datePickerState =
            rememberDatePickerState(
                initialSelectedDateMillis = VisitDay.toUtcPickerMillis(initial),
            )
        DatePickerDialog(
            onDismissRequest = { showDayPicker = false },
            confirmButton = {
                TextButton(
                    onClick = {
                        val selected = datePickerState.selectedDateMillis
                        if (selected != null) {
                            onSelectDay(VisitDay.fromUtcPickerMillis(selected))
                        }
                        showDayPicker = false
                    },
                ) {
                    Text(stringResource(R.string.visited_places_period_confirm))
                }
            },
            dismissButton = {
                TextButton(onClick = { showDayPicker = false }) {
                    Text(stringResource(R.string.visited_places_period_cancel))
                }
            },
        ) {
            DatePicker(state = datePickerState)
        }
    }

    if (showRangePicker) {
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
            onDismissRequest = { showRangePicker = false },
            confirmButton = {
                TextButton(
                    onClick = {
                        val start = rangePickerState.selectedStartDateMillis
                        val end = rangePickerState.selectedEndDateMillis
                        if (start != null && end != null) {
                            onSelectRange(
                                VisitDay.fromUtcPickerMillis(start),
                                VisitDay.fromUtcPickerMillis(end),
                            )
                        }
                        showRangePicker = false
                    },
                    enabled =
                    rangePickerState.selectedStartDateMillis != null &&
                        rangePickerState.selectedEndDateMillis != null,
                ) {
                    Text(stringResource(R.string.visited_places_period_confirm))
                }
            },
            dismissButton = {
                TextButton(onClick = { showRangePicker = false }) {
                    Text(stringResource(R.string.visited_places_period_cancel))
                }
            },
        ) {
            DateRangePicker(
                state = rangePickerState,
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
                        if (hit.manual) {
                            Text(
                                text = stringResource(R.string.visited_places_live_hit_manual),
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
