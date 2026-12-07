package dev.harrix.hsk.ui.dropboxsync

import android.net.Uri
import android.provider.DocumentsContract
import android.text.format.DateUtils
import android.text.format.Formatter
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.material3.Button
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedCard
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import dev.harrix.hsk.R
import dev.harrix.hsk.dropboxsync.FolderPair
import dev.harrix.hsk.dropboxsync.StorageType
import dev.harrix.hsk.dropboxsync.SyncLogRow
import dev.harrix.hsk.dropboxsync.SyncMode
import dev.harrix.hsk.dropboxsync.SyncPhase
import dev.harrix.hsk.dropboxsync.SyncProgress
import dev.harrix.hsk.dropboxsync.SyncRunStatus
import dev.harrix.hsk.ui.icons.LucideIcons

@Composable
internal fun FolderPairCard(
    pair: FolderPair,
    progress: SyncProgress?,
    lastRun: SyncLogRow?,
    onSync: () -> Unit,
    modifier: Modifier = Modifier,
    menu: @Composable () -> Unit,
) {
    val colors = MaterialTheme.colorScheme
    OutlinedCard(
        modifier = modifier.fillMaxWidth(),
        shape = MaterialTheme.shapes.medium,
        border = BorderStroke(1.dp, colors.outlineVariant),
    ) {
        Column(Modifier.fillMaxWidth().padding(16.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Column(Modifier.weight(1f)) {
                    Text(pair.name, style = MaterialTheme.typography.titleLarge)
                    Text(
                        stringResource(
                            when (pair.mode) {
                                SyncMode.DownloadMirror -> R.string.dropbox_sync_route_mirror
                                SyncMode.TwoWay -> R.string.dropbox_sync_route_two_way
                            },
                        ),
                        style = MaterialTheme.typography.labelMedium,
                        color = colors.onSurfaceVariant,
                    )
                }
                menu()
            }
            FolderEndpoint(
                LucideIcons.Cloud,
                stringResource(R.string.dropbox_sync_remote_folder),
                pair.remotePath.ifBlank { "/" },
            )
            val localSize = pair.localSizeBytes?.let { Formatter.formatShortFileSize(LocalContext.current, it) }
            FolderEndpoint(
                LucideIcons.Smartphone,
                listOfNotNull(stringResource(R.string.dropbox_sync_device), localSize).joinToString(" · "),
                pair.displayLocalPath(),
            )
            HorizontalDivider(color = colors.outlineVariant)
            Text(
                lastRunLabel(pair, lastRun),
                style = MaterialTheme.typography.bodySmall,
                color = if (pair.lastStatus == SyncRunStatus.Error) colors.error else colors.onSurfaceVariant,
            )
            if (progress != null) {
                PairProgress(progress)
            } else {
                Button(onClick = onSync, modifier = Modifier.align(Alignment.End)) {
                    Icon(LucideIcons.Refresh, contentDescription = null, modifier = Modifier.size(18.dp))
                    Spacer(Modifier.width(8.dp))
                    Text(stringResource(R.string.dropbox_sync_sync_pair))
                }
            }
        }
    }
}

private fun FolderPair.displayLocalPath(): String {
    if (storageType != StorageType.Saf) return localPathOrUri
    val uri = Uri.parse(localPathOrUri)
    return if (DocumentsContract.isTreeUri(uri)) DocumentsContract.getTreeDocumentId(uri) else localPathOrUri
}

@Composable
private fun FolderEndpoint(icon: ImageVector, label: String, path: String) {
    Row(horizontalArrangement = Arrangement.spacedBy(10.dp), verticalAlignment = Alignment.CenterVertically) {
        Icon(
            icon,
            contentDescription = null,
            modifier = Modifier.size(20.dp),
            tint = MaterialTheme.colorScheme.onSurfaceVariant,
        )
        Column {
            Text(label, style = MaterialTheme.typography.labelMedium, color = MaterialTheme.colorScheme.onSurfaceVariant)
            Text(path, style = MaterialTheme.typography.bodyMedium)
        }
    }
}

@Composable
private fun PairProgress(progress: SyncProgress) {
    val label = when (progress.phase) {
        SyncPhase.Listing -> stringResource(R.string.dropbox_sync_listing)

        SyncPhase.Comparing -> stringResource(R.string.dropbox_sync_comparing)

        SyncPhase.Transferring -> progress.currentPath?.let {
            stringResource(R.string.dropbox_sync_progress_transfer, progress.processedFiles + 1, progress.totalFiles, it)
        } ?: stringResource(R.string.dropbox_sync_syncing_pair, progress.pairName)

        SyncPhase.WaitingConfirmation -> stringResource(R.string.dropbox_sync_needs_confirmation_title)

        SyncPhase.Finishing -> stringResource(R.string.dropbox_sync_complete)
    }
    Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
        Text(label, style = MaterialTheme.typography.bodySmall, maxLines = 2, overflow = TextOverflow.Ellipsis)
        if (progress.phase == SyncPhase.Transferring && progress.totalFiles > 0) {
            LinearProgressIndicator(
                progress = { progress.processedFiles.toFloat() / progress.totalFiles },
                modifier = Modifier.fillMaxWidth(),
            )
        } else {
            LinearProgressIndicator(modifier = Modifier.fillMaxWidth())
        }
    }
}

@Composable
private fun lastRunLabel(pair: FolderPair, lastRun: SyncLogRow?): String {
    val time = pair.lastSyncAtMs ?: return stringResource(R.string.dropbox_sync_never_synced)
    val date = DateUtils.getRelativeTimeSpanString(time, System.currentTimeMillis(), DateUtils.MINUTE_IN_MILLIS)
    val result = lastRun?.let { formatRunSummary(it) } ?: pair.lastStatus?.let { stringResource(it.label()) }
    return if (result == null) stringResource(R.string.dropbox_sync_last_sync, date) else "$date · $result"
}

private fun SyncRunStatus.label(): Int = when (this) {
    SyncRunStatus.Success -> R.string.dropbox_sync_complete
    SyncRunStatus.Cancelled -> R.string.speech_to_text_status_cancelled
    SyncRunStatus.Error -> R.string.dropbox_sync_failed
    SyncRunStatus.NeedsConfirmation -> R.string.dropbox_sync_needs_confirmation_title
}

@Composable
internal fun formatRunSummary(log: SyncLogRow, includeUnchanged: Boolean = false): String {
    val context = LocalContext.current
    val parts = buildList {
        fun count(label: Int, value: Int) {
            if (value > 0) add(context.getString(label, value))
        }
        if (log.status != SyncRunStatus.Success) add(context.getString(log.status.label()))
        count(R.string.dropbox_sync_downloaded, log.downloaded)
        count(R.string.dropbox_sync_uploaded, log.uploaded)
        count(R.string.dropbox_sync_deleted_local, log.deletedLocal)
        count(R.string.dropbox_sync_deleted_remote, log.deletedRemote)
        count(R.string.dropbox_sync_conflicts, log.conflicts)
        count(R.string.dropbox_sync_skipped, log.skippedByUser)
        if (includeUnchanged) count(R.string.dropbox_sync_unchanged, log.skippedIdentical)
    }
    return parts.joinToString(" · ").ifEmpty { stringResource(R.string.dropbox_sync_complete) }
}
