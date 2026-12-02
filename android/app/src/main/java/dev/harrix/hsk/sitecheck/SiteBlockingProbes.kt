package dev.harrix.hsk.sitecheck

import okhttp3.OkHttpClient
import okhttp3.Request
import org.json.JSONArray
import org.json.JSONObject
import java.io.IOException
import java.net.InetAddress
import java.net.InetSocketAddress
import java.net.Socket
import java.net.URI
import java.net.UnknownHostException
import java.security.SecureRandom
import java.security.cert.X509Certificate
import java.util.concurrent.TimeUnit
import javax.net.ssl.SSLContext
import javax.net.ssl.SSLSocket
import javax.net.ssl.SSLSocketFactory
import javax.net.ssl.X509TrustManager

/** DNS / TCP / TLS probes used by [SiteBlockingAnalyzer]. */
internal object SiteBlockingProbes {
    const val ControlHost = "example.com"
    private const val DecoySni = "example.com"
    private const val DohUrl = "https://dns.google/resolve"
    private const val UserAgent = "Harrix-Swiss-Knife/1.0 (Android site check)"
    private const val MaxProbeIps = 4
    private const val TcpTimeoutMs = 3_500
    private const val HttpTimeoutMs = 4_000
    private const val HttpReadLimit = 8_192
    private const val CfOriginMin = 520
    private const val CfOriginMax = 526

    private val httpClient: OkHttpClient by lazy {
        OkHttpClient
            .Builder()
            .connectTimeout(6, TimeUnit.SECONDS)
            .readTimeout(6, TimeUnit.SECONDS)
            .callTimeout(8, TimeUnit.SECONDS)
            .followRedirects(true)
            .build()
    }

    private val trustAllManager =
        object : X509TrustManager {
            override fun checkClientTrusted(
                chain: Array<X509Certificate>,
                authType: String,
            ) = Unit

            override fun checkServerTrusted(
                chain: Array<X509Certificate>,
                authType: String,
            ) = Unit

            override fun getAcceptedIssuers(): Array<X509Certificate> = emptyArray()
        }

    fun parseTarget(raw: String): SiteBlockingTarget? {
        val normalized = SiteAvailabilityProbe.normalizeUrl(raw)
        val uri = runCatching { URI(normalized) }.getOrNull() ?: return null
        val host = uri.host?.takeIf { it.isNotBlank() } ?: return null
        val scheme = (uri.scheme ?: "https").lowercase()
        val port =
            when {
                uri.port > 0 -> uri.port
                scheme == "http" -> 80
                else -> 443
            }
        return SiteBlockingTarget(url = normalized, host = host, port = port, scheme = scheme)
    }

    fun systemDns(host: String): List<String> = try {
        InetAddress
            .getAllByName(host)
            .mapNotNull { it.hostAddress }
            .distinct()
    } catch (_: UnknownHostException) {
        emptyList()
    }

    fun dohDns(host: String): List<String> {
        val request =
            Request
                .Builder()
                .url("$DohUrl?name=$host&type=A")
                .header("Accept", "application/dns-json")
                .header("User-Agent", UserAgent)
                .get()
                .build()
        return try {
            httpClient.newCall(request).execute().use { response ->
                if (!response.isSuccessful) {
                    return emptyList()
                }
                val body = response.body?.string().orEmpty()
                val answers = JSONObject(body).optJSONArray("Answer") ?: return emptyList()
                parseDohAnswers(answers)
            }
        } catch (_: IOException) {
            emptyList()
        } catch (_: org.json.JSONException) {
            emptyList()
        }
    }

    fun dnsMismatch(
        systemIps: List<String>,
        publicIps: List<String>,
    ): Boolean {
        val systemGlobal = systemIps.filter(SiteBlockingNet::isGlobal).toSet()
        val publicGlobal = publicIps.filter(SiteBlockingNet::isGlobal).toSet()
        if (systemIps.isNotEmpty() && systemGlobal.isEmpty() && publicGlobal.isEmpty()) {
            return true
        }
        if (publicGlobal.isNotEmpty() && systemGlobal.isEmpty()) {
            return true
        }
        if (systemGlobal.isNotEmpty() && publicGlobal.isNotEmpty() && systemGlobal.intersect(publicGlobal).isEmpty()) {
            val combined = systemGlobal + publicGlobal
            return combined.any { !SiteBlockingNet.isCloudflare(it) }
        }
        return false
    }

