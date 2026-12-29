package dev.harrix.hsk.ui.speechtotext

import android.Manifest
import android.app.Activity
import android.content.ActivityNotFoundException
import android.content.Intent
import android.content.pm.PackageManager
import android.speech.RecognizerIntent
import android.widget.Toast
import androidx.activity.compose.BackHandler
import androidx.activity.compose.LocalActivity
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.animation.core.animate
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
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
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ExposedDropdownMenuBox
import androidx.compose.material3.ExposedDropdownMenuDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.MenuAnchorType
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.compositeOver
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalClipboardManager
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.core.content.ContextCompat
import androidx.lifecycle.ViewModelStoreOwner
import androidx.lifecycle.viewmodel.compose.viewModel
import dev.harrix.hsk.R
import dev.harrix.hsk.ai.AiConfig
import dev.harrix.hsk.ai.AiModelInfo
import dev.harrix.hsk.speechtotext.AudioRecorder
import dev.harrix.hsk.speechtotext.SpeechMessageStatus
import dev.harrix.hsk.speechtotext.SpeechProcessingKind
import dev.harrix.hsk.speechtotext.SpeechQueueItem
import dev.harrix.hsk.speechtotext.SpeechToTextQueueStore
import dev.harrix.hsk.speechtotext.SpeechToTextRepository
import dev.harrix.hsk.speechtotext.TickTickShare
import dev.harrix.hsk.speechtotext.WaveformBucket
import dev.harrix.hsk.ui.AutoFitText
import dev.harrix.hsk.ui.CompactBottomActionButton
import dev.harrix.hsk.ui.HskDropdownMenuItem
import dev.harrix.hsk.ui.HubUtilityIcons
import dev.harrix.hsk.ui.SimpleMarkdownText
import dev.harrix.hsk.ui.UtilityTopBarTitle
import dev.harrix.hsk.ui.icons.LucideIcons
import dev.harrix.hsk.ui.theme.HskTopAppBarHeight
import dev.harrix.hsk.ui.theme.hskScaffoldContainerColor
import dev.harrix.hsk.ui.theme.hskScaffoldContentWindowInsets
import dev.harrix.hsk.ui.theme.hskTopAppBarColors
import dev.harrix.hsk.ui.theme.hskTopAppBarWindowInsets
import kotlinx.coroutines.launch
import java.time.Instant
import java.time.ZoneId
import java.time.format.DateTimeFormatter
import java.time.format.FormatStyle
import kotlin.math.abs
import kotlin.math.roundToInt

private enum class MicAction {
    Start,
    Continue,
    Rerecord,
}

