package com.kterminal.app

import java.util.Locale

/**
 * 보드 갱신 시 메인 화면에 유지할 종목을 결정한다.
 *
 * 비교는 공백을 제거하지 않고 Locale.US 대문자 변환으로 한다.
 * 보드에 있으면 보드에 저장된 표기를 반환하고, 중복이면 마지막 항목을 사용한다.
 * selected가 없으면 default를 반환한다. default도 없으면 null을 반환한다.
 * userPicked가 true이고 selected가 있으면 보드에 없어도 유지해야 한다.
 */
fun resolveSelectedSymbol(
    selected: String?,
    userPicked: Boolean,
    boardSymbols: List<String>,
    default: String?
): String? {
    if (selected == null || selected.isEmpty()) return default
    val key = selected.uppercase(Locale.US)
    val match = boardSymbols.lastOrNull { it.uppercase(Locale.US) == key }
    if (match != null) return match
    // 사용자가 직접 고른 종목은 보드(프리셋)에 없어도 유지한다.
    if (userPicked) return selected
    return default
}