    fun probeAddresses(
        systemIps: List<String>,
        publicIps: List<String>,
    ): List<String> {
        val ordered = LinkedHashSet<String>()
        for (
        ip in systemIps.filter(SiteBlockingNet::isGlobal) +
            publicIps.filter(SiteBlockingNet::isGlobal) +
            systemIps.filterNot(SiteBlockingNet::isGlobal)
        ) {
            ordered += ip
            if (ordered.size >= MaxProbeIps) {
                break
            }
        }
        return ordered.toList()
    }

    fun connectTcpOnly(
        ip: String,
        port: Int,
    ): SiteConnectProbe {
        val onCf = SiteBlockingNet.isCloudflare(ip)
        return try {
            Socket().use { socket ->
                socket.connect(InetSocketAddress(ip, port), TcpTimeoutMs)
                SiteConnectProbe(ip = ip, onCloudflare = onCf, tcpOk = true)
            }
        } catch (error: IOException) {
            SiteConnectProbe(ip = ip, onCloudflare = onCf, tcpError = SiteBlockingNet.tcpError(error))
        }
    }

    fun connectHttps(
        ip: String,
        host: String,
    ): SiteConnectProbe {
        val onCf = SiteBlockingNet.isCloudflare(ip)
        val verifiedSocket =
            try {
                openTcp(ip, 443)
            } catch (error: IOException) {
                return SiteConnectProbe(
                    ip = ip,
                    onCloudflare = onCf,
                    tcpError = SiteBlockingNet.tcpError(error),
                )
            }
        val verified =
            try {
                tlsHttp(verifiedSocket, host, verify = true)
            } finally {
                runCatching { verifiedSocket.close() }
            }
        if (verified.tlsOk) {
            return SiteConnectProbe(
                ip = ip,
                onCloudflare = onCf,
                tcpOk = true,
                checkedTls = true,
                tlsOk = true,
                httpStatus = verified.status,
                cfRay = verified.cfRay,
                cfError = verified.cfError,
                server = verified.server,
            )
        }
        return connectHttpsUnverified(ip, host, onCf, verified)
    }

    fun controlProbe(): Pair<Boolean, Boolean> {
        val ips = systemDns(ControlHost).ifEmpty { dohDns(ControlHost) }
        val dnsOk = ips.any(SiteBlockingNet::isGlobal)
        val tcpOk =
            ips.filter(SiteBlockingNet::isGlobal).any { ip ->
                runCatching {
                    Socket().use { socket ->
                        socket.connect(InetSocketAddress(ip, 443), TcpTimeoutMs)
                    }
                }.isSuccess
            }
        return dnsOk to tcpOk
    }

    private fun connectHttpsUnverified(
        ip: String,
        host: String,
        onCf: Boolean,
        verified: SiteTlsHttp,
    ): SiteConnectProbe {
        val unverifiedSocket =
            try {
                openTcp(ip, 443)
            } catch (error: IOException) {
                return SiteConnectProbe(
                    ip = ip,
                    onCloudflare = onCf,
                    tcpOk = true,
                    checkedTls = true,
                    tlsError = verified.tlsError ?: SiteBlockingNet.tcpError(error),
                )
            }
        val unverified =
            try {
                tlsHttp(unverifiedSocket, host, verify = false)
            } finally {
                runCatching { unverifiedSocket.close() }
            }
        val decoy =
            if (!unverified.tlsOk && unverified.tlsError in setOf("timeout", "reset", "protocol")) {
                decoyTls(ip)
            } else {
                null
            }
        return SiteConnectProbe(
            ip = ip,
            onCloudflare = onCf,
            tcpOk = true,
            checkedTls = true,
            tlsOk = unverified.tlsOk,
            tlsError =
            when {
                unverified.tlsOk -> "certificate"
                else -> unverified.tlsError ?: verified.tlsError
            },
            decoyTlsOk = decoy,
            httpStatus = unverified.status,
            cfRay = unverified.cfRay,
            cfError = unverified.cfError,
            server = unverified.server,
        )
    }