private val WaveformBg = Color(0xFF1E1E1E)
private val WaveformGrid = Color(0xFF3A3A3A)
private val WaveformCenter = Color(0xFF616161)
private val WaveformFill = Color(0xC84CAF50)
private val WaveformLiveFill = Color(0xD266BB6A)
private val WaveformOutline = Color(0xFF81C784)
private val DoneCardGreen = Color(0xFF2E7D32)
private val SlowWarningAmber = Color(0xFFFFA000)
private val RecordButtonRed = Color(0xFFE53935)
private val RecordButtonRedPressed = Color(0xFFC62828)
private val RecordButtonRedDisabled = Color(0xFFEF9A9A)
private val RecordButtonSize = 56.dp
private val SwipeDeleteRed = Color(0xFFC62828)
private const val SwipeDeleteHintFraction = 0.22f
private const val SwipeDeleteCommitFraction = 0.38f
private const val SwipeDeleteHintFadeSpan = 0.08f
private const val SwipeDeleteSettleMs = 160
private const val SwipeDeleteClickSlopPx = 12f

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun SpeechToTextScreen(
    onClose: () -> Unit,
    modifier: Modifier = Modifier,
    autoStartRecording: Boolean = false,
    onAutoStartRecordingConsume: () -> Unit = {},
    askMode: Boolean = false,
    onAskModeConsume: () -> Unit = {},
    // Survive hub navigation: screen composition is disposed, Activity store is not.
    viewModel: SpeechToTextViewModel =
        viewModel(
            viewModelStoreOwner =
            checkNotNull(LocalActivity.current as? ViewModelStoreOwner) {
                "SpeechToTextScreen requires an Activity ViewModelStoreOwner"
            },
        ),
) {
    val context = LocalContext.current
    val composerPhase by viewModel.composerPhase
    val composerBusy by viewModel.composerBusy
    var errorMessage by viewModel.errorMessage
    var infoMessage by viewModel.infoMessage
    var hasApiKey by viewModel.hasApiKey
    val localSpeechFallbackEnabled by viewModel.localSpeechFallbackEnabled
    val localFallbackItemId by viewModel.localFallbackItemId
    val recordingDurationSeconds by viewModel.recordingDurationSeconds
    val averageMsPerAudioSecond by viewModel.averageMsPerAudioSecond
    val waveformBuckets = viewModel.waveformBuckets
    val items = viewModel.items
    val clipboard = LocalClipboardManager.current
    val copiedMessage = stringResource(R.string.speech_to_text_copied)
    val shareFailedMessage = stringResource(R.string.speech_to_text_share_failed)
    val shareChooserTitle = stringResource(R.string.speech_to_text_share)
    val tickTickUnavailableMessage = stringResource(R.string.speech_to_text_ticktick_unavailable)
    val localSpeechPrompt = stringResource(R.string.speech_to_text_local_prompt)

    var pendingMicAction by remember { mutableStateOf<MicAction?>(null) }
    var saveTargetId by remember { mutableStateOf<String?>(null) }
    var selectedItemId by remember { mutableStateOf<String?>(null) }
    var askModelItemId by remember { mutableStateOf<String?>(null) }
    var pendingLocalSpeechItemId by remember { mutableStateOf<String?>(null) }
    val selectedItem = items.firstOrNull { it.id == selectedItemId }

    fun leaveUtility() {
        viewModel.onNavigateAway()
        onClose()
    }

    fun closeDetail() {
        selectedItemId = null
    }

    fun showToast(message: String) {
        Toast.makeText(context, message, Toast.LENGTH_SHORT).show()
    }

    fun shareResultText(text: String) {
        val payload = text.trim()
        if (payload.isEmpty()) {
            return
        }
        val shareIntent =
            Intent(Intent.ACTION_SEND).apply {
                type = "text/plain"
                putExtra(Intent.EXTRA_TEXT, payload)
            }
        try {
            context.startActivity(Intent.createChooser(shareIntent, shareChooserTitle))
        } catch (_: ActivityNotFoundException) {
            showToast(shareFailedMessage)
        }
    }

    fun sendResultToTickTick(
        id: String,
        text: String,
    ) {
        val payload = text.trim()
        if (payload.isEmpty()) {
            return
        }
        val parts = TickTickShare.partsFor(payload)
        try {
            context.startActivity(TickTickShare.shareIntent(parts.title, parts.content))
            viewModel.markSentToTickTick(id)
        } catch (_: ActivityNotFoundException) {
            showToast(tickTickUnavailableMessage)
        }
    }

    val permissionLauncher =
        rememberLauncherForActivityResult(
            ActivityResultContracts.RequestPermission(),
        ) { granted ->
            val action = pendingMicAction
            pendingMicAction = null
            if (granted) {
                when (action) {
                    MicAction.Continue -> viewModel.continueRecording()
                    MicAction.Rerecord -> viewModel.rerecord()
                    MicAction.Start, null -> viewModel.startRecording()
                }
            } else {
                viewModel.errorMessage.value =
                    context.getString(R.string.speech_to_text_permission_denied)
            }
        }

    val saveAudioLauncher =
        rememberLauncherForActivityResult(
            ActivityResultContracts.CreateDocument(AudioRecorder.MIME_M4A),
        ) { uri ->
            if (uri != null) {
                val id = saveTargetId
                if (id != null) {
                    viewModel.saveItemAudio(id, uri)
                } else {
                    viewModel.saveDraftAudio(uri)
                }
            }
            saveTargetId = null
        }

    val localSpeechLauncher =
        rememberLauncherForActivityResult(
            ActivityResultContracts.StartActivityForResult(),
        ) { result ->
            val id = pendingLocalSpeechItemId
            pendingLocalSpeechItemId = null
            if (id == null || result.resultCode != Activity.RESULT_OK) {
                return@rememberLauncherForActivityResult
            }
            val matches =
                result.data?.getStringArrayListExtra(RecognizerIntent.EXTRA_RESULTS).orEmpty()
            val transcript = matches.firstOrNull().orEmpty().trim()
            if (transcript.isNotEmpty()) {
                viewModel.applyDeviceTranscript(id, transcript)
            }
        }

    fun launchDeviceSpeech(itemId: String) {
        pendingLocalSpeechItemId = itemId
        viewModel.dismissLocalFallbackOffer()
        val intent =
            Intent(RecognizerIntent.ACTION_RECOGNIZE_SPEECH).apply {
                putExtra(
                    RecognizerIntent.EXTRA_LANGUAGE_MODEL,
                    RecognizerIntent.LANGUAGE_MODEL_FREE_FORM,
                )
                putExtra(RecognizerIntent.EXTRA_LANGUAGE, "ru-RU")
                putExtra(RecognizerIntent.EXTRA_PREFER_OFFLINE, true)
                putExtra(RecognizerIntent.EXTRA_PROMPT, localSpeechPrompt)
            }
        try {
            localSpeechLauncher.launch(intent)
        } catch (_: ActivityNotFoundException) {
            pendingLocalSpeechItemId = null
            viewModel.errorMessage.value =
                context.getString(R.string.speech_to_text_local_unavailable)
        }
    }

    fun startOrRequestMic(action: MicAction = MicAction.Start) {
        val granted =
            ContextCompat.checkSelfPermission(
                context,
                Manifest.permission.RECORD_AUDIO,
            ) == PackageManager.PERMISSION_GRANTED
        if (granted) {
            when (action) {
                MicAction.Continue -> viewModel.continueRecording()
                MicAction.Rerecord -> viewModel.rerecord()
                MicAction.Start -> viewModel.startRecording()
            }
        } else {
            pendingMicAction = action
            permissionLauncher.launch(Manifest.permission.RECORD_AUDIO)
        }
    }

    val onAutoStartRecordingConsumeState = rememberUpdatedState(onAutoStartRecordingConsume)
    val onAskModeConsumeState = rememberUpdatedState(onAskModeConsume)
    LaunchedEffect(askMode) {
        if (!askMode) {
            return@LaunchedEffect
        }
        viewModel.enableAskMode()
        onAskModeConsumeState.value()
    }
    LaunchedEffect(autoStartRecording) {
        if (!autoStartRecording) {
            return@LaunchedEffect
        }
        selectedItemId = null
        when (viewModel.composerPhase.value) {
            ComposerPhase.Recording -> Unit
            ComposerPhase.Recorded -> viewModel.enqueueDraftAndRecordNew()
            ComposerPhase.Idle -> startOrRequestMic()
        }
        onAutoStartRecordingConsumeState.value()
    }

    val pendingOpenItemId by viewModel.pendingOpenItemId
    LaunchedEffect(pendingOpenItemId) {
        val id = viewModel.consumePendingOpenItemId() ?: return@LaunchedEffect
        selectedItemId = id
    }

    LaunchedEffect(selectedItemId, items.size) {
        if (selectedItemId != null && items.none { it.id == selectedItemId }) {
            selectedItemId = null
        }
    }

    BackHandler {
        if (selectedItemId != null) {
            closeDetail()
        } else {
            leaveUtility()
        }
    }

    LaunchedEffect(infoMessage) {
        val message = infoMessage ?: return@LaunchedEffect
        showToast(message)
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
                        icon = HubUtilityIcons.SpeechToText,
                        title = stringResource(R.string.speech_to_text_title),
                    )
                },
                colors = hskTopAppBarColors(),
                windowInsets = hskTopAppBarWindowInsets(),
                expandedHeight = HskTopAppBarHeight,
                navigationIcon = {
                    if (selectedItem != null) {
                        IconButton(onClick = { closeDetail() }) {
                            Icon(
                                imageVector = LucideIcons.ArrowBack,
                                contentDescription = stringResource(R.string.speech_to_text_back),
                            )
                        }
                    } else {
                        IconButton(onClick = { leaveUtility() }) {
                            Icon(
                                imageVector = LucideIcons.Close,
                                contentDescription = stringResource(R.string.speech_to_text_close),
                            )
                        }
                    }
                },
            )
        },
    ) { innerPadding ->
        if (selectedItem != null) {
            SpeechMessageDetail(
                item = selectedItem,
                averageMsPerAudioSecond = averageMsPerAudioSecond,
                hasApiKey = hasApiKey,
                modifier =
                Modifier
                    .padding(innerPadding)
                    .fillMaxSize()
                    .padding(horizontal = 16.dp, vertical = 12.dp),
                onRecognize = { viewModel.recognize(selectedItem.id) },
                onCancel = { viewModel.cancelRecognition(selectedItem.id) },
                onRecordNew = {
                    closeDetail()
                    startOrRequestMic(MicAction.Start)
                },
                onDelete = {
                    viewModel.deleteItem(selectedItem.id)
                    closeDetail()
                },
                onTextChange = { viewModel.updateItemText(selectedItem.id, it) },
                onCopy = {
                    clipboard.setText(AnnotatedString(selectedItem.text))
                    showToast(copiedMessage)
                },
                onShare = { shareResultText(selectedItem.text) },
                onSendToTickTick = { sendResultToTickTick(selectedItem.id, selectedItem.text) },
                onRewrite = { viewModel.rewriteItem(selectedItem.id) },
                onAsk = { viewModel.answerItem(selectedItem.id) },
                onAskLongPress =
                if (viewModel.usesAskModelPicker) {
                    { askModelItemId = selectedItem.id }
                } else {
                    null
                },
                onSingleLine = { viewModel.collapseItemToSingleLine(selectedItem.id) },
                onSave = {
                    saveTargetId = selectedItem.id
                    saveAudioLauncher.launch(viewModel.suggestedAudioFileName(selectedItem.id))
                },
            )
        } else {
            Column(
                modifier =
                Modifier
                    .padding(innerPadding)
                    .fillMaxSize()
                    .padding(horizontal = 16.dp, vertical = 12.dp),
            ) {
                if (!hasApiKey) {
                    Text(
                        text = stringResource(R.string.speech_to_text_missing_api_key),
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.error,
                        modifier = Modifier.fillMaxWidth(),
                    )
                    Spacer(modifier = Modifier.height(12.dp))
                }

                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    Text(
                        text = stringResource(R.string.speech_to_text_local_fallback),
                        style = MaterialTheme.typography.bodyMedium,
                        modifier = Modifier.weight(1f).padding(end = 12.dp),
                    )
                    Switch(
                        checked = localSpeechFallbackEnabled,
                        onCheckedChange = { viewModel.setLocalSpeechFallbackEnabled(it) },
                    )
                }
                Spacer(modifier = Modifier.height(8.dp))

                Column(
                    modifier =
                    Modifier
                        .weight(1f)
                        .fillMaxWidth()
                        .verticalScroll(rememberScrollState()),
                    verticalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    if (items.isEmpty()) {
                        Text(
                            text = stringResource(R.string.speech_to_text_empty_queue),
                            style = MaterialTheme.typography.bodyMedium,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                            modifier = Modifier.fillMaxWidth().padding(vertical = 24.dp),
                        )
                    }
                    items.asReversed().forEach { item ->
                        key(item.id) {
                            SwipeToDeleteSpeechRow(
                                onDelete = { viewModel.deleteItem(item.id) },
                                onOpen = { selectedItemId = item.id },
                            ) { onOpen ->
                                SpeechMessageRow(
                                    item = item,
                                    averageMsPerAudioSecond = averageMsPerAudioSecond,
                                    onClick = onOpen,
                                )
                            }
                        }
                    }
                }

                Spacer(modifier = Modifier.height(12.dp))
                ComposerBar(
                    phase = composerPhase,
                    hasApiKey = hasApiKey,
                    busy = composerBusy,
                    buckets = waveformBuckets,
                    durationLabel = AudioRecorder.formatDuration(recordingDurationSeconds),
                    onStart = { startOrRequestMic(MicAction.Start) },
                    onStop = { viewModel.stopRecording() },
                    onCancelRecording = { viewModel.cancelRecording() },
                    onContinue = { startOrRequestMic(MicAction.Continue) },
                    onRerecord = { startOrRequestMic(MicAction.Rerecord) },
                    onRecognize = { viewModel.enqueueDraftAndRecognize() },
                    onRecordNew = { viewModel.enqueueDraftAndRecordNew() },
                    onSaveDraft = {
                        saveTargetId = null
                        saveAudioLauncher.launch(viewModel.suggestedAudioFileName())
                    },
                    onDelete = { viewModel.discardDraft() },
                )
            }
        }
    }

    errorMessage?.let { message ->
        AlertDialog(
            onDismissRequest = { viewModel.clearError() },
            title = { Text(stringResource(R.string.speech_to_text_error_title)) },
            text = { Text(message) },
            confirmButton = {
                TextButton(onClick = { viewModel.clearError() }) {
                    Text(stringResource(R.string.speech_to_text_error_ok))
                }
            },
        )
    }

    localFallbackItemId?.let { itemId ->
        AlertDialog(
            onDismissRequest = { viewModel.dismissLocalFallbackOffer() },
            title = { Text(stringResource(R.string.speech_to_text_local_offer_title)) },
            text = { Text(stringResource(R.string.speech_to_text_local_offer_message)) },
            confirmButton = {
                TextButton(onClick = { launchDeviceSpeech(itemId) }) {
                    Text(stringResource(R.string.speech_to_text_local_offer_confirm))
                }
            },
            dismissButton = {
                TextButton(onClick = { viewModel.dismissLocalFallbackOffer() }) {
                    Text(stringResource(R.string.speech_to_text_local_offer_dismiss))
                }
            },
        )
    }

    askModelItemId?.let { itemId ->
        AskAiModelDialog(
            initialModel = viewModel.resolvedAskModel(),
            settingsModel = AiConfig.model,
            onLoadModels = { viewModel.loadAskChatModels() },
            onDismiss = { askModelItemId = null },
            onAsk = { modelId ->
                viewModel.saveAskModel(modelId)
                askModelItemId = null
                viewModel.answerItem(itemId, model = modelId)
            },
            onAskWithSettingsModel = {
                askModelItemId = null
                viewModel.answerItem(itemId, model = AiConfig.model)
            },
        )
    }
}

