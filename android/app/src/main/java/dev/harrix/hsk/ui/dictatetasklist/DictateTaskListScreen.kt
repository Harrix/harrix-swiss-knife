package dev.harrix.hsk.ui.dictatetasklist

import android.Manifest
import android.content.pm.PackageManager
import android.widget.Toast
import androidx.activity.compose.BackHandler
import androidx.activity.compose.LocalActivity
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsPressedAsState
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
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.platform.LocalClipboardManager
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.core.content.ContextCompat
import androidx.lifecycle.ViewModelStoreOwner
import androidx.lifecycle.viewmodel.compose.viewModel
import dev.harrix.hsk.R
import dev.harrix.hsk.speechtotext.AudioRecorder
import dev.harrix.hsk.speechtotext.WaveformBucket
import dev.harrix.hsk.ui.HubUtilityIcons
import dev.harrix.hsk.ui.UtilityTopBarTitle
import dev.harrix.hsk.ui.icons.LucideIcons
import dev.harrix.hsk.ui.theme.HskTopAppBarHeight
import dev.harrix.hsk.ui.theme.hskScaffoldContainerColor
import dev.harrix.hsk.ui.theme.hskScaffoldContentWindowInsets
import dev.harrix.hsk.ui.theme.hskTopAppBarColors
import dev.harrix.hsk.ui.theme.hskTopAppBarWindowInsets

