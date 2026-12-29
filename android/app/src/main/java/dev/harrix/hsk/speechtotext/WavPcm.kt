package dev.harrix.hsk.speechtotext

import java.io.File
import java.io.IOException
import java.io.RandomAccessFile
import java.nio.ByteBuffer
import java.nio.ByteOrder
import kotlin.math.max
import kotlin.math.min
import kotlin.math.roundToInt

/** PCM helpers for feeding recorded WAV files to on-device speech recognition. */
object WavPcm {
    const val TARGET_SAMPLE_RATE: Int = 16_000
    private const val WAV_HEADER_MIN = 44
    private const val BYTES_PER_SAMPLE = 2

    data class MonoPcm(
        val sampleRate: Int,
        val samples: ByteArray,
    )

    fun readMono16(file: File): MonoPcm {
        if (!file.isFile || file.length() < WAV_HEADER_MIN) {
            throw IOException("Recording file missing")
        }
        RandomAccessFile(file, "r").use { raf ->
            val layout = readLayout(raf)
            raf.seek(layout.dataOffset)
            val raw = ByteArray(layout.dataSize)
            raf.readFully(raw)
            val mono = if (layout.channels == 1) raw else downmix(raw, layout.channels)
            return MonoPcm(sampleRate = layout.sampleRate, samples = mono)
        }
    }

    fun to16kHzMono(file: File): ByteArray {
        val wav = readMono16(file)
        return resampleMono16(wav.samples, wav.sampleRate, TARGET_SAMPLE_RATE)
    }

    fun writePcmFile(
        pcm: ByteArray,
        target: File,
    ): File {
        target.outputStream().use { output ->
            output.write(pcm)
        }
        return target
    }

    private data class WavLayout(
        val sampleRate: Int,
        val channels: Int,
        val dataOffset: Long,
        val dataSize: Int,
    )

    private fun readLayout(raf: RandomAccessFile): WavLayout {
        val header = ByteArray(12)
        raf.readFully(header)
        val riff = String(header, 0, 4, Charsets.US_ASCII)
        val wave = String(header, 8, 4, Charsets.US_ASCII)
        if (riff != "RIFF" || wave != "WAVE") {
            throw IOException("Recording is not a WAV file")
        }
        var sampleRate = 0
        var channels = 0
        var dataOffset = -1L
        var dataSize = 0
        while (raf.filePointer + 8 <= raf.length()) {
            val chunk = readChunk(raf)
            if (chunk.id == "fmt ") {
                sampleRate = chunk.sampleRate
                channels = chunk.channels
            } else if (chunk.id == "data") {
                dataOffset = chunk.start
                dataSize = chunk.size
            }
            raf.seek(chunk.next.coerceAtMost(raf.length()))
            if (dataOffset >= 0 && sampleRate > 0) {
                break
            }
        }
        if (!layoutComplete(sampleRate, channels, dataOffset, dataSize)) {
            throw IOException("Recording WAV header is incomplete")
        }
        return WavLayout(
            sampleRate = sampleRate,
            channels = channels,
            dataOffset = dataOffset,
            dataSize = dataSize,
        )
    }

    private data class WavChunk(
        val id: String,
        val start: Long,
        val size: Int,
        val next: Long,
        val sampleRate: Int = 0,
        val channels: Int = 0,
    )

    private fun readChunk(raf: RandomAccessFile): WavChunk {
        val chunkIdBytes = ByteArray(4)
        raf.readFully(chunkIdBytes)
        val chunkId = String(chunkIdBytes, Charsets.US_ASCII)
        val chunkSize = readIntLe(raf)
        val chunkStart = raf.filePointer
        var sampleRate = 0
        var channels = 0
        if (chunkId == "fmt ") {
            val audioFormat = readShortLe(raf).toInt()
            channels = readShortLe(raf).toInt()
            sampleRate = readIntLe(raf)
            raf.skipBytes(6)
            val bitsPerSample = readShortLe(raf).toInt()
            if (audioFormat != 1 || bitsPerSample != 16) {
                throw IOException("Recording WAV must be 16-bit PCM")
            }
        }
        return WavChunk(
            id = chunkId,
            start = chunkStart,
            size = chunkSize,
            next = chunkStart + chunkSize + (chunkSize and 1),
            sampleRate = sampleRate,
            channels = channels,
        )
    }

    private fun layoutComplete(
        sampleRate: Int,
        channels: Int,
        dataOffset: Long,
        dataSize: Int,
    ): Boolean = sampleRate > 0 && channels > 0 && dataOffset >= 0 && dataSize > 0

    private fun downmix(
        interleaved: ByteArray,
        channels: Int,
    ): ByteArray {
        val frameBytes = channels * BYTES_PER_SAMPLE
        val frames = interleaved.size / frameBytes
        val mono = ByteArray(frames * BYTES_PER_SAMPLE)
        val src = ByteBuffer.wrap(interleaved).order(ByteOrder.LITTLE_ENDIAN)
        val dst = ByteBuffer.wrap(mono).order(ByteOrder.LITTLE_ENDIAN)
        repeat(frames) {
            var sum = 0
            repeat(channels) { sum += src.short.toInt() }
            dst.putShort((sum / channels).toShort())
        }
        return mono
    }

    private fun resampleMono16(
        pcm: ByteArray,
        fromRate: Int,
        toRate: Int,
    ): ByteArray {
        if (fromRate <= 0 || toRate <= 0 || fromRate == toRate) {
            return pcm
        }
        val srcSamples = pcm.size / BYTES_PER_SAMPLE
        if (srcSamples <= 1) {
            return pcm
        }
        val dstSamples = max(1, (srcSamples.toLong() * toRate / fromRate).toInt())
        val src = ShortArray(srcSamples)
        ByteBuffer.wrap(pcm).order(ByteOrder.LITTLE_ENDIAN).asShortBuffer().get(src)
        val dst = ByteArray(dstSamples * BYTES_PER_SAMPLE)
        val out = ByteBuffer.wrap(dst).order(ByteOrder.LITTLE_ENDIAN)
        val step = fromRate.toDouble() / toRate
        for (i in 0 until dstSamples) {
            val position = i * step
            val i0 = position.toInt().coerceIn(0, src.lastIndex)
            val i1 = min(i0 + 1, src.lastIndex)
            val frac = position - i0
            val sample = src[i0] * (1.0 - frac) + src[i1] * frac
            out.putShort(
                sample
                    .roundToInt()
                    .coerceIn(Short.MIN_VALUE.toInt(), Short.MAX_VALUE.toInt())
                    .toShort(),
            )
        }
        return dst
    }

    private fun readIntLe(raf: RandomAccessFile): Int {
        val bytes = ByteArray(4)
        raf.readFully(bytes)
        return ByteBuffer.wrap(bytes).order(ByteOrder.LITTLE_ENDIAN).int
    }

    private fun readShortLe(raf: RandomAccessFile): Short {
        val bytes = ByteArray(2)
        raf.readFully(bytes)
        return ByteBuffer.wrap(bytes).order(ByteOrder.LITTLE_ENDIAN).short
    }
}
