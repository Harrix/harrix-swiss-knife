package dev.harrix.hsk.sitecheck

/** Full blocking-layer report, aligned with desktop OnCheckSiteBlocking. */
data class SiteBlockingReport(
    val url: String,
    val host: String,
    val port: Int,
    val reachable: Boolean,
    val level: String,
    val summary: String,
    val reportText: String,
    val dnsAddresses: List<String>,
    val httpStatus: Int?,
    val latencyMs: Long?,
    val errorMessage: String?,
    val checkedAtMs: Long,
)

internal data class SiteBlockingTarget(
    val url: String,
    val host: String,
    val port: Int,
    val scheme: String,
)

internal data class SiteConnectProbe(
    val ip: String,
    val onCloudflare: Boolean,
    val tcpOk: Boolean = false,
    val tcpError: String? = null,
    val checkedTls: Boolean = false,
    val tlsOk: Boolean = false,
    val tlsError: String? = null,
    val decoyTlsOk: Boolean? = null,
    val httpStatus: Int? = null,
    val cfRay: Boolean = false,
    val cfError: String? = null,
    val server: String? = null,
)

internal data class SiteBlockingFacts(
    val url: String,
    val host: String,
    val port: Int,
    val systemIps: List<String>,
    val dohIps: List<String>,
    val dnsMismatch: Boolean,
    val connects: List<SiteConnectProbe>,
    val controlDnsOk: Boolean?,
    val controlTcpOk: Boolean?,
)

internal data class SiteTlsHttp(
    val tlsOk: Boolean,
    val tlsError: String? = null,
    val status: Int? = null,
    val server: String? = null,
    val cfRay: Boolean = false,
    val cfError: String? = null,
)

internal data class SiteCidr(
    val network: Int,
    val mask: Int,
)