private val RecordButtonRed = Color(0xFFE53935)
private val RecordButtonRedPressed = Color(0xFFC62828)
private val RecordButtonRedDisabled = Color(0xFFEF9A9A)
private val RecordButtonSize = 56.dp
private val WaveformFill = Color(0xC84CAF50)

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun DictateTaskListScreen(
    onClose: () -> Unit,
    modifier: Modifier = Modifier,
    viewModel: DictateTaskListViewModel =
        viewModel(
            viewModelStoreOwner =
            checkNotNull(LocalActivity.current as? ViewModelStoreOwner) {
                "DictateTaskListScreen requires an Activity ViewModelStoreOwner"
            },
        ),
) {
    val context = LocalContext.current
    val clipboard = LocalClipboardManager.current
    val phase by viewModel.phase
    val busy by viewModel.busy
    val errorMessage by viewModel.errorMessage
    val infoMessage by viewModel.infoMessage
    val recordingDurationSeconds by viewModel.recordingDurationSeconds
    val liveTranscript by viewModel.liveTranscript
    val tickTickProgress by viewModel.tickTickProgress
    val hasTickTickToken by viewModel.hasTickTickToken
    val recognitionAvailable by viewModel.recognitionAvailable
    val copiedMessage = stringResource(R.string.dictate_task_list_copied)
    var pendingStart by remember { mutableStateOf(false) }

    fun leaveUtility() {
        viewModel.onNavigateAway()
        onClose()
    }

    val permissionLauncher =
        rememberLauncherForActivityResult(
            ActivityResultContracts.RequestPermission(),
        ) { granted ->
            val shouldStart = pendingStart
            pendingStart = false
            if (granted && shouldStart) {
                viewModel.startRecording()
            } else if (!granted) {
                viewModel.errorMessage.value =
                    context.getString(R.string.dictate_task_list_permission_denied)
            }
        }

    fun startOrRequestMic() {
        val granted =
            ContextCompat.checkSelfPermission(
                context,
                Manifest.permission.RECORD_AUDIO,
            ) == PackageManager.PERMISSION_GRANTED
        if (granted) {
            viewModel.startRecording()
        } else {
            pendingStart = true
            permissionLauncher.launch(Manifest.permission.RECORD_AUDIO)
        }
    }

    BackHandler { leaveUtility() }

    LaunchedEffect(infoMessage) {
        val message = infoMessage ?: return@LaunchedEffect
        Toast.makeText(context, message, Toast.LENGTH_SHORT).show()
        viewModel.clearInfo()
    }

    Scaffold(
        modifier = modifier.fillMaxSize(),
        containerColor = hskScaffoldContainerColor(),
        contentWindowInsets = hskScaffoldContentWindowInsets(),
        topBar = {
            TopAppBar(
                title = {
                    UtilityTopBarTitle(
                        icon = HubUtilityIcons.DictateTaskList,
                        title = stringResource(R.string.dictate_task_list_title),
                    )
                },
                colors = hskTopAppBarColors(),
                windowInsets = hskTopAppBarWindowInsets(),
                expandedHeight = HskTopAppBarHeight,
                navigationIcon = {
                    IconButton(onClick = { leaveUtility() }) {
                        Icon(
                            imageVector = LucideIcons.Close,
                            contentDescription = stringResource(R.string.dictate_task_list_close),
                        )
                    }
                },
            )
        },
    ) { innerPadding ->
        Column(
            modifier =
            Modifier
                .padding(innerPadding)
                .fillMaxSize()
                .padding(horizontal = 16.dp, vertical = 12.dp),
        ) {
            if (!recognitionAvailable) {
                Text(
                    text = stringResource(R.string.dictate_task_list_unavailable),
                    style = MaterialTheme.typography.bodyMedium,
                    color = MaterialTheme.colorScheme.error,
                    modifier = Modifier.fillMaxWidth(),
                )
                Spacer(modifier = Modifier.height(12.dp))
            }
            if (!hasTickTickToken) {
                Text(
                    text = stringResource(R.string.dictate_task_list_missing_token),
                    style = MaterialTheme.typography.bodyMedium,
                    color = MaterialTheme.colorScheme.error,
                    modifier = Modifier.fillMaxWidth(),
                )
                Spacer(modifier = Modifier.height(12.dp))
            }

            Column(
                modifier =
                Modifier
                    .weight(1f)
                    .fillMaxWidth()
                    .verticalScroll(rememberScrollState()),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                when (phase) {
                    DictatePhase.Idle -> {
                        Text(
                            text = stringResource(R.string.dictate_task_list_idle_message),
                            style = MaterialTheme.typography.bodyMedium,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                    }

                    DictatePhase.Recognizing -> {
                        Column(
                            modifier = Modifier.fillMaxWidth().padding(vertical = 24.dp),
                            horizontalAlignment = Alignment.CenterHorizontally,
                        ) {
                            CircularProgressIndicator()
                            Spacer(modifier = Modifier.height(12.dp))
                            Text(
                                text = stringResource(R.string.dictate_task_list_recognizing),
                                style = MaterialTheme.typography.bodyMedium,
                            )
                        }
                    }

                    DictatePhase.Recording -> {
                        if (liveTranscript.isNotBlank()) {
                            Text(
                                text = liveTranscript,
                                style = MaterialTheme.typography.bodyMedium,
                            )
                        }
                    }

                    DictatePhase.Result -> {
                        viewModel.tasks.forEach { item ->
                            DictatedTaskRow(
                                item = item,
                                enabled = !busy,
                                onTextChange = { viewModel.updateTask(item.id, it) },
                                onDelete = { viewModel.deleteTask(item.id) },
                            )
                        }
                    }
                }
            }

            Spacer(modifier = Modifier.height(12.dp))
            DictateComposerBar(
                phase = phase,
                busy = busy,
                recognitionAvailable = recognitionAvailable,
                buckets = viewModel.waveformBuckets,
                durationLabel = AudioRecorder.formatDuration(recordingDurationSeconds),
                tickTickProgress = tickTickProgress,
                canSendTickTick = hasTickTickToken && viewModel.tasks.any { it.text.isNotBlank() },
                onStart = { startOrRequestMic() },
                onStop = { viewModel.stopRecording() },
                onCancelRecording = { viewModel.cancelRecording() },
                onCopy = {
                    val payload = viewModel.taskListText()
                    if (payload.isNotEmpty()) {
                        clipboard.setText(AnnotatedString(payload))
                        Toast.makeText(context, copiedMessage, Toast.LENGTH_SHORT).show()
                    }
                },
                onAddAll = { viewModel.addAllToTickTick() },
                onRecordNew = {
                    val granted =
                        ContextCompat.checkSelfPermission(
                            context,
                            Manifest.permission.RECORD_AUDIO,
                        ) == PackageManager.PERMISSION_GRANTED
                    if (granted) {
                        viewModel.recordNew()
                    } else {
                        pendingStart = true
                        permissionLauncher.launch(Manifest.permission.RECORD_AUDIO)
                    }
                },
            )
        }
    }

    errorMessage?.let { message ->
        AlertDialog(
            onDismissRequest = { viewModel.clearError() },
            title = { Text(stringResource(R.string.dictate_task_list_error_title)) },
            text = { Text(message) },
            confirmButton = {
                TextButton(onClick = { viewModel.clearError() }) {
                    Text(stringResource(R.string.dictate_task_list_error_ok))
                }
            },
        )
    }
}

@Composable
private fun DictatedTaskRow(
    item: DictatedTaskItem,
    enabled: Boolean,
    onTextChange: (String) -> Unit,
    onDelete: () -> Unit,
) {
    Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
        if (!item.warning.isNullOrBlank()) {
            Text(
                text = item.warning,
                style = MaterialTheme.typography.labelSmall,
                color = MaterialTheme.colorScheme.error,
            )
        }
        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(4.dp),
        ) {
            OutlinedTextField(
                value = item.text,
                onValueChange = onTextChange,
                enabled = enabled,
                modifier = Modifier.weight(1f),
                textStyle = MaterialTheme.typography.bodyMedium,
                label = { Text(stringResource(R.string.dictate_task_list_task_label)) },
            )
            IconButton(onClick = onDelete, enabled = enabled) {
                Icon(
                    imageVector = LucideIcons.Delete,
                    contentDescription = stringResource(R.string.dictate_task_list_delete_task),
                )
            }
        }
    }
}