    private fun parseDohAnswers(answers: JSONArray): List<String> = (0 until answers.length())
        .mapNotNull { index ->
            val item = answers.optJSONObject(index) ?: return@mapNotNull null
            if (item.optInt("type") != 1) {
                return@mapNotNull null
            }
            item.optString("data").trim().takeIf { it.isNotEmpty() }
        }.distinct()

    private fun openTcp(
        ip: String,
        port: Int,
    ): Socket = Socket().also { it.connect(InetSocketAddress(ip, port), TcpTimeoutMs) }

    private fun tlsHttp(
        bare: Socket,
        host: String,
        verify: Boolean,
    ): SiteTlsHttp = try {
        val sslSocket =
            if (verify) {
                val factory = SSLSocketFactory.getDefault() as SSLSocketFactory
                factory.createSocket(bare, host, 443, true) as SSLSocket
            } else {
                val context = SSLContext.getInstance("TLS")
                context.init(null, arrayOf(trustAllManager), SecureRandom())
                context.socketFactory.createSocket(bare, host, 443, true) as SSLSocket
            }
        sslSocket.soTimeout = HttpTimeoutMs
        sslSocket.startHandshake()
        val request =
            "GET / HTTP/1.1\r\n" +
                "Host: $host\r\n" +
                "User-Agent: $UserAgent\r\n" +
                "Accept: */*\r\n" +
                "Connection: close\r\n\r\n"
        sslSocket.getOutputStream().write(request.toByteArray(Charsets.US_ASCII))
        sslSocket.getOutputStream().flush()
        val bytes = ByteArray(HttpReadLimit)
        val read = sslSocket.getInputStream().read(bytes)
        val text = if (read > 0) String(bytes, 0, read, Charsets.UTF_8) else ""
        val head = text.substringBefore("\r\n\r\n")
        val body = text.substringAfter("\r\n\r\n", "")
        val status =
            Regex("""^HTTP/\d+(?:\.\d+)?\s+(\d{3})""")
                .find(head)
                ?.groupValues
                ?.getOrNull(1)
                ?.toIntOrNull()
        val server = SiteBlockingNet.headerValue(head, "server")
        val cfRay = SiteBlockingNet.headerValue(head, "cf-ray").isNotEmpty()
        var cfError = SiteBlockingNet.extractCfError(body.ifEmpty { text })
        if (cfError == null && status != null && status in CfOriginMin..CfOriginMax) {
            cfError = status.toString()
        }
        SiteTlsHttp(
            tlsOk = true,
            status = status,
            server = server.ifEmpty { null },
            cfRay = cfRay,
            cfError = cfError,
        )
    } catch (error: IOException) {
        SiteTlsHttp(tlsOk = false, tlsError = SiteBlockingNet.tlsError(error))
    } catch (error: javax.net.ssl.SSLException) {
        SiteTlsHttp(tlsOk = false, tlsError = SiteBlockingNet.tlsError(error))
    }

    private fun decoyTls(ip: String): Boolean {
        val bare =
            try {
                Socket().also { it.connect(InetSocketAddress(ip, 443), TcpTimeoutMs) }
            } catch (_: IOException) {
                return false
            }
        return try {
            val context = SSLContext.getInstance("TLS")
            context.init(null, arrayOf(trustAllManager), SecureRandom())
            val ssl = context.socketFactory.createSocket(bare, DecoySni, 443, true) as SSLSocket
            ssl.soTimeout = HttpTimeoutMs
            ssl.startHandshake()
            true
        } catch (_: Exception) {
            false
        } finally {
            runCatching { bare.close() }
        }
    }
}