@Composable
private fun SwipeToDeleteSpeechRow(
    onDelete: () -> Unit,
    onOpen: () -> Unit,
    modifier: Modifier = Modifier,
    content: @Composable (onOpen: () -> Unit) -> Unit,
) {
    val scope = rememberCoroutineScope()
    var offsetPx by remember { mutableFloatStateOf(0f) }
    var rowWidth by remember { mutableFloatStateOf(1f) }
    var ignoreClick by remember { mutableStateOf(false) }
    val swipeProgress = (-offsetPx / rowWidth).coerceIn(0f, 1f)
    val hintAlpha =
        ((swipeProgress - SwipeDeleteHintFraction) / SwipeDeleteHintFadeSpan).coerceIn(0f, 1f)

    fun settleSwipe() {
        val width = rowWidth
        val progress = (-offsetPx / width).coerceIn(0f, 1f)
        val target = if (progress >= SwipeDeleteCommitFraction) -width else 0f
        scope.launch {
            animate(
                initialValue = offsetPx,
                targetValue = target,
                animationSpec = tween(SwipeDeleteSettleMs),
            ) { value, _ ->
                offsetPx = value
            }
            if (target < 0f) {
                onDelete()
            }
        }
    }

    Box(
        modifier =
        modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(12.dp))
            .onSizeChanged { size ->
                rowWidth = size.width.toFloat().coerceAtLeast(1f)
            }.pointerInput(onDelete) {
                detectHorizontalDragGestures(
                    onDragEnd = { settleSwipe() },
                    onDragCancel = { settleSwipe() },
                    onHorizontalDrag = { change, dragAmount ->
                        change.consume()
                        val next = (offsetPx + dragAmount).coerceIn(-rowWidth, 0f)
                        if (abs(next) > SwipeDeleteClickSlopPx) {
                            ignoreClick = true
                        }
                        offsetPx = next
                    },
                )
            },
    ) {
        Box(
            modifier =
            Modifier
                .matchParentSize()
                .graphicsLayer { alpha = hintAlpha }
                .background(SwipeDeleteRed),
            contentAlignment = Alignment.CenterEnd,
        ) {
            Column(
                modifier = Modifier.padding(end = 20.dp),
                horizontalAlignment = Alignment.CenterHorizontally,
                verticalArrangement = Arrangement.spacedBy(2.dp),
            ) {
                Icon(
                    imageVector = LucideIcons.Delete,
                    contentDescription = null,
                    tint = Color.White,
                    modifier = Modifier.size(22.dp),
                )
                Text(
                    text = stringResource(R.string.speech_to_text_swipe_delete),
                    color = Color.White,
                    style = MaterialTheme.typography.labelMedium,
                )
            }
        }
        Box(
            modifier =
            Modifier
                .offset { IntOffset(offsetPx.roundToInt(), 0) }
                .fillMaxWidth(),
        ) {
            content {
                if (ignoreClick) {
                    ignoreClick = false
                } else {
                    onOpen()
                }
            }
        }
    }
}

