package dev.harrix.hsk.speechtotext

import android.content.Context
import android.content.Intent
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.speech.RecognitionListener
import android.speech.RecognizerIntent
import android.speech.SpeechRecognizer
import kotlinx.coroutines.suspendCancellableCoroutine
import kotlin.coroutines.resume
import kotlin.coroutines.resumeWithException

/**
 * Live microphone dictation for devices that cannot transcribe a saved WAV.
 * Restarts the recognizer after each utterance until [stop] is called.
 */
class LiveSpeechCapture(
    context: Context,
) {
    private val appContext = context.applicationContext
    private val mainHandler = Handler(Looper.getMainLooper())
    private val parts = mutableListOf<String>()
    private var recognizer: SpeechRecognizer? = null
    private var running = false
    private var stopping = false
    private var stopContinuation: ((Result<String>) -> Unit)? = null
    private var onPartial: ((String) -> Unit)? = null
    private var onRms: ((Float) -> Unit)? = null
    private var lastError: String? = null

    val isRunning: Boolean
        get() = running

    fun start(
        onPartial: (String) -> Unit = {},
        onRms: (Float) -> Unit = {},
    ) {
        if (running) {
            throw SpeechTranscribeException("Dictation already in progress")
        }
        if (!SpeechRecognizer.isRecognitionAvailable(appContext)) {
            throw SpeechTranscribeException("Speech recognition is not available")
        }
        this.onPartial = onPartial
        this.onRms = onRms
        parts.clear()
        lastError = null
        running = true
        stopping = false
        mainHandler.post { startListening() }
    }

    suspend fun stop(): String = suspendCancellableCoroutine { continuation ->
        mainHandler.post {
            if (!running && parts.isEmpty()) {
                continuation.resumeWithException(
                    SpeechTranscribeException(lastError ?: "Dictation is not running"),
                )
                return@post
            }
            stopping = true
            stopContinuation = { result ->
                result.fold(
                    onSuccess = { continuation.resume(it) },
                    onFailure = { continuation.resumeWithException(it) },
                )
            }
            runCatching { recognizer?.stopListening() }
            mainHandler.postDelayed({ finishStop() }, STOP_WAIT_MS)
        }
        continuation.invokeOnCancellation {
            mainHandler.post { cancel() }
        }
    }

    fun cancel() {
        running = false
        stopping = false
        stopContinuation = null
        parts.clear()
        destroyRecognizer()
        onPartial = null
        onRms = null
    }

    private fun startListening() {
        if (!running || stopping) {
            return
        }
        destroyRecognizer()
        val speechRecognizer = SpeechRecognizer.createSpeechRecognizer(appContext)
        recognizer = speechRecognizer
        speechRecognizer.setRecognitionListener(listener)
        val intent =
            Intent(RecognizerIntent.ACTION_RECOGNIZE_SPEECH).apply {
                putExtra(
                    RecognizerIntent.EXTRA_LANGUAGE_MODEL,
                    RecognizerIntent.LANGUAGE_MODEL_FREE_FORM,
                )
                putExtra(RecognizerIntent.EXTRA_LANGUAGE, OnDeviceSpeechTranscriber.LANGUAGE)
                putExtra(RecognizerIntent.EXTRA_PARTIAL_RESULTS, true)
                putExtra(RecognizerIntent.EXTRA_PREFER_OFFLINE, true)
                putExtra(RecognizerIntent.EXTRA_MAX_RESULTS, 1)
            }
        try {
            speechRecognizer.startListening(intent)
        } catch (error: SecurityException) {
            lastError = error.message ?: "Could not start speech recognition"
            if (stopping) {
                finishStop()
            }
        } catch (error: IllegalStateException) {
            lastError = error.message ?: "Could not start speech recognition"
            if (stopping) {
                finishStop()
            }
        }
    }

    private fun finishStop() {
        if (!stopping) {
            return
        }
        running = false
        stopping = false
        destroyRecognizer()
        val callback = stopContinuation
        stopContinuation = null
        val text = joinedText()
        if (callback == null) {
            return
        }
        if (text.isEmpty()) {
            callback(
                Result.failure(
                    SpeechTranscribeException(lastError ?: "Speech was not recognized"),
                ),
            )
        } else {
            callback(Result.success(text))
        }
    }

    private fun joinedText(): String = parts.joinToString(" ").trim()

    private fun destroyRecognizer() {
        val current = recognizer
        recognizer = null
        runCatching { current?.cancel() }
        runCatching { current?.destroy() }
    }

    private val listener =
        object : RecognitionListener {
            override fun onReadyForSpeech(params: Bundle?) = Unit

            override fun onBeginningOfSpeech() = Unit

            override fun onRmsChanged(rmsdB: Float) {
                onRms?.invoke(rmsdB)
            }

            override fun onBufferReceived(buffer: ByteArray?) = Unit

            override fun onEndOfSpeech() = Unit

            override fun onError(error: Int) {
                lastError = OnDeviceSpeechTranscriber.errorMessage(error)
                if (stopping) {
                    finishStop()
                    return
                }
                if (running && isRestartable(error)) {
                    mainHandler.postDelayed({ startListening() }, RESTART_DELAY_MS)
                    return
                }
                if (running && parts.isEmpty()) {
                    running = false
                }
            }

            override fun onResults(results: Bundle?) {
                appendResults(results)
                onPartial?.invoke(joinedText())
                if (stopping) {
                    finishStop()
                } else if (running) {
                    mainHandler.postDelayed({ startListening() }, RESTART_DELAY_MS)
                }
            }

            override fun onPartialResults(partialResults: Bundle?) {
                val partial =
                    partialResults
                        ?.getStringArrayList(SpeechRecognizer.RESULTS_RECOGNITION)
                        ?.firstOrNull()
                        .orEmpty()
                        .trim()
                if (partial.isEmpty()) {
                    return
                }
                val preview =
                    if (parts.isEmpty()) {
                        partial
                    } else {
                        joinedText() + " " + partial
                    }
                onPartial?.invoke(preview)
            }

            override fun onEvent(
                eventType: Int,
                params: Bundle?,
            ) = Unit
        }

    private fun appendResults(results: Bundle?) {
        val spoken =
            results
                ?.getStringArrayList(SpeechRecognizer.RESULTS_RECOGNITION)
                ?.firstOrNull()
                .orEmpty()
                .trim()
        if (spoken.isNotEmpty()) {
            parts.add(spoken)
        }
    }

    private fun isRestartable(error: Int): Boolean = error == SpeechRecognizer.ERROR_NO_MATCH ||
        error == SpeechRecognizer.ERROR_SPEECH_TIMEOUT ||
        error == SpeechRecognizer.ERROR_CLIENT ||
        error == SpeechRecognizer.ERROR_RECOGNIZER_BUSY

    companion object {
        private const val RESTART_DELAY_MS = 180L
        private const val STOP_WAIT_MS = 1_200L
    }
}
