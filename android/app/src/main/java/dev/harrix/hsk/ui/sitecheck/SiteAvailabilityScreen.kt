package dev.harrix.hsk.ui.sitecheck

import android.content.ActivityNotFoundException
import android.content.Intent
import android.net.Uri
import android.widget.Toast
import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalClipboardManager
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.lifecycle.viewmodel.compose.viewModel
import dev.harrix.hsk.R
import dev.harrix.hsk.sitecheck.SiteBlockingReport
import dev.harrix.hsk.speechtotext.TickTickShare
import dev.harrix.hsk.ui.HubUtilityIcons
import dev.harrix.hsk.ui.UtilityTopBarTitle
import dev.harrix.hsk.ui.adaptiveContentWidth
import dev.harrix.hsk.ui.icons.LucideIcons
import dev.harrix.hsk.ui.theme.HskTopAppBarHeight
import dev.harrix.hsk.ui.theme.hskScaffoldContainerColor
import dev.harrix.hsk.ui.theme.hskScaffoldContentWindowInsets
import dev.harrix.hsk.ui.theme.hskTopAppBarColors
import dev.harrix.hsk.ui.theme.hskTopAppBarWindowInsets
import java.text.DateFormat
import java.util.Date

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun SiteAvailabilityScreen(
    onClose: () -> Unit,
    modifier: Modifier = Modifier,
    viewModel: SiteAvailabilityViewModel = viewModel(),
) {
    val context = LocalContext.current
    val clipboard = LocalClipboardManager.current
    val uiState = viewModel.uiState
    val checking = uiState is SiteAvailabilityUiState.Loading
    val copiedMessage = stringResource(R.string.site_availability_copied)
    val tickTickUnavailableMessage = stringResource(R.string.speech_to_text_ticktick_unavailable)

    BackHandler(onBack = onClose)

    Scaffold(
        modifier = modifier.fillMaxSize(),
        containerColor = hskScaffoldContainerColor(),
        contentWindowInsets = hskScaffoldContentWindowInsets(),
        topBar = {
            TopAppBar(
                windowInsets = hskTopAppBarWindowInsets(),
                colors = hskTopAppBarColors(),
                title = {
                    UtilityTopBarTitle(
                        icon = HubUtilityIcons.SiteAvailability,
                        title = stringResource(R.string.site_availability_title),
                    )
                },
                navigationIcon = {
                    IconButton(onClick = onClose) {
                        Icon(
                            imageVector = LucideIcons.ArrowBack,
                            contentDescription = stringResource(R.string.about_back),
                        )
                    }
                },
                actions = {
                    IconButton(
                        onClick = { viewModel.refresh() },
                        enabled = !checking,
                    ) {
                        Icon(
                            imageVector = LucideIcons.Refresh,
                            contentDescription = stringResource(R.string.site_availability_refresh),
                        )
                    }
                },
                expandedHeight = HskTopAppBarHeight,
            )
        },
    ) { padding ->
        Column(
            modifier =
            Modifier
                .fillMaxSize()
                .padding(padding)
                .adaptiveContentWidth()
                .verticalScroll(rememberScrollState())
                .padding(horizontal = 16.dp, vertical = 12.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            OutlinedTextField(
                value = viewModel.url,
                onValueChange = viewModel::updateUrl,
                modifier = Modifier.fillMaxWidth(),
                label = { Text(stringResource(R.string.site_availability_url_label)) },
                singleLine = true,
                enabled = !checking,
            )
            Button(
                onClick = { viewModel.refresh() },
                enabled = !checking,
                modifier = Modifier.fillMaxWidth(),
            ) {
                Text(stringResource(R.string.site_availability_check))
            }

            when (val state = uiState) {
                is SiteAvailabilityUiState.Loading -> {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.Center,
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        CircularProgressIndicator()
                    }
                    Text(
                        text = stringResource(R.string.site_availability_checking),
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }

                is SiteAvailabilityUiState.Ready -> {
                    ResultContent(
                        result = state.result,
                        onOpen = {
                            val intent = Intent(Intent.ACTION_VIEW, Uri.parse(state.result.url))
                            context.startActivity(intent)
                        },
                        onCopy = {
                            clipboard.setText(AnnotatedString(state.result.reportText))
                            Toast.makeText(context, copiedMessage, Toast.LENGTH_SHORT).show()
                        },
                        onSendToTickTick = {
                            val parts = TickTickShare.partsFor(state.result.reportText)
                            try {
                                context.startActivity(
                                    TickTickShare.shareIntent(parts.title, parts.content),
                                )
                            } catch (_: ActivityNotFoundException) {
                                Toast
                                    .makeText(
                                        context,
                                        tickTickUnavailableMessage,
                                        Toast.LENGTH_SHORT,
                                    ).show()
                            }
                        },
                    )
                }
            }
        }
    }
}

@Composable
private fun ResultContent(
    result: SiteBlockingReport,
    onOpen: () -> Unit,
    onCopy: () -> Unit,
    onSendToTickTick: () -> Unit,
) {
    val statusColor =
        if (result.reachable) {
            MaterialTheme.colorScheme.primary
        } else {
            MaterialTheme.colorScheme.error
        }
    val statusText =
        if (result.reachable) {
            stringResource(R.string.site_availability_reachable)
        } else {
            stringResource(R.string.site_availability_unreachable)
        }
    val checkedAt =
        DateFormat.getDateTimeInstance(DateFormat.MEDIUM, DateFormat.MEDIUM).format(Date(result.checkedAtMs))

    Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
        Row(
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Icon(
                imageVector = if (result.reachable) LucideIcons.CheckCircle else LucideIcons.Close,
                contentDescription = null,
                tint = statusColor,
            )
            Text(
                text = statusText,
                style = MaterialTheme.typography.titleMedium,
                fontWeight = FontWeight.SemiBold,
                color = statusColor,
            )
        }
        Text(
            text = stringResource(R.string.site_availability_level, result.level),
            style = MaterialTheme.typography.titleSmall,
            fontWeight = FontWeight.Medium,
        )
        Text(
            text = result.summary,
            style = MaterialTheme.typography.bodyMedium,
        )
        Text(
            text = stringResource(R.string.site_availability_checked_at, checkedAt),
            style = MaterialTheme.typography.bodySmall,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )
        if (result.dnsAddresses.isNotEmpty()) {
            Text(
                text =
                stringResource(
                    R.string.site_availability_dns,
                    result.dnsAddresses.joinToString(),
                ),
                style = MaterialTheme.typography.bodyMedium,
            )
        }
        result.httpStatus?.let { code ->
            Text(
                text = stringResource(R.string.site_availability_http_status, code),
                style = MaterialTheme.typography.bodyMedium,
            )
        }
        result.latencyMs?.let { ms ->
            Text(
                text = stringResource(R.string.site_availability_latency, ms),
                style = MaterialTheme.typography.bodyMedium,
            )
        }
        Text(
            text = stringResource(R.string.site_availability_report_title),
            style = MaterialTheme.typography.titleSmall,
            fontWeight = FontWeight.Medium,
        )
        Text(
            text = result.reportText,
            style = MaterialTheme.typography.bodySmall,
            fontFamily = FontFamily.Monospace,
        )
        OutlinedButton(
            onClick = onCopy,
            modifier = Modifier.fillMaxWidth(),
        ) {
            Icon(
                imageVector = LucideIcons.ContentCopy,
                contentDescription = null,
                modifier = Modifier.size(18.dp),
            )
            Spacer(modifier = Modifier.width(6.dp))
            Text(stringResource(R.string.site_availability_copy))
        }
        OutlinedButton(
            onClick = onSendToTickTick,
            modifier = Modifier.fillMaxWidth(),
        ) {
            Icon(
                imageVector = LucideIcons.Share,
                contentDescription = null,
                modifier = Modifier.size(18.dp),
            )
            Spacer(modifier = Modifier.width(6.dp))
            Text(stringResource(R.string.speech_to_text_send_to_ticktick))
        }
        OutlinedButton(
            onClick = onOpen,
            modifier = Modifier.fillMaxWidth(),
        ) {
            Text(stringResource(R.string.site_availability_open))
        }
    }
}
