package dev.harrix.hsk.ticktick

import dev.harrix.hsk.BuildConfig

/** TickTick Open API token embedded at APK build time. */
object TickTickConfig {
    val apiToken: String
        get() = BuildConfig.TICKTICK_API_TOKEN.trim()

    val hasToken: Boolean
        get() {
            val token = apiToken
            return token.isNotEmpty() && !token.startsWith("YOUR_")
        }
}
