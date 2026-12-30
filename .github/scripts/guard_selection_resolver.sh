#!/usr/bin/env bash
# PR #16 회귀 가드: 보드 갱신 시 선택 종목을 첫 보드 종목(QuoteItem)으로 덮어쓰는
# elvis 폴백이 MainActivity에 다시 들어오거나, SelectionResolver 연결이 빠지면 실패한다.
# 기본 종목 '심볼 문자열'을 고르는 `?: krQuotes.firstOrNull()?.symbol` 형태는 허용한다.
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel)"
cd "$ROOT"

MAIN="android/app/src/main/java/com/kterminal/app/MainActivity.kt"
fail=0

# 1) `?: usQuotes.firstOrNull()` 처럼 QuoteItem 자체를 폴백으로 받는 줄 금지.
if grep -n -E '\?:[[:space:]]*(usQuotes|krQuotes|macroQuotes)\.firstOrNull\(\)[[:space:]]*$' "$MAIN"; then
  echo "Selection fallback to first board quote reintroduced in $MAIN (use resolveSelectedSymbol)" >&2
  fail=1
fi

# 2) 보드 갱신 경로가 SelectionResolver를 호출해야 한다.
if ! grep -q -F 'resolveSelectedSymbol(selectedSymbol, userPickedSymbol' "$MAIN"; then
  echo "MainActivity must resolve selection via resolveSelectedSymbol(selectedSymbol, userPickedSymbol, ...)" >&2
  fail=1
fi

# 3) 사용자 선택 경로(selectSymbol)가 userPickedSymbol을 기록해야 한다.
if ! awk '/private fun selectSymbol\(/ { f=1; next } f && /userPickedSymbol = true/ { found=1 } f && /^    }/ { exit } END { exit !found }' "$MAIN"; then
  echo "selectSymbol() must set userPickedSymbol = true" >&2
  fail=1
fi

if [[ "$fail" -ne 0 ]]; then
  exit 1
fi

echo "selection resolver guard passed."
