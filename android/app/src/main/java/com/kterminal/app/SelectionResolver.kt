package com.kterminal.app

import java.util.Locale

/**
 * 보드 갱신 시 메인 화면에 유지할 종목을 결정한다.
 *
 * 비교는 공백을 제거하지 않고 Locale.US 대문자 변환으로 한다.
 * 보드에 있으면 보드에 저장된 표기를 반환하고, 중복이면 마지막 항목을 사용한다.
 * selected가 없으면 default를 반환한다. default도 없으면 null을 반환한다.
 * userPicked가 true이고 selected가 있으면 보드에 없어도 유지해야 한다.
 *
 * TODO: 현재 본문은 기존 동작(보드에 없으면 default)을 재현하는 스텁이다.
 */
@Suppress("UNUSED_PARAMETER")
fun resolveSelectedSymbol(
    selected: String?,
    userPicked: Boolean,
    boardSymbols: List<String>,
    default: String?
): String? {
    if (selected == null || selected.isEmpty()) return default
    val key = selected.uppercase(Locale.US)
    return boardSymbols.lastOrNull { it.uppercase(Locale.US) == key } ?: default
}