@Composable
private fun DictateComposerBar(
    phase: DictatePhase,
    busy: Boolean,
    recognitionAvailable: Boolean,
    buckets: List<WaveformBucket>,
    durationLabel: String,
    tickTickProgress: String?,
    canSendTickTick: Boolean,
    onStart: () -> Unit,
    onStop: () -> Unit,
    onCancelRecording: () -> Unit,
    onCopy: () -> Unit,
    onAddAll: () -> Unit,
    onRecordNew: () -> Unit,
) {
    Surface(
        modifier = Modifier.fillMaxWidth(),
        shape = RoundedCornerShape(16.dp),
        tonalElevation = 2.dp,
    ) {
        Column(
            modifier =
            Modifier
                .fillMaxWidth()
                .padding(12.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            when (phase) {
                DictatePhase.Idle -> {
                    Column(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalAlignment = Alignment.CenterHorizontally,
                        verticalArrangement = Arrangement.spacedBy(12.dp),
                    ) {
                        DictateRecordStartButton(
                            enabled = recognitionAvailable && !busy,
                            onClick = onStart,
                        )
                        Text(
                            text = stringResource(R.string.dictate_task_list_start_recording),
                            style = MaterialTheme.typography.bodySmall,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                            textAlign = TextAlign.Center,
                        )
                    }
                }

                DictatePhase.Recording -> {
                    Text(
                        text = stringResource(R.string.dictate_task_list_recording),
                        style = MaterialTheme.typography.titleSmall,
                        color = MaterialTheme.colorScheme.error,
                    )
                    Text(
                        text = durationLabel,
                        style = MaterialTheme.typography.headlineSmall,
                    )
                    DictateWaveform(
                        buckets = buckets,
                        modifier =
                        Modifier
                            .fillMaxWidth()
                            .height(72.dp),
                    )
                    Button(
                        onClick = onStop,
                        enabled = !busy,
                        modifier = Modifier.fillMaxWidth(),
                    ) {
                        Icon(
                            imageVector = LucideIcons.Stop,
                            contentDescription = null,
                            modifier = Modifier.size(20.dp),
                        )
                        Spacer(modifier = Modifier.size(8.dp))
                        Text(stringResource(R.string.dictate_task_list_stop))
                    }
                    OutlinedButton(
                        onClick = onCancelRecording,
                        enabled = !busy,
                        modifier = Modifier.fillMaxWidth(),
                    ) {
                        Text(stringResource(R.string.dictate_task_list_cancel_recording))
                    }
                }

                DictatePhase.Recognizing -> {
                    Text(
                        text = stringResource(R.string.dictate_task_list_recognizing),
                        style = MaterialTheme.typography.bodyMedium,
                    )
                }

                DictatePhase.Result -> {
                    if (!tickTickProgress.isNullOrBlank()) {
                        Text(
                            text = tickTickProgress,
                            style = MaterialTheme.typography.bodySmall,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                    }
                    Button(
                        onClick = onAddAll,
                        enabled = canSendTickTick && !busy,
                        modifier = Modifier.fillMaxWidth(),
                    ) {
                        Icon(
                            imageVector = LucideIcons.TaskAlt,
                            contentDescription = null,
                            modifier = Modifier.size(18.dp),
                        )
                        Spacer(modifier = Modifier.size(6.dp))
                        Text(stringResource(R.string.dictate_task_list_add_all_ticktick))
                    }
                    OutlinedButton(
                        onClick = onCopy,
                        enabled = !busy,
                        modifier = Modifier.fillMaxWidth(),
                    ) {
                        Icon(
                            imageVector = LucideIcons.ContentCopy,
                            contentDescription = null,
                            modifier = Modifier.size(18.dp),
                        )
                        Spacer(modifier = Modifier.size(6.dp))
                        Text(stringResource(R.string.dictate_task_list_copy))
                    }
                    OutlinedButton(
                        onClick = onRecordNew,
                        enabled = !busy,
                        modifier = Modifier.fillMaxWidth(),
                    ) {
                        Icon(
                            imageVector = LucideIcons.Mic,
                            contentDescription = null,
                            modifier = Modifier.size(18.dp),
                        )
                        Spacer(modifier = Modifier.size(6.dp))
                        Text(stringResource(R.string.dictate_task_list_record_new))
                    }
                }
            }
        }
    }
}

@Composable
private fun DictateRecordStartButton(
    enabled: Boolean,
    onClick: () -> Unit,
) {
    val interactionSource = remember { MutableInteractionSource() }
    val pressed by interactionSource.collectIsPressedAsState()
    val red =
        when {
            !enabled -> RecordButtonRedDisabled
            pressed -> RecordButtonRedPressed
            else -> RecordButtonRed
        }
    val label = stringResource(R.string.dictate_task_list_start_recording)
    Box(
        modifier =
        Modifier
            .size(RecordButtonSize)
            .clickable(
                enabled = enabled,
                interactionSource = interactionSource,
                indication = null,
                role = Role.Button,
                onClickLabel = label,
                onClick = onClick,
            ),
        contentAlignment = Alignment.Center,
    ) {
        Canvas(modifier = Modifier.fillMaxSize()) {
            val center = Offset(size.width / 2f, size.height / 2f)
            val scale = size.minDimension / 56f
            drawCircle(
                color = red,
                radius = 23f * scale,
                center = center,
                style = Stroke(width = 2.5f * scale),
            )
            drawCircle(
                color = red,
                radius = 16f * scale,
                center = center,
            )
        }
    }
}

@Composable
private fun DictateWaveform(
    buckets: List<WaveformBucket>,
    modifier: Modifier = Modifier,
) {
    Canvas(modifier = modifier) {
        if (buckets.isEmpty()) {
            return@Canvas
        }
        val midY = size.height / 2f
        val step = size.width / buckets.size.coerceAtLeast(1)
        buckets.forEachIndexed { index, bucket ->
            val x = step * index + step / 2f
            drawLine(
                color = WaveformFill,
                start = Offset(x, midY + bucket.peakNeg * midY),
                end = Offset(x, midY - bucket.peakPos * midY),
                strokeWidth = (step * 0.6f).coerceAtLeast(2f),
                cap = StrokeCap.Round,
            )
        }
    }
}
