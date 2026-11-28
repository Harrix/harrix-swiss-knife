package dev.harrix.hsk.speechtotext

import android.content.Intent

/**
 * Builds TickTick share payloads so long transcripts fit a short subject
 * while the full text stays in [Intent.EXTRA_TEXT] for ShareReceiveActivity.
 *
 * TickTick Android handles [Intent.ACTION_SEND] (`text/plain`); the
 * `ticktick://x-callback-url` scheme used on other platforms is not reliable here.
 */
object TickTickShare {
    const val PACKAGE_NAME: String = "com.ticktick.task"

    /** Practical title length for TickTick task lists / create form. */
    const val TITLE_MAX_CHARS: Int = 512

    data class Parts(
        val title: String,
        /** Full text for description; null when the whole text fits in [title]. */
        val content: String?,
    )

    fun partsFor(text: String): Parts {
        val payload = text.trim()
        if (payload.isEmpty()) {
            return Parts(title = "", content = null)
        }
        if (payload.length <= TITLE_MAX_CHARS) {
            return Parts(title = payload, content = null)
        }
        val ellipsis = "…"
        val maxBody = (TITLE_MAX_CHARS - ellipsis.length).coerceAtLeast(1)
        val cut = payload.take(maxBody)
        val boundary =
            cut
                .lastIndexOfAny(charArrayOf(' ', '\n', '\t', '\r', '.', ',', '!', '?', '。', '…'))
                .takeIf { it >= maxBody / 2 }
                ?: maxBody
        val title = cut.take(boundary).trimEnd() + ellipsis
        return Parts(title = title, content = payload)
    }

    fun shareIntent(
        title: String,
        content: String?,
    ): Intent = Intent(Intent.ACTION_SEND).apply {
        type = "text/plain"
        setPackage(PACKAGE_NAME)
        putExtra(Intent.EXTRA_SUBJECT, title)
        putExtra(Intent.EXTRA_TEXT, content ?: title)
    }
}
