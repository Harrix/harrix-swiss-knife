package dev.harrix.hsk.visitedplaces

/** Aggregated visit coverage for one geohash cell and source. */
data class VisitedCell(
    val cellId: String,
    val source: VisitSource,
    val lat: Double,
    val lng: Double,
    val visitCount: Int,
    val totalDwellMs: Long,
    val firstSeenMs: Long,
    val lastSeenMs: Long,
    val manual: Boolean,
)
