package dev.harrix.hsk.sitecheck

import okhttp3.OkHttpClient
import okhttp3.Request
import java.io.IOException
import java.net.InetAddress
import java.net.URI
import java.net.UnknownHostException
import java.util.concurrent.TimeUnit

/** Default site to probe from the hub utility. */
const val DEFAULT_SITE_URL: String = "https://harrix.dev/"

/** Outcome of a DNS + HTTPS availability probe. */
data class SiteProbeResult(
    val url: String,
    val host: String,
    val reachable: Boolean,
    val httpStatus: Int?,
    val latencyMs: Long?,
    val dnsAddresses: List<String>,
    val errorMessage: String?,
    val checkedAtMs: Long,
)

/**
 * Checks whether a site answers HTTPS from this device.
 *
 * Resolves DNS, then performs a short GET. Any HTTP response means the host is
 * reachable; connection/DNS failures are reported as unreachable.
 */
object SiteAvailabilityProbe {
    private const val TimeoutSec = 6L
    private const val UserAgent = "Harrix-Swiss-Knife/1.0 (Android site check)"
    private const val BodyPeekBytes = 64L

    private val client: OkHttpClient by lazy {
        OkHttpClient
            .Builder()
            .connectTimeout(TimeoutSec, TimeUnit.SECONDS)
            .readTimeout(TimeoutSec, TimeUnit.SECONDS)
            .writeTimeout(TimeoutSec, TimeUnit.SECONDS)
            .callTimeout(TimeoutSec, TimeUnit.SECONDS)
            .followRedirects(true)
            .build()
    }

    fun probe(url: String = DEFAULT_SITE_URL): SiteProbeResult {
        val checkedAtMs = System.currentTimeMillis()
        val normalized = normalizeUrl(url)
        val host =
            runCatching { URI(normalized).host }
                .getOrNull()
                ?.takeIf { it.isNotBlank() }
        if (host == null) {
            return SiteProbeResult(
                url = normalized,
                host = "",
                reachable = false,
                httpStatus = null,
                latencyMs = null,
                dnsAddresses = emptyList(),
                errorMessage = "Invalid URL",
                checkedAtMs = checkedAtMs,
            )
        }

        val dnsAddresses =
            try {
                InetAddress.getAllByName(host).mapNotNull { it.hostAddress }.distinct()
            } catch (_: UnknownHostException) {
                return SiteProbeResult(
                    url = normalized,
                    host = host,
                    reachable = false,
                    httpStatus = null,
                    latencyMs = null,
                    dnsAddresses = emptyList(),
                    errorMessage = "DNS lookup failed",
                    checkedAtMs = checkedAtMs,
                )
            }

        val request =
            Request
                .Builder()
                .url(normalized)
                .header("User-Agent", UserAgent)
                .get()
                .build()
        val started = System.nanoTime()
        return try {
            client.newCall(request).execute().use { response ->
                response.body?.source()?.request(BodyPeekBytes)
                val latencyMs = (System.nanoTime() - started) / 1_000_000L
                SiteProbeResult(
                    url = normalized,
                    host = host,
                    reachable = true,
                    httpStatus = response.code,
                    latencyMs = latencyMs,
                    dnsAddresses = dnsAddresses,
                    errorMessage = null,
                    checkedAtMs = checkedAtMs,
                )
            }
        } catch (error: IOException) {
            val latencyMs = (System.nanoTime() - started) / 1_000_000L
            SiteProbeResult(
                url = normalized,
                host = host,
                reachable = false,
                httpStatus = null,
                latencyMs = latencyMs,
                dnsAddresses = dnsAddresses,
                errorMessage = error.message?.takeIf { it.isNotBlank() } ?: error.javaClass.simpleName,
                checkedAtMs = checkedAtMs,
            )
        } catch (error: IllegalArgumentException) {
            SiteProbeResult(
                url = normalized,
                host = host,
                reachable = false,
                httpStatus = null,
                latencyMs = null,
                dnsAddresses = dnsAddresses,
                errorMessage = error.message?.takeIf { it.isNotBlank() } ?: "Invalid URL",
                checkedAtMs = checkedAtMs,
            )
        }
    }

    fun normalizeUrl(raw: String): String {
        val trimmed = raw.trim()
        if (trimmed.isEmpty()) {
            return DEFAULT_SITE_URL
        }
        return when {
            trimmed.startsWith("https://", ignoreCase = true) -> trimmed
            trimmed.startsWith("http://", ignoreCase = true) -> "https://" + trimmed.removePrefix("http://").removePrefix("HTTP://")
            else -> "https://${trimmed.trimStart('/')}"
        }
    }
}
