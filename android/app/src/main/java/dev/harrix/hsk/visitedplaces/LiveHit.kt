package dev.harrix.hsk.visitedplaces

/** One accepted Live GPS sample that contributed to a geohash cell. */
data class LiveHit(
    val id: Long,
    val cellId: String,
    val timeMs: Long,
    val manual: Boolean,
    val here: Boolean = false,
)

/** One calendar day that has at least one Live hit. */
data class LiveDaySummary(
    val dayStartMs: Long,
    val hitCount: Int,
    val cellCount: Int,
)