@Composable
private fun SpeechMessageRow(
    item: SpeechQueueItem,
    averageMsPerAudioSecond: Long,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val isSlow =
        item.status == SpeechMessageStatus.Processing &&
            isRecognitionSlowerThanUsual(item, averageMsPerAudioSecond)
    val surface = MaterialTheme.colorScheme.surface
    val containerColor =
        when {
            item.status == SpeechMessageStatus.Done ->
                DoneCardGreen.copy(alpha = 0.18f).compositeOver(surface)

            isSlow -> SlowWarningAmber.copy(alpha = 0.22f).compositeOver(surface)

            item.status == SpeechMessageStatus.Error -> MaterialTheme.colorScheme.errorContainer

            else -> MaterialTheme.colorScheme.surfaceVariant
        }
    val preview =
        when (item.status) {
            SpeechMessageStatus.Done ->
                item.text.ifBlank { stringResource(R.string.speech_to_text_result_label) }

            SpeechMessageStatus.Processing ->
                stringResource(
                    when (item.processingKind) {
                        SpeechProcessingKind.Rewrite -> R.string.speech_to_text_rewriting
                        SpeechProcessingKind.Answer -> R.string.speech_to_text_answering
                        else -> R.string.speech_to_text_recognizing
                    },
                ) + " · " + formatElapsed(item.recognitionElapsedMs)

            SpeechMessageStatus.Cancelled ->
                if (item.errorMessage.isNotBlank()) {
                    stringResource(R.string.speech_to_text_status_cancelled) +
                        " · " +
                        item.errorMessage
                } else {
                    stringResource(R.string.speech_to_text_status_cancelled)
                }

            SpeechMessageStatus.Error ->
                item.errorMessage.ifBlank {
                    stringResource(R.string.speech_to_text_status_error)
                }

            SpeechMessageStatus.Recorded -> stringResource(R.string.speech_to_text_status_recorded)
        }
    val recordedAtLabel = formatRecordedAt(item.createdAtMs)
    Surface(
        modifier =
        modifier
            .fillMaxWidth()
            .clickable(onClick = onClick),
        shape = RoundedCornerShape(12.dp),
        color = containerColor,
    ) {
        Column(
            modifier =
            Modifier
                .fillMaxWidth()
                .padding(horizontal = 12.dp, vertical = 10.dp),
            verticalArrangement = Arrangement.spacedBy(4.dp),
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Text(
                    text = AudioRecorder.formatDuration(item.audioDurationSeconds),
                    style = MaterialTheme.typography.labelLarge,
                )
                if (item.status == SpeechMessageStatus.Processing) {
                    CircularProgressIndicator(
                        modifier = Modifier.size(18.dp),
                        strokeWidth = 2.dp,
                        color = if (isSlow) SlowWarningAmber else MaterialTheme.colorScheme.primary,
                    )
                }
                Text(
                    text = preview,
                    style = MaterialTheme.typography.bodyMedium,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                    modifier = Modifier.weight(1f),
                    color =
                    when {
                        item.status == SpeechMessageStatus.Error -> MaterialTheme.colorScheme.error
                        isSlow -> SlowWarningAmber
                        else -> MaterialTheme.colorScheme.onSurface
                    },
                )
                if (item.sentToTickTick) {
                    Icon(
                        imageVector = LucideIcons.TaskAlt,
                        contentDescription = stringResource(R.string.speech_to_text_sent_to_ticktick),
                        modifier = Modifier.size(18.dp),
                        tint = MaterialTheme.colorScheme.primary,
                    )
                }
                Icon(
                    imageVector = LucideIcons.KeyboardArrowRight,
                    contentDescription = null,
                    tint = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
            Text(
                text = recordedAtLabel,
                style = MaterialTheme.typography.labelSmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }
    }
}

@Composable
private fun SpeechMessageDetail(
    item: SpeechQueueItem,
    averageMsPerAudioSecond: Long,
    hasApiKey: Boolean,
    onRecognize: () -> Unit,
    onCancel: () -> Unit,
    onRecordNew: () -> Unit,
    onDelete: () -> Unit,
    onTextChange: (String) -> Unit,
    onCopy: () -> Unit,
    onShare: () -> Unit,
    onSendToTickTick: () -> Unit,
    onRewrite: () -> Unit,
    onAsk: () -> Unit,
    onSingleLine: () -> Unit,
    onSave: () -> Unit,
    modifier: Modifier = Modifier,
    onAskLongPress: (() -> Unit)? = null,
) {
    val isSlow =
        item.status == SpeechMessageStatus.Processing &&
            isRecognitionSlowerThanUsual(item, averageMsPerAudioSecond)
    Column(
        modifier = modifier.verticalScroll(rememberScrollState()),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(
                text = AudioRecorder.formatDuration(item.audioDurationSeconds),
                style = MaterialTheme.typography.titleMedium,
            )
            IconButton(onClick = onDelete) {
                Icon(
                    imageVector = LucideIcons.Delete,
                    contentDescription = stringResource(R.string.speech_to_text_delete_message),
                )
            }
        }
        Text(
            text = formatRecordedAt(item.createdAtMs),
            style = MaterialTheme.typography.labelSmall,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )

        when (item.status) {
            SpeechMessageStatus.Processing -> {
                Column(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalAlignment = Alignment.CenterHorizontally,
                ) {
                    CircularProgressIndicator(
                        color = if (isSlow) SlowWarningAmber else MaterialTheme.colorScheme.primary,
                    )
                    Spacer(modifier = Modifier.height(8.dp))
                    Text(
                        text = formatElapsed(item.recognitionElapsedMs),
                        style = MaterialTheme.typography.titleMedium,
                    )
                    Text(
                        text =
                        stringResource(
                            when (item.processingKind) {
                                SpeechProcessingKind.Rewrite -> R.string.speech_to_text_rewriting
                                SpeechProcessingKind.Answer -> R.string.speech_to_text_answering
                                else -> R.string.speech_to_text_recognizing
                            },
                        ),
                        style = MaterialTheme.typography.bodyMedium,
                    )
                    if (isSlow) {
                        Spacer(modifier = Modifier.height(4.dp))
                        Text(
                            text = stringResource(R.string.speech_to_text_slow_warning),
                            style = MaterialTheme.typography.bodySmall,
                            color = SlowWarningAmber,
                        )
                    }
                }
                OutlinedButton(onClick = onCancel, modifier = Modifier.fillMaxWidth()) {
                    Icon(
                        imageVector = LucideIcons.Close,
                        contentDescription = null,
                        modifier = Modifier.size(18.dp),
                    )
                    Spacer(modifier = Modifier.size(6.dp))
                    Text(stringResource(R.string.speech_to_text_cancel_recognition))
                }
                Button(onClick = onRecordNew, modifier = Modifier.fillMaxWidth()) {
                    Icon(
                        imageVector = LucideIcons.Mic,
                        contentDescription = null,
                        modifier = Modifier.size(18.dp),
                    )
                    Spacer(modifier = Modifier.size(6.dp))
                    Text(stringResource(R.string.speech_to_text_record_new))
                }
            }

            SpeechMessageStatus.Done -> {
                if (item.markdownAnswer) {
                    Text(
                        text = stringResource(R.string.speech_to_text_result_label),
                        style = MaterialTheme.typography.labelLarge,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                    SimpleMarkdownText(
                        markdown = item.text,
                        modifier = Modifier.fillMaxWidth(),
                    )
                } else {
                    OutlinedTextField(
                        value = item.text,
                        onValueChange = onTextChange,
                        modifier = Modifier.fillMaxWidth().height(180.dp),
                        textStyle = MaterialTheme.typography.bodyMedium,
                        label = { Text(stringResource(R.string.speech_to_text_result_label)) },
                    )
                }
                if (item.lastRecognitionDurationMs > 0L) {
                    Text(
                        text = formatElapsed(item.lastRecognitionDurationMs),
                        style = MaterialTheme.typography.labelSmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    CompactBottomActionButton(
                        onClick = onCopy,
                        icon = LucideIcons.ContentCopy,
                        label = stringResource(R.string.speech_to_text_copy),
                    )
                    CompactBottomActionButton(
                        onClick = onShare,
                        icon = LucideIcons.Share,
                        label = stringResource(R.string.speech_to_text_share),
                        outlined = true,
                    )
                }
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    CompactBottomActionButton(
                        onClick = onRewrite,
                        icon = LucideIcons.AutoFixHigh,
                        label = stringResource(R.string.speech_to_text_rewrite),
                        outlined = true,
                        enabled = hasApiKey,
                    )
                    CompactBottomActionButton(
                        onClick = onAsk,
                        onLongClick = onAskLongPress,
                        icon = LucideIcons.MessageCircleQuestion,
                        label = stringResource(R.string.speech_to_text_ask_ai),
                        outlined = true,
                        enabled = hasApiKey && item.text.isNotBlank(),
                    )
                    if (SpeechToTextRepository.isMultiline(item.text)) {
                        CompactBottomActionButton(
                            onClick = onSingleLine,
                            icon = LucideIcons.ShortText,
                            label = stringResource(R.string.speech_to_text_single_line),
                            outlined = true,
                        )
                    }
                }
                OutlinedButton(onClick = onSendToTickTick, modifier = Modifier.fillMaxWidth()) {
                    Icon(
                        imageVector = LucideIcons.TaskAlt,
                        contentDescription = null,
                        modifier = Modifier.size(18.dp),
                    )
                    Spacer(modifier = Modifier.size(6.dp))
                    Text(stringResource(R.string.speech_to_text_send_to_ticktick))
                }
                OutlinedButton(onClick = onSave, modifier = Modifier.fillMaxWidth()) {
                    Icon(
                        imageVector = LucideIcons.Save,
                        contentDescription = null,
                        modifier = Modifier.size(18.dp),
                    )
                    Spacer(modifier = Modifier.size(6.dp))
                    Text(stringResource(R.string.speech_to_text_save_audio))
                }
            }

            SpeechMessageStatus.Recorded,
            SpeechMessageStatus.Cancelled,
            SpeechMessageStatus.Error,
            -> {
                val statusText =
                    when (item.status) {
                        SpeechMessageStatus.Cancelled ->
                            stringResource(R.string.speech_to_text_status_cancelled)

                        SpeechMessageStatus.Error ->
                            stringResource(R.string.speech_to_text_status_error)

                        else -> stringResource(R.string.speech_to_text_status_recorded)
                    }
                Text(
                    text = statusText,
                    style = MaterialTheme.typography.bodyMedium,
                    color =
                    if (item.status == SpeechMessageStatus.Error) {
                        MaterialTheme.colorScheme.error
                    } else {
                        MaterialTheme.colorScheme.onSurfaceVariant
                    },
                )
                Button(
                    onClick = onRecognize,
                    enabled = hasApiKey,
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Icon(
                        imageVector = LucideIcons.ScanText,
                        contentDescription = null,
                        modifier = Modifier.size(18.dp),
                    )
                    Spacer(modifier = Modifier.size(6.dp))
                    Text(stringResource(R.string.speech_to_text_recognize))
                }
                if (item.errorMessage.isNotBlank() &&
                    (
                        item.status == SpeechMessageStatus.Error ||
                            item.status == SpeechMessageStatus.Cancelled
                        )
                ) {
                    Text(
                        text = item.errorMessage,
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.error,
                        modifier = Modifier.fillMaxWidth(),
                    )
                }
                OutlinedButton(onClick = onSave, modifier = Modifier.fillMaxWidth()) {
                    Icon(
                        imageVector = LucideIcons.Save,
                        contentDescription = null,
                        modifier = Modifier.size(18.dp),
                    )
                    Spacer(modifier = Modifier.size(6.dp))
                    Text(stringResource(R.string.speech_to_text_save_audio))
                }
            }
        }
    }
}

@Composable
private fun ComposerBar(
    phase: ComposerPhase,
    hasApiKey: Boolean,
    busy: Boolean,
    buckets: List<WaveformBucket>,
    durationLabel: String,
    onStart: () -> Unit,
    onStop: () -> Unit,
    onCancelRecording: () -> Unit,
    onContinue: () -> Unit,
    onRerecord: () -> Unit,
    onRecognize: () -> Unit,
    onRecordNew: () -> Unit,
    onSaveDraft: () -> Unit,
    onDelete: () -> Unit,
    modifier: Modifier = Modifier,
) {
    Surface(
        modifier = modifier.fillMaxWidth(),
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
                ComposerPhase.Idle -> {
                    Column(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalAlignment = Alignment.CenterHorizontally,
                        verticalArrangement = Arrangement.spacedBy(12.dp),
                    ) {
                        RecordStartButton(
                            enabled = hasApiKey && !busy,
                            onClick = onStart,
                        )
                        Text(
                            text = stringResource(R.string.speech_to_text_idle_message),
                            style = MaterialTheme.typography.bodySmall,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                            textAlign = TextAlign.Center,
                            modifier = Modifier.fillMaxWidth(),
                        )
                    }
                }

                ComposerPhase.Recording -> {
                    Text(
                        text = stringResource(R.string.speech_to_text_recording),
                        style = MaterialTheme.typography.titleSmall,
                        color = MaterialTheme.colorScheme.error,
                    )
                    Text(
                        text = durationLabel,
                        style = MaterialTheme.typography.headlineSmall,
                    )
                    WaveformView(
                        buckets = buckets,
                        live = true,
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
                        Text(stringResource(R.string.speech_to_text_stop))
                    }
                    OutlinedButton(
                        onClick = onCancelRecording,
                        enabled = !busy,
                        modifier = Modifier.fillMaxWidth(),
                    ) {
                        Text(stringResource(R.string.speech_to_text_cancel_recording))
                    }
                }

                ComposerPhase.Recorded -> {
                    Text(
                        text = stringResource(R.string.speech_to_text_recorded_ready),
                        style = MaterialTheme.typography.titleSmall,
                    )
                    Text(
                        text = durationLabel,
                        style = MaterialTheme.typography.headlineSmall,
                    )
                    WaveformView(
                        buckets = buckets,
                        live = false,
                        modifier =
                        Modifier
                            .fillMaxWidth()
                            .height(72.dp),
                    )
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        Button(
                            onClick = onRecognize,
                            enabled = hasApiKey && !busy,
                            modifier = Modifier.weight(1f),
                        ) {
                            Icon(
                                imageVector = LucideIcons.ScanText,
                                contentDescription = null,
                                modifier = Modifier.size(18.dp),
                            )
                            Spacer(modifier = Modifier.size(6.dp))
                            Text(stringResource(R.string.speech_to_text_recognize))
                        }
                        OutlinedButton(
                            onClick = onRecordNew,
                            enabled = !busy,
                            modifier = Modifier.weight(1f),
                        ) {
                            Icon(
                                imageVector = LucideIcons.Mic,
                                contentDescription = null,
                                modifier = Modifier.size(18.dp),
                            )
                            Spacer(modifier = Modifier.size(6.dp))
                            Text(stringResource(R.string.speech_to_text_record_new))
                        }
                    }
                    OutlinedButton(
                        onClick = onSaveDraft,
                        enabled = !busy,
                        modifier = Modifier.fillMaxWidth(),
                    ) {
                        Icon(
                            imageVector = LucideIcons.Save,
                            contentDescription = null,
                            modifier = Modifier.size(20.dp),
                        )
                        Spacer(modifier = Modifier.size(8.dp))
                        Text(stringResource(R.string.speech_to_text_save_audio))
                    }
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        CompactBottomActionButton(
                            onClick = onContinue,
                            icon = LucideIcons.PlayArrow,
                            label = stringResource(R.string.speech_to_text_continue),
                            enabled = !busy,
                        )
                        CompactBottomActionButton(
                            onClick = onRerecord,
                            icon = LucideIcons.Refresh,
                            label = stringResource(R.string.speech_to_text_rerecord),
                            outlined = true,
                            enabled = !busy,
                        )
                        CompactBottomActionButton(
                            onClick = onDelete,
                            icon = LucideIcons.Delete,
                            label = stringResource(R.string.speech_to_text_swipe_delete),
                            outlined = true,
                            enabled = !busy,
                        )
                    }
                }
            }
        }
    }
}

