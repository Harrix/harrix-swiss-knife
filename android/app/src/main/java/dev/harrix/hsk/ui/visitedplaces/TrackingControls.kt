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
import androidx.compose.ui.unit.dp
import androidx.core.content.ContextCompat
import androidx.lifecycle.compose.LifecycleResumeEffect
import dev.harrix.hsk.R
import dev.harrix.hsk.visitedplaces.TrackingAccess
import dev.harrix.hsk.visitedplaces.TrackingState
import dev.harrix.hsk.visitedplaces.VisitedPlacesLocationService
import dev.harrix.hsk.visitedplaces.trackingAccess

@Composable
internal fun TrackingControls(
    requested: Boolean,
    state: TrackingState,
    onTrackingChange: (Boolean) -> Unit,
    takeNotificationPrompt: () -> Boolean,
    modifier: Modifier = Modifier,
) {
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
    // Existing installs can already have tracking enabled but no notification permission.
    // Ask once in the visible UI; denial does not stop a foreground location service.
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
    fun openAppSettings() {
        context.startActivity(Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.fromParts("package", context.packageName, null)))
    }
    Column(modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 6.dp)) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Column(Modifier.weight(1f)) {
                Text(stringResource(R.string.visited_places_tracking), style = MaterialTheme.typography.titleMedium)
                Text(
                    stringResource(trackingStatus(requested, state, permissions.location)),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
            Switch(
                checked = requested,
                onCheckedChange = { enable ->
                    if (enable && !permissions.location.precise) {
                        location.launch(arrayOf(Manifest.permission.ACCESS_FINE_LOCATION, Manifest.permission.ACCESS_COARSE_LOCATION))
                    } else {
                        deniedLocation = false
                        onTrackingChange(enable)
                    }
                },
            )
        }
        if (!permissions.location.precise && (requested || deniedLocation)) {
            PermissionHint(R.string.visited_places_tracking_location_access, ::openAppSettings)
        } else if (requested) {
            if (state == TrackingState.Unavailable || state == TrackingState.Stopped) {
                TextButton(onClick = {
                    if (permissions.location.locationEnabled) {
                        onTrackingChange(true)
                    } else {
                        context.startActivity(Intent(Settings.ACTION_LOCATION_SOURCE_SETTINGS))
                    }
                }) {
                    Text(stringResource(R.string.visited_places_tracking_retry))
                }
            }
            if (!permissions.notifications) {
                PermissionHint(R.string.visited_places_tracking_notifications_off) {
                    context.startActivity(
                        Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS).putExtra(Settings.EXTRA_APP_PACKAGE, context.packageName),
                    )
                }
            }
            if (!permissions.location.background) {
                PermissionHint(R.string.visited_places_tracking_background_hint) {
                    if (Build.VERSION.SDK_INT == Build.VERSION_CODES.Q) {
                        background.launch(Manifest.permission.ACCESS_BACKGROUND_LOCATION)
                    } else {
                        openAppSettings()
                    }
                }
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

private fun trackingStatus(requested: Boolean, state: TrackingState, location: TrackingAccess): Int = when {
    !requested -> R.string.visited_places_tracking_off

    !location.precise || !location.locationEnabled -> R.string.visited_places_tracking_unavailable

    else -> when (state) {
        TrackingState.Stopped, TrackingState.Unavailable -> R.string.visited_places_tracking_unavailable
        TrackingState.Starting -> R.string.visited_places_tracking_starting
        TrackingState.WaitingForFix -> R.string.visited_places_tracking_waiting
        TrackingState.Recording -> R.string.visited_places_tracking_recording
    }
}

private data class TrackingPermissions(val location: TrackingAccess, val notifications: Boolean)

private fun Context.granted(permission: String) = ContextCompat.checkSelfPermission(this, permission) == PackageManager.PERMISSION_GRANTED

private fun trackingPermissions(context: Context): TrackingPermissions {
    val manager = context.getSystemService(NotificationManager::class.java)
    return TrackingPermissions(
        location = context.trackingAccess(),
        notifications = manager.areNotificationsEnabled() &&
            manager.getNotificationChannel(VisitedPlacesLocationService.CHANNEL_ID)?.importance != NotificationManager.IMPORTANCE_NONE,
    )
}
