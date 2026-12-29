package dev.harrix.hsk.ui.visitedplaces

import android.Manifest
import android.app.NotificationManager
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import android.provider.Settings
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.core.content.ContextCompat
import androidx.lifecycle.compose.LifecycleResumeEffect
import dev.harrix.hsk.R
import dev.harrix.hsk.visitedplaces.TrackingAccess
import dev.harrix.hsk.visitedplaces.TrackingState
import dev.harrix.hsk.visitedplaces.VisitedPlacesLocationService
import dev.harrix.hsk.visitedplaces.trackingAccess

/** Permission launchers and one-shot prompts; keep composed while the screen is visible. */
@Composable
internal fun rememberTrackingController(
    requested: Boolean,
    onTrackingChange: (Boolean) -> Unit,
    takeNotificationPrompt: () -> Boolean,
): TrackingController {
    val context = LocalContext.current
    var permissions by remember { mutableStateOf(trackingPermissions(context)) }
    var deniedLocation by rememberSaveable { mutableStateOf(false) }
    LifecycleResumeEffect(context) {
        permissions = trackingPermissions(context)
        onPauseOrDispose { }
    }

    val notifications = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) {
        permissions = trackingPermissions(context)
    }
    LaunchedEffect(requested, permissions, takeNotificationPrompt) {
        if (!requested || !permissions.location.precise) return@LaunchedEffect
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU &&
            !context.granted(Manifest.permission.POST_NOTIFICATIONS) && takeNotificationPrompt()
        ) {
            notifications.launch(Manifest.permission.POST_NOTIFICATIONS)
        }
    }
    val location = rememberLauncherForActivityResult(ActivityResultContracts.RequestMultiplePermissions()) {
        permissions = trackingPermissions(context)
        deniedLocation = !permissions.location.precise
        if (permissions.location.precise) onTrackingChange(true)
    }
    val background = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) {
        permissions = trackingPermissions(context)
    }

    return TrackingController(
        permissions = permissions,
        deniedLocation = deniedLocation,
        requestLocation = {
            location.launch(
                arrayOf(
                    Manifest.permission.ACCESS_FINE_LOCATION,
                    Manifest.permission.ACCESS_COARSE_LOCATION,
                ),
            )
        },
        requestBackground = {
            if (Build.VERSION.SDK_INT == Build.VERSION_CODES.Q) {
                background.launch(Manifest.permission.ACCESS_BACKGROUND_LOCATION)
            } else {
                context.openAppSettings()
            }
        },
        openAppSettings = context::openAppSettings,
        openLocationSettings = {
            context.startActivity(Intent(Settings.ACTION_LOCATION_SOURCE_SETTINGS))
        },
        openNotificationSettings = {
            context.startActivity(
                Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS).putExtra(
                    Settings.EXTRA_APP_PACKAGE,
                    context.packageName,
                ),
            )
        },
        clearDeniedLocation = { deniedLocation = false },
        refreshPermissions = { permissions = trackingPermissions(context) },
    )
}

internal data class TrackingController(
    val permissions: TrackingPermissions,
    val deniedLocation: Boolean,
    val requestLocation: () -> Unit,
    val requestBackground: () -> Unit,
    val openAppSettings: () -> Unit,
    val openLocationSettings: () -> Unit,
    val openNotificationSettings: () -> Unit,
    val clearDeniedLocation: () -> Unit,
    val refreshPermissions: () -> Unit,
)

@Composable
internal fun TrackingSwitch(
    requested: Boolean,
    controller: TrackingController,
    onTrackingChange: (Boolean) -> Unit,
    modifier: Modifier = Modifier,
) {
    val trackingLabel = stringResource(R.string.visited_places_tracking)
    Switch(
        checked = requested,
        onCheckedChange = { enable ->
            if (enable && !controller.permissions.location.precise) {
                controller.requestLocation()
            } else {
                controller.clearDeniedLocation()
                onTrackingChange(enable)
            }
        },
        modifier =
        modifier.semantics {
            contentDescription = trackingLabel
        },
    )
}

@Composable
internal fun TrackingDetails(
    requested: Boolean,
    state: TrackingState,
    controller: TrackingController,
    onTrackingChange: (Boolean) -> Unit,
    modifier: Modifier = Modifier,
) {
    val showStatus = requested
    val showLocationHint =
        !controller.permissions.location.precise && (requested || controller.deniedLocation)
    val showRetry =
        requested &&
            controller.permissions.location.precise &&
            (state == TrackingState.Unavailable || state == TrackingState.Stopped)
    val showNotificationsHint = requested && !controller.permissions.notifications
    val showBackgroundHint = requested && !controller.permissions.location.background
    val hasDetails =
        showStatus || showLocationHint || showRetry || showNotificationsHint || showBackgroundHint
    if (!hasDetails) {
        return
    }
    Column(modifier.fillMaxWidth().padding(horizontal = 12.dp, vertical = 2.dp)) {
        if (showStatus) {
            Text(
                text =
                stringResource(
                    shortTrackingStatus(requested, state, controller.permissions.location),
                ),
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }
        if (showLocationHint) {
            PermissionHint(R.string.visited_places_tracking_location_access, controller.openAppSettings)
        } else if (requested) {
            if (showRetry) {
                TextButton(onClick = {
                    if (controller.permissions.location.locationEnabled) {
                        onTrackingChange(true)
                    } else {
                        controller.openLocationSettings()
                    }
                }) {
                    Text(stringResource(R.string.visited_places_tracking_retry))
                }
            }
            if (showNotificationsHint) {
                PermissionHint(
                    R.string.visited_places_tracking_notifications_off,
                    controller.openNotificationSettings,
                )
            }
            if (showBackgroundHint) {
                PermissionHint(
                    R.string.visited_places_tracking_background_hint,
                    controller.requestBackground,
                )
            }
        }
    }
}

@Composable
private fun PermissionHint(label: Int, onAllow: () -> Unit) {
    Row(verticalAlignment = Alignment.CenterVertically) {
        Text(stringResource(label), Modifier.weight(1f), style = MaterialTheme.typography.bodySmall)
        TextButton(onClick = onAllow) { Text(stringResource(R.string.visited_places_tracking_allow)) }
    }
}

internal fun shortTrackingStatus(
    requested: Boolean,
    state: TrackingState,
    location: TrackingAccess,
): Int = when {
    !requested -> R.string.visited_places_status_off

    !location.precise || !location.locationEnabled -> R.string.visited_places_status_paused

    else -> when (state) {
        TrackingState.Stopped, TrackingState.Unavailable -> R.string.visited_places_status_paused
        TrackingState.Starting -> R.string.visited_places_status_starting
        TrackingState.WaitingForFix -> R.string.visited_places_status_waiting
        TrackingState.Recording -> R.string.visited_places_status_recording
    }
}

internal data class TrackingPermissions(val location: TrackingAccess, val notifications: Boolean)

private fun Context.granted(permission: String) = ContextCompat.checkSelfPermission(this, permission) == PackageManager.PERMISSION_GRANTED

private fun Context.openAppSettings() {
    startActivity(
        Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.fromParts("package", packageName, null)),
    )
}

private fun trackingPermissions(context: Context): TrackingPermissions {
    val manager = context.getSystemService(NotificationManager::class.java)
    return TrackingPermissions(
        location = context.trackingAccess(),
        notifications = manager.areNotificationsEnabled() &&
            manager.getNotificationChannel(VisitedPlacesLocationService.CHANNEL_ID)?.importance !=
            NotificationManager.IMPORTANCE_NONE,
    )
}