@Composable
private fun RecordStartButton(
    enabled: Boolean,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val interactionSource = remember { MutableInteractionSource() }
    val pressed by interactionSource.collectIsPressedAsState()
    val red =
        when {
            !enabled -> RecordButtonRedDisabled
            pressed -> RecordButtonRedPressed
            else -> RecordButtonRed
        }
    val label = stringResource(R.string.speech_to_text_start_recording)
    Box(
        modifier =
        modifier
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
            val outerRadius = 23f * scale
            val ringWidth = 2.5f * scale
            val innerRadius = 16f * scale
            drawCircle(
                color = red,
                radius = outerRadius,
                center = center,
                style = Stroke(width = ringWidth),
            )
            drawCircle(
                color = red,
                radius = innerRadius,
                center = center,
            )
        }
    }
}

@Composable
private fun WaveformView(
    buckets: List<WaveformBucket>,
    live: Boolean,
    modifier: Modifier = Modifier,
) {
    val displayBuckets =
        if (live && buckets.size > AudioRecorder.LIVE_BUCKET_COUNT) {
            buckets.takeLast(AudioRecorder.LIVE_BUCKET_COUNT)
        } else {
            buckets
        }
    val fill = if (live) WaveformLiveFill else WaveformFill
    Canvas(
        modifier =
        modifier
            .background(WaveformBg, RoundedCornerShape(8.dp))
            .padding(4.dp),
    ) {
        val width = size.width
        val height = size.height
        if (width <= 0f || height <= 0f) {
            return@Canvas
        }
        val margin = 8.dp.toPx()
        val centerY = height / 2f
        val halfHeight = maxOf(4f, (height - margin * 2f) / 2f)

        for (ratio in listOf(0.25f, 0.75f)) {
            val gridY = margin + ratio * (height - margin * 2f)
            drawLine(
                color = WaveformGrid,
                start = Offset(0f, gridY),
                end = Offset(width, gridY),
                strokeWidth = 1f,
            )
        }
        drawLine(
            color = WaveformCenter,
            start = Offset(0f, centerY),
            end = Offset(width, centerY),
            strokeWidth = 1f,
        )

        if (displayBuckets.isEmpty()) {
            return@Canvas
        }

        val bucketWidth = width / displayBuckets.size
        val path = Path()
        path.moveTo(0f, centerY)
        displayBuckets.forEachIndexed { index, bucket ->
            val x = index * bucketWidth + bucketWidth / 2f
            path.lineTo(x, centerY - bucket.peakPos * halfHeight)
        }
        val lastX = (displayBuckets.size - 1) * bucketWidth + bucketWidth / 2f
        path.lineTo(lastX, centerY)
        for (index in displayBuckets.lastIndex downTo 0) {
            val bucket = displayBuckets[index]
            val x = index * bucketWidth + bucketWidth / 2f
            path.lineTo(x, centerY - bucket.peakNeg * halfHeight)
        }
        path.close()
        drawPath(path = path, color = fill)
        drawPath(path = path, color = WaveformOutline, style = Stroke(width = 1.5f))
    }
}

