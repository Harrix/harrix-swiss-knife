package dev.harrix.hsk.sitecheck

/** Classifies probe facts and formats the human-readable report. */
internal object SiteBlockingClassify {
    private const val StatusOk = 200
    private const val StatusRedirect = 400
    private val cfPolicy = setOf("1003", "1006", "1007", "1008", "1010", "1015", "1020")
    private val cfOrigin = setOf("520", "521", "522", "523", "524", "525", "526")

    fun classify(facts: SiteBlockingFacts): Triple<String, String, String> {
        if (facts.dnsMismatch) {
            val opened =
                facts.connects.any { probe ->
                    probe.tcpOk && probe.httpStatus != null &&
                        probe.httpStatus in StatusOk until StatusRedirect
                }
            val summary =
                if (opened) {
                    "System DNS returned a different address from public DNS (Google DoH). " +
                        "The site answers on the public address, so the server is reachable. " +
                        "Name resolution on this phone or network is what fails."
                } else {
                    "System DNS does not match public DNS (Google DoH). " +
                        "An app that uses system DNS may never ask the real address of the site."
                }
            return Triple("dns", "DNS", summary)
        }
        if (facts.connects.isEmpty()) {
            val summary =
                if (facts.controlDnsOk == false) {
                    "The name does not resolve, and the control host ${SiteBlockingProbes.ControlHost} also fails DNS. " +
                        "This looks like a general DNS or network outage."
                } else {
                    "No usable address was found for ${facts.host}."
                }
            return Triple("no_address", "No address", summary)
        }
        if (facts.connects.none { it.tcpOk }) {
            return classifyTcpFailed(facts)
        }
        return classifyTcpOk(facts)
    }

    fun formatReport(
        facts: SiteBlockingFacts,
        level: String,
        summary: String,
    ): String {
        val lines = mutableListOf<String>()
        lines += "Check from this phone. It describes blocking only on this network."
        lines += "Address: ${facts.url}"
        lines += "Name: ${facts.host}, port ${facts.port}"
        lines += ""
        lines += "Level: $level"
        lines += summary
        lines += ""
        lines += "DNS"
        lines += "- System: ${formatIps(facts.systemIps)}"
        lines += "- dns.google DoH: ${formatIps(facts.dohIps)}"
        lines +=
            "Cloudflare: " +
            when {
                facts.connects.any { it.onCloudflare } -> "yes"
                facts.connects.isEmpty() && facts.systemIps.isEmpty() && facts.dohIps.isEmpty() -> "unknown"
                else -> "no"
            }
        lines += ""
        lines += "Connections"
        if (facts.connects.isEmpty()) {
            lines += "- Not run"
        } else {
            facts.connects.forEach { lines += "- ${formatProbe(it)}" }
        }
        lines += ""
        lines += "Route"
        lines += "- Not run on Android"
        lines += ""
        lines += "Control ${SiteBlockingProbes.ControlHost}"
        if (facts.controlDnsOk == null && facts.controlTcpOk == null) {
            lines += "- Not needed"
        } else {
            lines +=
                "- DNS: ${yesNo(facts.controlDnsOk)}, TCP 443: ${yesNo(facts.controlTcpOk)}"
        }
        return lines.joinToString("\n")
    }

    private fun classifyTcpFailed(facts: SiteBlockingFacts): Triple<String, String, String> {
        if (facts.controlTcpOk == false) {
            return Triple(
                "offline",
                "No internet",
                "TCP to ${facts.host} and to ${SiteBlockingProbes.ControlHost} does not open. " +
                    "This is a general loss of internet, not a block of one site.",
            )
        }
        val errors = facts.connects.mapNotNull { it.tcpError }.toSet()
        if (errors == setOf("refused")) {
            return Triple(
                "refused",
                "Port closed",
                "The address resolves and the host refuses the connection. " +
                    "The port is closed on the server or on a filter in front of it.",
            )
        }
        val cloudflare = facts.connects.any { it.onCloudflare }
        var summary =
            "The name resolves, but TCP to the address does not open, and the control site is reachable. " +
                "This looks like filtering of the IP or of port 443."
        if (cloudflare) {
            summary +=
                " The addresses are in the Cloudflare network: the path to Cloudflare is cut, " +
                "not the origin server by itself."
        }
        return Triple("ip", "Address network", summary)
    }

