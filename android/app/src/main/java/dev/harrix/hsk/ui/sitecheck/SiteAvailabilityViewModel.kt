package dev.harrix.hsk.ui.sitecheck

import android.app.Application
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import dev.harrix.hsk.sitecheck.DEFAULT_SITE_URL
import dev.harrix.hsk.sitecheck.SiteAvailabilityProbe
import dev.harrix.hsk.sitecheck.SiteProbeResult
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

/** UI phase for the harrix.dev site check screen. */
sealed class SiteAvailabilityUiState {
    data object Loading : SiteAvailabilityUiState()

    data class Ready(
        val result: SiteProbeResult,
    ) : SiteAvailabilityUiState()
}

/**
 * Runs DNS + HTTPS probes for [DEFAULT_SITE_URL] (or a custom URL).
 */
class SiteAvailabilityViewModel(
    application: Application,
) : AndroidViewModel(application) {
    var url by mutableStateOf(DEFAULT_SITE_URL)
        private set

    var uiState by mutableStateOf<SiteAvailabilityUiState>(SiteAvailabilityUiState.Loading)
        private set

    init {
        refresh()
    }

    fun updateUrl(value: String) {
        url = value
    }

    fun refresh() {
        val target = url
        viewModelScope.launch {
            uiState = SiteAvailabilityUiState.Loading
            val result =
                withContext(Dispatchers.IO) {
                    SiteAvailabilityProbe.probe(target)
                }
            url = result.url
            uiState = SiteAvailabilityUiState.Ready(result)
        }
    }
}
