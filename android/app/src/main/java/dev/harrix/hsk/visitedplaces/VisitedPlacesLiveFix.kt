package dev.harrix.hsk.visitedplaces

import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow

/** Latest raw GPS sample for the current-location map layer. */
data class RawLiveFix(
    val latitude: Double,
    val longitude: Double,
    val accuracyMeters: Float?,
    val bearingDegrees: Float?,
    val timeMs: Long,
)

/** Process-wide latest raw fix from tracking or the visible map screen. */
object VisitedPlacesLiveFixBus {
    private val mutableLatest = MutableStateFlow<RawLiveFix?>(null)
    val latest: StateFlow<RawLiveFix?> = mutableLatest.asStateFlow()

    fun publish(fix: RawLiveFix) {
        mutableLatest.value = fix
    }
}
