package dev.harrix.hsk.ui.dictatetasklist

import android.app.Application
import android.os.Handler
import android.os.Looper
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import dev.harrix.hsk.R
import dev.harrix.hsk.speechtotext.AudioRecorder
import dev.harrix.hsk.speechtotext.AudioRecorderException
import dev.harrix.hsk.speechtotext.LiveSpeechCapture
import dev.harrix.hsk.speechtotext.OnDeviceSpeechTranscriber
import dev.harrix.hsk.speechtotext.SpeechTranscribeException
import dev.harrix.hsk.speechtotext.TaskListSpeechParser
import dev.harrix.hsk.speechtotext.WaveformBucket
import dev.harrix.hsk.ticktick.TickTickApiClient
import dev.harrix.hsk.ticktick.TickTickApiException
import dev.harrix.hsk.ticktick.TickTickConfig
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import java.io.File
import java.util.UUID

enum class DictatePhase {
    Idle,
    Recording,
    Recognizing,
    Result,
}

data class DictatedTaskItem(
    val id: String,
    val text: String,
    val warning: String? = null,
)

class DictateTaskListViewModel(
    application: Application,
) : AndroidViewModel(application) {
    private val audioRecorder = AudioRecorder(application.applicationContext)
    private val transcriber = OnDeviceSpeechTranscriber(application.applicationContext)
    private val liveCapture = LiveSpeechCapture(application.applicationContext)
    private val mainHandler = Handler(Looper.getMainLooper())
    private val fileMode = transcriber.canTranscribeFile()

    val phase = mutableStateOf(DictatePhase.Idle)
    val busy = mutableStateOf(false)
    val errorMessage = mutableStateOf<String?>(null)
    val infoMessage = mutableStateOf<String?>(null)
    val recordingDurationSeconds = mutableFloatStateOf(0f)
    val waveformBuckets = mutableStateListOf<WaveformBucket>()
    val liveTranscript = mutableStateOf("")
    val tasks = mutableStateListOf<DictatedTaskItem>()
    val tickTickProgress = mutableStateOf<String?>(null)
    val hasTickTickToken = mutableStateOf(TickTickConfig.hasToken)
    val recognitionAvailable =
        mutableStateOf(
            transcriber.canTranscribeFile() || transcriber.isLiveRecognitionAvailable(),
        )

    private var draftFile: File? = null
    private var durationJob: Job? = null
    private var recordingStartedAtMs = 0L
    private val pendingEnvelopes = ArrayDeque<WaveformBucket>()
    private var envelopeFlushPosted = false

    init {
        audioRecorder.setEnvelopeListener { bucket ->
            pendingEnvelopes.addLast(bucket)
            if (!envelopeFlushPosted) {
                envelopeFlushPosted = true
                mainHandler.post { flushEnvelopes() }
            }
        }
    }

    fun startRecording() {
        if (busy.value || phase.value == DictatePhase.Recording) {
            return
        }
        if (!recognitionAvailable.value) {
            errorMessage.value =
                getApplication<Application>().getString(R.string.dictate_task_list_unavailable)
            return
        }
        errorMessage.value = null
        infoMessage.value = null
        liveTranscript.value = ""
        tasks.clear()
        waveformBuckets.clear()
        recordingDurationSeconds.floatValue = 0f
        try {
            if (fileMode) {
                draftFile = audioRecorder.start()
            } else {
                recordingStartedAtMs = System.currentTimeMillis()
                liveCapture.start(
                    onPartial = { text -> liveTranscript.value = text },
                    onRms = { rms -> pushLiveLevel(rms) },
                )
            }
            phase.value = DictatePhase.Recording
            startDurationTicker()
        } catch (error: AudioRecorderException) {
            errorMessage.value = error.message
            phase.value = DictatePhase.Idle
        } catch (error: SpeechTranscribeException) {
            errorMessage.value = error.message
            phase.value = DictatePhase.Idle
        }
    }

    fun stopRecording() {
        if (phase.value != DictatePhase.Recording || busy.value) {
            return
        }
        busy.value = true
        stopDurationTicker()
        phase.value = DictatePhase.Recognizing
        viewModelScope.launch {
            val outcome =
                runCatching {
                    val transcript =
                        if (fileMode) {
                            val stopped =
                                withContext(Dispatchers.IO) {
                                    audioRecorder.stop()
                                }
                            draftFile = stopped.first
                            recordingDurationSeconds.floatValue = audioRecorder.durationSeconds()
                            transcriber.transcribeWav(stopped.first)
                        } else {
                            liveCapture.stop()
                        }
                    liveTranscript.value = transcript
                    applyTranscript(transcript)
                }
            outcome.onFailure { error ->
                errorMessage.value = error.message
                phase.value =
                    if (tasks.isEmpty()) {
                        DictatePhase.Idle
                    } else {
                        DictatePhase.Result
                    }
            }
            busy.value = false
        }
    }

    fun cancelRecording() {
        if (phase.value != DictatePhase.Recording) {
            return
        }
        stopDurationTicker()
        if (fileMode) {
            audioRecorder.cancel()
        } else {
            liveCapture.cancel()
        }
        draftFile = null
        waveformBuckets.clear()
        recordingDurationSeconds.floatValue = 0f
        liveTranscript.value = ""
        phase.value = DictatePhase.Idle
    }

    fun recordNew() {
        if (busy.value) {
            return
        }
        clearDraft()
        tasks.clear()
        liveTranscript.value = ""
        startRecording()
    }

    fun updateTask(
        id: String,
        text: String,
    ) {
        val index = tasks.indexOfFirst { it.id == id }
        if (index < 0) {
            return
        }
        tasks[index] = tasks[index].copy(text = text)
    }

    fun deleteTask(id: String) {
        tasks.removeAll { it.id == id }
        if (tasks.isEmpty() && phase.value == DictatePhase.Result) {
            phase.value = DictatePhase.Idle
        }
    }

    fun taskListText(): String = tasks.map { it.text.trim() }.filter { it.isNotEmpty() }.joinToString("\n")

    fun addAllToTickTick() {
        if (busy.value) {
            return
        }
        val titles = tasks.map { it.text.trim() }.filter { it.isNotEmpty() }
        if (titles.isEmpty()) {
            errorMessage.value =
                getApplication<Application>().getString(R.string.dictate_task_list_no_tasks)
            return
        }
        if (!TickTickConfig.hasToken) {
            errorMessage.value =
                getApplication<Application>().getString(R.string.dictate_task_list_missing_token)
            return
        }
        busy.value = true
        tickTickProgress.value =
            getApplication<Application>().getString(
                R.string.dictate_task_list_ticktick_progress,
                0,
                titles.size,
            )
        viewModelScope.launch {
            val result =
                withContext(Dispatchers.IO) {
                    runCatching {
                        TickTickApiClient(TickTickConfig.apiToken).createTasks(titles) { created, total ->
                            mainHandler.post {
                                tickTickProgress.value =
                                    getApplication<Application>().getString(
                                        R.string.dictate_task_list_ticktick_progress,
                                        created,
                                        total,
                                    )
                            }
                        }
                    }
                }
            result
                .onSuccess { batch ->
                    if (batch.completed) {
                        infoMessage.value =
                            getApplication<Application>().getString(
                                R.string.dictate_task_list_ticktick_done,
                                batch.createdCount,
                            )
                    } else {
                        errorMessage.value =
                            getApplication<Application>().getString(
                                R.string.dictate_task_list_ticktick_partial,
                                batch.createdCount,
                                titles.size,
                                batch.errorMessage ?: "",
                            )
                    }
                }.onFailure { error ->
                    errorMessage.value =
                        (error as? TickTickApiException)?.message ?: error.message
                }
            tickTickProgress.value = null
            busy.value = false
        }
    }

    fun clearError() {
        errorMessage.value = null
    }

    fun clearInfo() {
        infoMessage.value = null
    }

    fun onNavigateAway() {
        if (phase.value == DictatePhase.Recording) {
            cancelRecording()
        }
    }

    override fun onCleared() {
        audioRecorder.setEnvelopeListener(null)
        if (audioRecorder.isRecording) {
            audioRecorder.cancel()
        }
        liveCapture.cancel()
        super.onCleared()
    }

    private fun applyTranscript(transcript: String) {
        val parsed = TaskListSpeechParser.parse(transcript)
        tasks.clear()
        parsed.unmatched.forEach { leftover ->
            tasks.add(
                DictatedTaskItem(
                    id = UUID.randomUUID().toString(),
                    text = leftover,
                    warning =
                    getApplication<Application>().getString(
                        R.string.dictate_task_list_warning_unmatched,
                    ),
                ),
            )
        }
        parsed.tasks.forEach { task ->
            tasks.add(
                DictatedTaskItem(
                    id = UUID.randomUUID().toString(),
                    text = task.text,
                    warning =
                    if (task.closed) {
                        null
                    } else {
                        getApplication<Application>().getString(
                            R.string.dictate_task_list_warning_unclosed,
                        )
                    },
                ),
            )
        }
        if (tasks.isEmpty()) {
            errorMessage.value =
                getApplication<Application>().getString(R.string.dictate_task_list_empty)
            phase.value = DictatePhase.Idle
        } else {
            phase.value = DictatePhase.Result
        }
    }

    private fun startDurationTicker() {
        durationJob?.cancel()
        durationJob =
            viewModelScope.launch {
                while (isActive && phase.value == DictatePhase.Recording) {
                    recordingDurationSeconds.floatValue =
                        if (fileMode) {
                            audioRecorder.durationSeconds()
                        } else {
                            ((System.currentTimeMillis() - recordingStartedAtMs) / 1000f)
                                .coerceAtLeast(0f)
                        }
                    delay(200)
                }
            }
    }

    private fun stopDurationTicker() {
        durationJob?.cancel()
        durationJob = null
    }

    private fun flushEnvelopes() {
        envelopeFlushPosted = false
        while (pendingEnvelopes.isNotEmpty()) {
            waveformBuckets.add(pendingEnvelopes.removeFirst())
        }
        while (waveformBuckets.size > AudioRecorder.LIVE_BUCKET_COUNT) {
            waveformBuckets.removeAt(0)
        }
    }

    private fun pushLiveLevel(rms: Float) {
        val level = ((rms + 2f) / 12f).coerceIn(0f, 1f)
        pendingEnvelopes.addLast(WaveformBucket(peakNeg = -level, peakPos = level))
        if (!envelopeFlushPosted) {
            envelopeFlushPosted = true
            mainHandler.post { flushEnvelopes() }
        }
    }

    private fun clearDraft() {
        if (audioRecorder.isRecording) {
            audioRecorder.cancel()
        } else {
            audioRecorder.clear()
        }
        liveCapture.cancel()
        draftFile = null
        waveformBuckets.clear()
        recordingDurationSeconds.floatValue = 0f
    }
}
