package dev.harrix.hsk.visitedplaces

/** One MediaStore image that contributed to a photos-layer geohash cell. */
data class PhotoHit(
    val mediaId: Long,
    val cellId: String,
    val takenMs: Long,
)
