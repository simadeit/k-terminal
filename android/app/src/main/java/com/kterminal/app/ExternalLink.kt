package com.kterminal.app

/**
 * 외부 링크 열기 전 https 스킴 검증 (OWASP 감사 P2-4, CWE-939).
 * Android API에 의존하지 않는 순수 Kotlin이라 JVM 단위 테스트로 검증한다.
 */
object ExternalLink {
    private const val PREFIX = "https://"

    /** 앞뒤 공백을 제거한 https URL이면 그 문자열을, 아니면 null을 돌려준다. */
    fun httpsOnly(url: String?): String? {
        val t = url?.trim() ?: return null
        if (t.length <= PREFIX.length) return null
        if (!t.regionMatches(0, PREFIX, 0, PREFIX.length, ignoreCase = true)) return null
        val rest = t.substring(PREFIX.length)
        // 호스트가 비어 있거나("https:///path") 공백·제어문자가 섞인 값은 거부
        if (rest.startsWith("/") || rest.startsWith("?") || rest.startsWith("#")) return null
        if (t.any { it.isWhitespace() || it.isISOControl() }) return null
        return t
    }

    fun isAllowed(url: String?): Boolean = httpsOnly(url) != null
}
