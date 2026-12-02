package dev.harrix.hsk.ui.sitecheck

import android.app.Application
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import dev.harrix.hsk.sitecheck.DEFAULT_SITE_URL
import dev.harrix.hsk.sitecheck.SiteAvailabilityProbe
import dev.harrix.hsk.sitecheck.SiteBlockingAnalyzer
import dev.harrix.hsk.sitecheck.SiteBlockingReport
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

/** UI phase for the site blocking check screen. */
sealed class SiteAvailabilityUiState {
    data object Loading : SiteAvailabilityUiState()

    data class Ready(
        val result: SiteBlockingReport,
    ) : SiteAvailabilityUiState()
}

/**
 * Runs the same style of blocking-layer check as desktop OnCheckSiteBlocking
 * (DNS mismatch, TCP/TLS/HTTP, control host) for a URL.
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
                    SiteBlockingAnalyzer.analyze(target)
                }
            url = result.url.ifBlank { SiteAvailabilityProbe.normalizeUrl(target) }
            uiState = SiteAvailabilityUiState.Ready(result)
        }
    }
}
