package dev.harrix.hsk.visitedplaces

/** Origin of a visited-cell row; kept separate for map layer toggles. */
enum class VisitSource(
    val storageKey: String,
) {
    Live("live"),
    Photos("photos"),
    Google("google"),
    ;

    companion object {
        fun fromStorageKey(key: String): VisitSource = entries.firstOrNull { it.storageKey == key } ?: Live
    }
}
