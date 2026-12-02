package dev.harrix.hsk.sitecheck

/**
 * Measures where a URL stops opening from this phone.
 *
 * Compares system DNS with Google DoH, then TCP / TLS / HTTP (including a decoy SNI),
 * and a control host. Traceroute is skipped on Android.
 */
object SiteBlockingAnalyzer {
    fun analyze(url: String = DEFAULT_SITE_URL): SiteBlockingReport {
        val checkedAtMs = System.currentTimeMillis()
        val started = System.nanoTime()
        val target =
            SiteBlockingProbes.parseTarget(url)
                ?: return SiteBlockingReport(
                    url = SiteAvailabilityProbe.normalizeUrl(url),
                    host = "",
                    port = 443,
                    reachable = false,
                    level = "Invalid URL",
                    summary = "The URL could not be parsed.",
                    reportText = "Invalid URL: ${url.trim()}",
                    dnsAddresses = emptyList(),
                    httpStatus = null,
                    latencyMs = null,
                    errorMessage = "Invalid URL",
                    checkedAtMs = checkedAtMs,
                )

        val systemIps = SiteBlockingProbes.systemDns(target.host)
        val dohIps = SiteBlockingProbes.dohDns(target.host)
        val dnsMismatch = SiteBlockingProbes.dnsMismatch(systemIps, dohIps)
        val probeIps = SiteBlockingProbes.probeAddresses(systemIps, dohIps)
        val connects =
            if (target.scheme == "https" && target.port == 443) {
                probeIps.map { SiteBlockingProbes.connectHttps(it, target.host) }
            } else {
                probeIps.map { SiteBlockingProbes.connectTcpOnly(it, target.port) }
            }
        val needControl = connects.isEmpty() || connects.none { it.tcpOk }
        val control =
            if (needControl) {
                SiteBlockingProbes.controlProbe()
            } else {
                null to null
            }
        val facts =
            SiteBlockingFacts(
                url = target.url,
                host = target.host,
                port = target.port,
                systemIps = systemIps,
                dohIps = dohIps,
                dnsMismatch = dnsMismatch,
                connects = connects,
                controlDnsOk = control.first,
                controlTcpOk = control.second,
            )
        val (code, level, summary) = SiteBlockingClassify.classify(facts)
        val reportText = SiteBlockingClassify.formatReport(facts, level, summary)
        val latencyMs = (System.nanoTime() - started) / 1_000_000L
        val bestHttp = connects.mapNotNull { it.httpStatus }.minOrNull()
        val reachable = code == "reachable"
        return SiteBlockingReport(
            url = target.url,
            host = target.host,
            port = target.port,
            reachable = reachable,
            level = level,
            summary = summary,
            reportText = reportText,
            dnsAddresses = (systemIps + dohIps).distinct(),
            httpStatus = bestHttp,
            latencyMs = latencyMs,
            errorMessage = if (reachable) null else summary,
            checkedAtMs = checkedAtMs,
        )
    }
}
