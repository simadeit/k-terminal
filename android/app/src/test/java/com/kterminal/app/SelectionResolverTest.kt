package com.kterminal.app

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class SelectionResolverTest {
    private val board = listOf("TSLA", "NVDA", "005930.KS")

    @Test
    fun case1_userPickedSymbolOutsideBoardIsPreserved() {
        assertEquals("247540.KQ", resolveSelectedSymbol("247540.KQ", true, board, "TSLA"))
    }

    @Test
    fun case2_unpickedSymbolOutsideBoardFallsBackToDefault() {
        assertEquals("TSLA", resolveSelectedSymbol("247540.KQ", false, board, "TSLA"))
    }

    @Test
    fun case3_symbolOnBoardIsPreservedRegardlessOfUserPick() {
        for (picked in listOf(false, true)) {
            assertEquals("005930.KS", resolveSelectedSymbol("005930.KS", picked, board, "TSLA"))
        }
    }

    @Test
    fun case3b_boardMatchIsCaseInsensitiveAndReturnsBoardSpelling() {
        for (picked in listOf(false, true)) {
            assertEquals("005930.KS", resolveSelectedSymbol("005930.ks", picked, board, "TSLA"))
        }
    }

    @Test
    fun case4_emptyBoardPreservesUserPickedSymbol() {
        assertEquals("247540.KQ", resolveSelectedSymbol("247540.KQ", true, emptyList(), "TSLA"))
        assertEquals("247540.KQ", resolveSelectedSymbol("247540.KQ", true, emptyList(), null))
    }

    @Test
    fun case5_emptyBoardWithoutSelectionReturnsDefaultOrNull() {
        for (picked in listOf(false, true)) {
            assertEquals("TSLA", resolveSelectedSymbol(null, picked, emptyList(), "TSLA"))
            assertNull(resolveSelectedSymbol(null, picked, emptyList(), null))
        }
        assertEquals("TSLA", resolveSelectedSymbol("247540.KQ", false, emptyList(), "TSLA"))
        assertNull(resolveSelectedSymbol("247540.KQ", false, emptyList(), null))
    }

    @Test
    fun case6_nullOrEmptySelectionReturnsDefault() {
        for (picked in listOf(false, true)) {
            assertEquals("TSLA", resolveSelectedSymbol(null, picked, board, "TSLA"))
            assertEquals("TSLA", resolveSelectedSymbol("", picked, board, "TSLA"))
        }
    }

    @Test
    fun whitespaceIsNotTrimmedWhenMatchingBoard() {
        assertEquals("TSLA", resolveSelectedSymbol(" 005930.KS", false, board, "TSLA"))
        assertEquals(" 247540.KQ", resolveSelectedSymbol(" 247540.KQ", false, listOf(" 247540.KQ"), "TSLA"))
    }
}