    private fun classifyTcpOk(facts: SiteBlockingFacts): Triple<String, String, String> {
        val probes = facts.connects
        if (probes.any { it.tlsError == "certificate" && httpOk(it) }) {
            return Triple(
                "intercept",
                "Local HTTPS intercept",
                "The site certificate did not match, but the page still arrived over unverified TLS. " +
                    "A local HTTPS intercept is on the path: antivirus, VPN, or a proxy.",
            )
        }
        if (probes.any { it.tlsOk && httpOk(it) && it.cfError != "blockpage" }) {
            val where =
                if (probes.any { it.onCloudflare || it.cfRay }) {
                    "through Cloudflare"
                } else {
                    "directly"
                }
            return Triple(
                "reachable",
                "Site opens",
                "The site opens from this phone $where. No block is visible on this network.",
            )
        }
        if (probes.any { !it.checkedTls && it.tcpOk && httpOk(it) }) {
            return Triple(
                "reachable",
                "Site opens",
                "An HTTP 2xx or 3xx response arrived. No block is visible on this network.",
            )
        }
        if (probes.any { it.tlsOk && it.cfError == "blockpage" }) {
            return Triple(
                "block_page",
                "Block page",
                "The response body is a block page. It came from the node that finished TLS.",
            )
        }
        if (probes.any(::sniFiltered)) {
            return Triple(
                "sni",
                "TLS name filter",
                "TCP opens, TLS with the site name breaks, and TLS with a different name " +
                    "to the same IP succeeds. This is a filter on the TLS name (SNI).",
            )
        }
        if (probes.any { it.cfError in cfOrigin }) {
            return Triple(
                "origin",
                "Origin server",
                "The connection reaches Cloudflare, and a 520-526 code means Cloudflare could not " +
                    "reach the origin server.",
            )
        }
        if (probes.any { it.cfError in cfPolicy || it.cfError in setOf("challenge", "blocked") }) {
            return Triple(
                "cloudflare",
                "Cloudflare policy",
                "The request reached Cloudflare, and Cloudflare refused it or showed a challenge.",
            )
        }
        return Triple(
            "tls",
            "TLS / HTTP",
            "TCP opens, but TLS or HTTP does not complete cleanly from this phone.",
        )
    }

    private fun formatIps(ips: List<String>): String = if (ips.isEmpty()) {
        "no answer"
    } else {
        ips.joinToString()
    }

    private fun formatProbe(probe: SiteConnectProbe): String {
        val parts = mutableListOf(probe.ip)
        if (probe.onCloudflare) {
            parts += "Cloudflare"
        }
        parts += if (probe.tcpOk) "TCP ok" else "TCP ${probe.tcpError ?: "fail"}"
        if (probe.checkedTls) {
            when {
                probe.tlsOk -> parts += "TLS ok"
                probe.tlsError == "certificate" -> parts += "TLS certificate replaced"
                probe.tlsError != null -> parts += "TLS ${probe.tlsError}"
            }
            when (probe.decoyTlsOk) {
                true -> parts += "other SNI succeeds"
                false -> parts += "other SNI fails"
                null -> Unit
            }
        }
        probe.httpStatus?.let { parts += "HTTP $it" }
        if (probe.cfRay) {
            parts += "cf-ray"
        }
        probe.cfError?.let { parts += "hint $it" }
        probe.server?.let { parts += "server $it" }
        return parts.joinToString(", ")
    }

    private fun httpOk(probe: SiteConnectProbe): Boolean = probe.httpStatus != null && probe.httpStatus in StatusOk until StatusRedirect

    private fun sniFiltered(probe: SiteConnectProbe): Boolean = probe.tcpOk &&
        probe.checkedTls &&
        !probe.tlsOk &&
        probe.tlsError in setOf("timeout", "reset", "protocol") &&
        probe.decoyTlsOk == true

    private fun yesNo(value: Boolean?): String = when (value) {
        true -> "yes"
        false -> "no"
        null -> "unknown"
    }
}
