package dev.harrix.hsk.speechtotext

import android.content.Context
import android.content.Intent
import android.media.AudioFormat
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.os.ParcelFileDescriptor
import android.speech.RecognitionListener
import android.speech.RecognizerIntent
import android.speech.SpeechRecognizer
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.suspendCancellableCoroutine
import kotlinx.coroutines.withContext
import kotlinx.coroutines.withTimeout
import java.io.File
import java.util.UUID
import kotlin.coroutines.resume
import kotlin.coroutines.resumeWithException

class SpeechTranscribeException(
    message: String,
    cause: Throwable? = null,
) : Exception(message, cause)

/**
 * Transcribes a recorded WAV with the phone speech recognizer.
 * Does not call cloud AI providers.
 */
class OnDeviceSpeechTranscriber(
    private val context: Context,
) {
    fun canTranscribeFile(): Boolean = Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU &&
        SpeechRecognizer.isRecognitionAvailable(context)

    fun isLiveRecognitionAvailable(): Boolean = SpeechRecognizer.isRecognitionAvailable(context)

    suspend fun transcribeWav(wavFile: File): String {
        if (!canTranscribeFile()) {
            throw SpeechTranscribeException("File speech recognition requires Android 13 or newer")
        }
        val pcm = withContext(Dispatchers.IO) { WavPcm.to16kHzMono(wavFile) }
        if (pcm.isEmpty()) {
            throw SpeechTranscribeException("Recording is empty")
        }
        val pcmFile =
            withContext(Dispatchers.IO) {
                WavPcm.writePcmFile(
                    pcm,
                    File(context.cacheDir, "hsk-dictate-${UUID.randomUUID()}.pcm"),
                )
            }
        val durationMs =
            (pcm.size.toLong() * 1000L) /
                (WavPcm.TARGET_SAMPLE_RATE * BYTES_PER_SAMPLE)
        val timeoutMs = maxOf(MIN_TIMEOUT_MS, durationMs * TIMEOUT_FACTOR + TIMEOUT_PAD_MS)
        return try {
            withTimeout(timeoutMs) {
                transcribePcmFile(pcmFile)
            }
        } finally {
            pcmFile.delete()
        }
    }

    private suspend fun transcribePcmFile(pcmFile: File): String = withContext(Dispatchers.Main) {
        val onDevice =
            Build.VERSION.SDK_INT >= Build.VERSION_CODES.S &&
                SpeechRecognizer.isOnDeviceRecognitionAvailable(context)
        try {
            recognizeFile(pcmFile, onDevice = onDevice)
        } catch (first: SpeechTranscribeException) {
            if (!onDevice) {
                throw first
            }
            recognizeFile(pcmFile, onDevice = false)
        }
    }

    private suspend fun recognizeFile(
        pcmFile: File,
        onDevice: Boolean,
    ): String = suspendCancellableCoroutine { continuation ->
        val recognizer =
            try {
                createRecognizer(onDevice)
            } catch (error: UnsupportedOperationException) {
                continuation.resumeWithException(
                    SpeechTranscribeException("Speech recognition is not available", error),
                )
                return@suspendCancellableCoroutine
            } catch (error: SecurityException) {
                continuation.resumeWithException(
                    SpeechTranscribeException("Speech recognition is not available", error),
                )
                return@suspendCancellableCoroutine
            } catch (error: SpeechTranscribeException) {
                continuation.resumeWithException(error)
                return@suspendCancellableCoroutine
            }
        val source = ParcelFileDescriptor.open(pcmFile, ParcelFileDescriptor.MODE_READ_ONLY)
        val parts = mutableListOf<String>()
        var finished = false
        val mainHandler = Handler(Looper.getMainLooper())

        fun finish(error: Exception?) {
            if (finished) {
                return
            }
            finished = true
            runCatching { recognizer.destroy() }
            runCatching { source.close() }
            if (!continuation.isActive) {
                return
            }
            if (error != null) {
                continuation.resumeWithException(error)
                return
            }
            val text = parts.joinToString(" ").trim()
            if (text.isEmpty()) {
                continuation.resumeWithException(
                    SpeechTranscribeException("Speech recognition returned no text"),
                )
            } else {
                continuation.resume(text)
            }
        }

        fun takeResults(results: Bundle?) {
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

        recognizer.setRecognitionListener(
            object : RecognitionListener {
                override fun onReadyForSpeech(params: Bundle?) = Unit

                override fun onBeginningOfSpeech() = Unit

                override fun onRmsChanged(rmsdB: Float) = Unit

                override fun onBufferReceived(buffer: ByteArray?) = Unit

                override fun onEndOfSpeech() = Unit

                override fun onError(error: Int) {
                    if (parts.isNotEmpty() &&
                        (
                            error == SpeechRecognizer.ERROR_NO_MATCH ||
                                error == SpeechRecognizer.ERROR_SPEECH_TIMEOUT
                            )
                    ) {
                        finish(null)
                    } else {
                        finish(SpeechTranscribeException(errorMessage(error)))
                    }
                }

                override fun onResults(results: Bundle?) {
                    takeResults(results)
                    finish(null)
                }

                override fun onPartialResults(partialResults: Bundle?) = Unit

                override fun onEvent(
                    eventType: Int,
                    params: Bundle?,
                ) = Unit

                override fun onSegmentResults(segmentResults: Bundle) {
                    takeResults(segmentResults)
                }

                override fun onEndOfSegmentedSession() {
                    finish(null)
                }
            },
        )
        continuation.invokeOnCancellation {
            mainHandler.post {
                runCatching { recognizer.cancel() }
                finish(SpeechTranscribeException("Speech recognition cancelled"))
            }
        }
        val intent =
            Intent(RecognizerIntent.ACTION_RECOGNIZE_SPEECH).apply {
                putExtra(
                    RecognizerIntent.EXTRA_LANGUAGE_MODEL,
                    RecognizerIntent.LANGUAGE_MODEL_FREE_FORM,
                )
                putExtra(RecognizerIntent.EXTRA_LANGUAGE, LANGUAGE)
                putExtra(RecognizerIntent.EXTRA_PARTIAL_RESULTS, false)
                putExtra(RecognizerIntent.EXTRA_PREFER_OFFLINE, true)
                putExtra(RecognizerIntent.EXTRA_MAX_RESULTS, 1)
                putExtra(RecognizerIntent.EXTRA_AUDIO_SOURCE, source)
                putExtra(RecognizerIntent.EXTRA_AUDIO_SOURCE_CHANNEL_COUNT, 1)
                putExtra(
                    RecognizerIntent.EXTRA_AUDIO_SOURCE_ENCODING,
                    AudioFormat.ENCODING_PCM_16BIT,
                )
                putExtra(
                    RecognizerIntent.EXTRA_AUDIO_SOURCE_SAMPLING_RATE,
                    WavPcm.TARGET_SAMPLE_RATE,
                )
                putExtra(
                    RecognizerIntent.EXTRA_SEGMENTED_SESSION,
                    RecognizerIntent.EXTRA_AUDIO_SOURCE,
                )
            }
        try {
            recognizer.startListening(intent)
        } catch (error: SecurityException) {
            finish(SpeechTranscribeException("Could not start speech recognition", error))
        } catch (error: IllegalStateException) {
            finish(SpeechTranscribeException("Could not start speech recognition", error))
        }
    }

    private fun createRecognizer(onDevice: Boolean): SpeechRecognizer {
        if (onDevice && Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
            return SpeechRecognizer.createOnDeviceSpeechRecognizer(context)
        }
        if (!SpeechRecognizer.isRecognitionAvailable(context)) {
            throw SpeechTranscribeException("Speech recognition is not available")
        }
        return SpeechRecognizer.createSpeechRecognizer(context)
    }

    companion object {
        const val LANGUAGE: String = "ru-RU"
        private const val BYTES_PER_SAMPLE = 2
        private const val MIN_TIMEOUT_MS = 30_000L
        private const val TIMEOUT_FACTOR = 3L
        private const val TIMEOUT_PAD_MS = 15_000L

        fun errorMessage(error: Int): String = when (error) {
            SpeechRecognizer.ERROR_AUDIO -> "Microphone error during recognition"

            SpeechRecognizer.ERROR_CLIENT -> "Speech recognition client error"

            SpeechRecognizer.ERROR_INSUFFICIENT_PERMISSIONS ->
                "Microphone permission is required to recognize speech"

            SpeechRecognizer.ERROR_NETWORK,
            SpeechRecognizer.ERROR_NETWORK_TIMEOUT,
            -> "On-device speech recognition needs a downloaded language pack"

            SpeechRecognizer.ERROR_NO_MATCH -> "Speech was not recognized"

            SpeechRecognizer.ERROR_RECOGNIZER_BUSY -> "Speech recognizer is busy"

            SpeechRecognizer.ERROR_SERVER -> "Speech recognition service error"

            SpeechRecognizer.ERROR_SPEECH_TIMEOUT -> "No speech detected"

            else -> "Speech recognition failed"
        }
    }
}
