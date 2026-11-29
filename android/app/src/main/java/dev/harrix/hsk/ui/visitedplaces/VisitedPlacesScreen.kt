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
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.core.content.ContextCompat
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
import dev.harrix.hsk.visitedplaces.VisitSource

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun VisitedPlacesScreen(
    onClose: () -> Unit,
    modifier: Modifier = Modifier,
    viewModel: VisitedPlacesViewModel = viewModel(),
) {
    val context = LocalContext.current
    var showImports by remember { mutableStateOf(false) }
    val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)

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

            if (viewModel.pickMode) {
                Text(
                    text = stringResource(R.string.visited_places_pick_hint),
                    modifier = Modifier.padding(horizontal = 16.dp, vertical = 4.dp),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.primary,
                )
            }

            viewModel.statusMessage?.let { message ->
                Text(
                    text = message,
                    modifier = Modifier.padding(horizontal = 16.dp, vertical = 4.dp),
                    style = MaterialTheme.typography.bodySmall,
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
                    pickMode = viewModel.pickMode,
                    onMapClick = viewModel::onMapClick,
                    modifier = Modifier.fillMaxSize(),
                )
                if (viewModel.busy) {
                    CircularProgressIndicator(modifier = Modifier.align(Alignment.Center))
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
                OutlinedButton(
                    onClick = { viewModel.enablePickMode() },
                    modifier = Modifier.weight(1f),
                ) {
                    Text(stringResource(R.string.visited_places_pick_on_map))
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
