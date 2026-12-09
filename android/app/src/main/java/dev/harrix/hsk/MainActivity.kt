package dev.harrix.hsk

import android.content.Intent
import android.graphics.Color
import android.net.Uri
import android.os.Bundle
import androidx.activity.SystemBarStyle
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.appcompat.app.AppCompatActivity
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import dev.harrix.hsk.dropboxsync.DropboxSyncWorker
import dev.harrix.hsk.speechtotext.SpeechToTextAskWidgetProvider
import dev.harrix.hsk.speechtotext.SpeechToTextWidgetProvider
import dev.harrix.hsk.ui.MainScreen
import dev.harrix.hsk.ui.theme.AppLanguage
import dev.harrix.hsk.ui.theme.HskAndroidTheme
import dev.harrix.hsk.visitedplaces.VisitedPlacesTrackingBootstrap

class MainActivity : AppCompatActivity() {
    private var pendingImageUriState = mutableStateOf<Uri?>(null)
    private var pendingOpenSpeechToTextState = mutableStateOf(false)
    private var pendingOpenSpeechAskState = mutableStateOf(false)
    private var pendingOpenDropboxSyncState = mutableStateOf(false)
    private var pendingDropboxConfirmPairIdState = mutableStateOf<Long?>(null)
    private var pendingDropboxOAuthUriState = mutableStateOf<Uri?>(null)

    override fun onCreate(savedInstanceState: Bundle?) {
        val preferences = AppPreferences(this)
        val storedLanguage = preferences.loadAppLanguage()
        AppLanguage.reconcileStoredPreference(storedLanguage)
        super.onCreate(savedInstanceState)
        enableEdgeToEdge(
            statusBarStyle =
            SystemBarStyle.auto(
                lightScrim = Color.TRANSPARENT,
                darkScrim = Color.TRANSPARENT,
            ),
            navigationBarStyle =
            SystemBarStyle.auto(
                lightScrim = Color.TRANSPARENT,
                darkScrim = Color.TRANSPARENT,
            ),
        )
        PhotoEditorShareShortcuts.publish(this)
        consumeIncomingIntent(intent)
        setContent {
            var themeMode by remember { mutableStateOf(preferences.loadThemeMode()) }
            var appLanguage by remember { mutableStateOf(storedLanguage) }
            val darkTheme = themeMode.resolveDarkTheme(isSystemInDarkTheme())
            var pendingImageUri by pendingImageUriState
            var pendingOpenSpeechToText by pendingOpenSpeechToTextState
            var pendingOpenSpeechAsk by pendingOpenSpeechAskState
            var pendingOpenDropboxSync by pendingOpenDropboxSyncState
            var pendingDropboxConfirmPairId by pendingDropboxConfirmPairIdState
            var pendingDropboxOAuthUri by pendingDropboxOAuthUriState
            HskAndroidTheme(darkTheme = darkTheme) {
                MainScreen(
                    themeMode = themeMode,
                    onThemeModeChange = { mode ->
                        preferences.saveThemeMode(mode)
                        themeMode = mode
                    },
                    appLanguage = appLanguage,
                    onAppLanguageChange = { language ->
                        preferences.saveAppLanguage(language)
                        appLanguage = language
                        language.apply()
                    },
                    pendingImageUri = pendingImageUri,
                    onPendingImageUriConsume = { pendingImageUriState.value = null },
                    pendingOpenSpeechToText = pendingOpenSpeechToText,
                    onPendingOpenSpeechToTextConsume = {
                        pendingOpenSpeechToTextState.value = false
                    },
                    pendingOpenSpeechAsk = pendingOpenSpeechAsk,
                    onPendingOpenSpeechAskConsume = {
                        pendingOpenSpeechAskState.value = false
                    },
                    pendingOpenDropboxSync = pendingOpenDropboxSync,
                    onPendingOpenDropboxSyncConsume = {
                        pendingOpenDropboxSyncState.value = false
                    },
                    pendingDropboxConfirmPairId = pendingDropboxConfirmPairId,
                    onPendingDropboxConfirmPairIdConsume = {
                        pendingDropboxConfirmPairIdState.value = null
                    },
                    pendingDropboxOAuthUri = pendingDropboxOAuthUri,
                    onPendingDropboxOAuthUriConsume = {
                        pendingDropboxOAuthUriState.value = null
                    },
                    modifier = Modifier.fillMaxSize(),
                )
            }
        }
    }

    override fun onResume() {
        super.onResume()
        VisitedPlacesTrackingBootstrap.ensureRunning(this)
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)
        consumeIncomingIntent(intent)
    }

    private fun consumeIncomingIntent(intent: Intent?) {
        if (intent == null) {
            return
        }
        when (intent.action) {
            SpeechToTextWidgetProvider.ACTION_OPEN_SPEECH_TO_TEXT -> {
                pendingOpenSpeechToTextState.value = true
                return
            }

            SpeechToTextAskWidgetProvider.ACTION_OPEN_SPEECH_ASK -> {
                pendingOpenSpeechAskState.value = true
                return
            }

            DropboxSyncWorker.ACTION_OPEN_DROPBOX_SYNC -> {
                pendingOpenDropboxSyncState.value = true
                return
            }

            DropboxSyncWorker.ACTION_OPEN_DROPBOX_CONFIRM -> {
                val pairId = intent.getLongExtra(DropboxSyncWorker.EXTRA_PAIR_ID, -1L)
                if (pairId > 0L) {
                    pendingDropboxConfirmPairIdState.value = pairId
                }
                pendingOpenDropboxSyncState.value = true
                return
            }

            Intent.ACTION_VIEW -> {
                val uri = intent.data
                if (uri != null && uri.scheme == "hsk-dropbox" && uri.host == "oauth") {
                    pendingDropboxOAuthUriState.value = uri
                    pendingOpenDropboxSyncState.value = true
                    return
                }
            }
        }
        val uri = IncomingImageIntents.extractImageUri(intent) ?: return
        tryTakePersistableReadPermission(uri, intent.flags)
        pendingImageUriState.value = uri
    }

    private fun tryTakePersistableReadPermission(
        uri: Uri,
        intentFlags: Int,
    ) {
        val persistable = intentFlags and Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION != 0
        val read = intentFlags and Intent.FLAG_GRANT_READ_URI_PERMISSION != 0
        if (!persistable || !read) {
            return
        }
        runCatching {
            contentResolver.takePersistableUriPermission(
                uri,
                Intent.FLAG_GRANT_READ_URI_PERMISSION,
            )
        }
    }
}
