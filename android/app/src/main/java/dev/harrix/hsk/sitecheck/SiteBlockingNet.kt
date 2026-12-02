package dev.harrix.hsk.sitecheck

import java.net.Inet4Address
import java.net.InetAddress

/** IP helpers shared by site-blocking probes and classification. */
internal object SiteBlockingNet {
    private val blockPageMarkers =
        listOf(
            "роскомнадзор",
            "доступ ограничен",
            "сайт заблокирован",
            "access denied",
            "blocked by",
        )

    // Cloudflare published IPv4 ranges (fallback subset used by desktop too).
    private val cloudflareCidrs =
        listOf(
            "173.245.48.0/20",
            "103.21.244.0/22",
            "103.22.200.0/22",
            "103.31.4.0/22",
            "141.101.64.0/18",
            "108.162.192.0/18",
            "190.93.240.0/20",
            "188.114.96.0/20",
            "197.234.240.0/22",
            "198.41.128.0/17",
            "162.158.0.0/15",
            "104.16.0.0/13",
            "104.24.0.0/14",
            "172.64.0.0/13",
            "131.0.72.0/22",
        ).map(::parseCidr)

    fun isGlobal(ip: String): Boolean = try {
        val address = InetAddress.getByName(ip)
        !address.isAnyLocalAddress &&
            !address.isLoopbackAddress &&
            !address.isLinkLocalAddress &&
            !address.isSiteLocalAddress &&
            !address.isMulticastAddress
    } catch (_: Exception) {
        false
    }

    fun isCloudflare(ip: String): Boolean {
        val address = runCatching { InetAddress.getByName(ip) }.getOrNull() as? Inet4Address ?: return false
        val value = addressToInt(address)
        return cloudflareCidrs.any { cidr -> value and cidr.mask == cidr.network }
    }

    fun tcpError(error: Exception): String {
        val text = (error.message ?: error.javaClass.simpleName).lowercase()
        return when {
            "refus" in text || "ECONNREFUSED" in text -> "refused"
            "unreachable" in text || "ENETUNREACH" in text || "EHOSTUNREACH" in text -> "unreachable"
            "timed out" in text || "timeout" in text -> "timeout"
            "reset" in text -> "reset"
            else -> "other"
        }
    }

    fun tlsError(error: Exception): String {
        val text = (error.message ?: error.javaClass.simpleName).lowercase()
        return when {
            "cert" in text || "trust" in text || "hostname" in text -> "certificate"
            "timed out" in text || "timeout" in text -> "timeout"
            "reset" in text -> "reset"
            "protocol" in text || "handshake" in text -> "protocol"
            else -> "other"
        }
    }

    fun headerValue(
        headers: String,
        name: String,
    ): String {
        val prefix = "${name.lowercase()}:"
        for (line in headers.split("\r\n")) {
            if (line.lowercase().startsWith(prefix)) {
                return line.substringAfter(":").trim()
            }
        }
        return ""
    }

    fun extractCfError(body: String): String? {
        val lower = body.lowercase()
        if (blockPageMarkers.any { it in lower }) {
            return "blockpage"
        }
        if ("cf-browser-verification" in lower || "just a moment" in lower || "challenge-platform" in lower) {
            return "challenge"
        }
        val match = Regex("""error\s*(?:code)?[:\s]+(\d{3,4})""", RegexOption.IGNORE_CASE).find(body)
        return match?.groupValues?.getOrNull(1)
    }

    private fun parseCidr(cidr: String): SiteCidr {
        val (base, bitsText) = cidr.split("/", limit = 2)
        val bits = bitsText.toInt()
        val network = addressToInt(InetAddress.getByName(base) as Inet4Address)
        val mask = if (bits == 0) 0 else -1 shl (32 - bits)
        return SiteCidr(network = network and mask, mask = mask)
    }

    private fun addressToInt(address: Inet4Address): Int {
        val bytes = address.address
        return (bytes[0].toInt() and 0xff shl 24) or
            (bytes[1].toInt() and 0xff shl 16) or
            (bytes[2].toInt() and 0xff shl 8) or
            (bytes[3].toInt() and 0xff)
    }
}