private fun isRecognitionSlowerThanUsual(
    item: SpeechQueueItem,
    averageMsPerAudioSecond: Long,
): Boolean {
    if (averageMsPerAudioSecond <= 0L) {
        return false
    }
    val expectedMs =
        SpeechToTextQueueStore.expectedRecognitionMs(
            audioDurationSeconds = item.audioDurationSeconds,
            msPerAudioSecond = averageMsPerAudioSecond,
        )
    return item.recognitionElapsedMs > expectedMs
}

private fun formatElapsed(elapsedMs: Long): String {
    val totalSeconds = (elapsedMs / 1000L).coerceAtLeast(0L).toInt()
    val minutes = totalSeconds / 60
    val seconds = totalSeconds % 60
    return "%d:%02d".format(minutes, seconds)
}

private fun formatRecordedAt(createdAtMs: Long): String {
    val formatter = DateTimeFormatter.ofLocalizedDateTime(FormatStyle.SHORT)
    return Instant
        .ofEpochMilli(createdAtMs)
        .atZone(ZoneId.systemDefault())
        .format(formatter)
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun AskAiModelDialog(
    initialModel: String,
    settingsModel: String,
    onLoadModels: suspend () -> List<AiModelInfo>,
    onDismiss: () -> Unit,
    onAsk: (String) -> Unit,
    onAskWithSettingsModel: () -> Unit,
) {
    var loading by remember { mutableStateOf(true) }
    var loadError by remember { mutableStateOf<String?>(null) }
    var models by remember { mutableStateOf<List<AiModelInfo>>(emptyList()) }
    var selectedModel by remember { mutableStateOf(initialModel) }
    var menuExpanded by remember { mutableStateOf(false) }
    val onLoadModelsState = rememberUpdatedState(onLoadModels)

    LaunchedEffect(Unit) {
        loading = true
        loadError = null
        val outcome = runCatching { onLoadModelsState.value() }
        outcome
            .onSuccess { loaded ->
                models = loaded
                if (loaded.isEmpty()) {
                    loadError = null
                    selectedModel = settingsModel.ifBlank { initialModel }
                } else {
                    val preferred =
                        listOf(initialModel, settingsModel)
                            .map { it.trim() }
                            .firstOrNull { preferredId ->
                                preferredId.isNotEmpty() &&
                                    loaded.any { it.id == preferredId }
                            }
                    selectedModel = preferred ?: loaded.first().id
                }
                loading = false
            }.onFailure { error ->
                loadError = error.message ?: error.toString()
                models = emptyList()
                selectedModel = settingsModel.ifBlank { initialModel }
                loading = false
            }
    }

    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(stringResource(R.string.speech_to_text_ask_ai_model_title)) },
        text = {
            Column(
                modifier = Modifier.fillMaxWidth(),
                verticalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                when {
                    loading -> {
                        Row(
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(12.dp),
                        ) {
                            CircularProgressIndicator(modifier = Modifier.size(24.dp))
                            Text(stringResource(R.string.speech_to_text_ask_ai_model_loading))
                        }
                    }

                    loadError != null -> {
                        Text(
                            text =
                            stringResource(R.string.speech_to_text_ask_ai_model_error) +
                                "\n" +
                                loadError.orEmpty(),
                            color = MaterialTheme.colorScheme.error,
                        )
                    }

                    models.isEmpty() -> {
                        Text(
                            text =
                            stringResource(R.string.speech_to_text_ask_ai_model_error) +
                                "\n" +
                                settingsModel,
                        )
                    }

                    else -> {
                        Text(
                            text = stringResource(R.string.speech_to_text_ask_ai_model_label),
                            style = MaterialTheme.typography.labelLarge,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                        ExposedDropdownMenuBox(
                            expanded = menuExpanded,
                            onExpandedChange = { menuExpanded = it },
                            modifier = Modifier.fillMaxWidth(),
                        ) {
                            OutlinedTextField(
                                value = selectedModel,
                                onValueChange = {},
                                readOnly = true,
                                trailingIcon = {
                                    ExposedDropdownMenuDefaults.TrailingIcon(expanded = menuExpanded)
                                },
                                modifier =
                                Modifier
                                    .menuAnchor(MenuAnchorType.PrimaryNotEditable)
                                    .fillMaxWidth(),
                            )
                            ExposedDropdownMenu(
                                expanded = menuExpanded,
                                onDismissRequest = { menuExpanded = false },
                            ) {
                                models.forEach { model ->
                                    HskDropdownMenuItem(
                                        text = {
                                            AutoFitText(
                                                text = model.id,
                                                maxLines = 1,
                                            )
                                        },
                                        onClick = {
                                            selectedModel = model.id
                                            menuExpanded = false
                                        },
                                    )
                                }
                            }
                        }
                    }
                }
            }
        },
        confirmButton = {
            when {
                loading -> Unit

                loadError != null || models.isEmpty() -> {
                    TextButton(onClick = onAskWithSettingsModel) {
                        Text(stringResource(R.string.speech_to_text_ask_ai_model_use_settings))
                    }
                }

                else -> {
                    TextButton(
                        onClick = { onAsk(selectedModel) },
                        enabled = selectedModel.isNotBlank(),
                    ) {
                        Text(stringResource(R.string.speech_to_text_ask_ai))
                    }
                }
            }
        },
        dismissButton = {
            TextButton(onClick = onDismiss) {
                Text(stringResource(R.string.confirm_cancel))
            }
        },
    )
}
