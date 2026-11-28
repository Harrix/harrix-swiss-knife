package dev.harrix.hsk.speechtotext

import android.content.Intent
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class TickTickShareTest {
    @Test
    fun partsFor_shortText_staysInTitleOnly() {
        val parts = TickTickShare.partsFor("Buy milk")
        assertEquals("Buy milk", parts.title)
        assertNull(parts.content)
    }

    @Test
    fun partsFor_longText_truncatesTitleAndKeepsFullContent() {
        val payload = "word ".repeat(200).trim()
        val parts = TickTickShare.partsFor(payload)
        assertTrue(parts.title.length <= TickTickShare.TITLE_MAX_CHARS)
        assertTrue(parts.title.endsWith("…"))
        assertEquals(payload, parts.content)
    }

    @Test
    fun partsFor_empty_returnsEmptyTitle() {
        val parts = TickTickShare.partsFor("   ")
        assertEquals("", parts.title)
        assertNull(parts.content)
    }

    @Test
    fun shareIntent_usesSendTextPlainToTickTickPackage() {
        val intent = TickTickShare.shareIntent("Buy milk", null)
        assertEquals(Intent.ACTION_SEND, intent.action)
        assertEquals("text/plain", intent.type)
        assertEquals(TickTickShare.PACKAGE_NAME, intent.`package`)
        assertEquals("Buy milk", intent.getStringExtra(Intent.EXTRA_SUBJECT))
        assertEquals("Buy milk", intent.getStringExtra(Intent.EXTRA_TEXT))
    }

    @Test
    fun shareIntent_longText_putsFullPayloadInExtraText() {
        val title = "Short…"
        val content = "word ".repeat(200).trim()
        val intent = TickTickShare.shareIntent(title, content)
        assertEquals(title, intent.getStringExtra(Intent.EXTRA_SUBJECT))
        assertEquals(content, intent.getStringExtra(Intent.EXTRA_TEXT))
    }
}
