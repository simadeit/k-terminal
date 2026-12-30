package com.kterminal.app

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class ExternalLinkTest {

    @Test
    fun httpsLinksAreAllowedAndTrimmed() {
        assertEquals("https://x.com/user/status/1", ExternalLink.httpsOnly("  https://x.com/user/status/1 "))
        assertEquals("HTTPS://news.example.com/a", ExternalLink.httpsOnly("HTTPS://news.example.com/a"))
        assertTrue(ExternalLink.isAllowed("https://news.google.com/rss/articles/abc?oc=5"))
    }

    @Test
    fun nonHttpsSchemesAreRejected() {
        for (bad in listOf(
            "http://example.com",
            "intent://scan/#Intent;scheme=zxing;end",
            "javascript:alert(1)",
            "file:///sdcard/a",
            "content://settings/system",
            "market://details?id=x",
            "tel:01012345678",
            "https:example.com",
            "https://",
            "https:///path",
            "example.com/a",
            "",
            "   "
        )) {
            assertNull(bad, ExternalLink.httpsOnly(bad))
            assertFalse(bad, ExternalLink.isAllowed(bad))
        }
        assertFalse(ExternalLink.isAllowed(null))
    }

    @Test
    fun whitespaceOrControlCharactersInsideAreRejected() {
        assertFalse(ExternalLink.isAllowed("https://exa mple.com"))
        assertFalse(ExternalLink.isAllowed("https://example.com/\nhttp://evil"))
        assertFalse(ExternalLink.isAllowed("https://example.com/a\u0000b"))
    }
}
