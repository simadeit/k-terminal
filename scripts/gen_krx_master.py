#!/usr/bin/env python3
"""코스피·코스닥 상장법인(보통주) 마스터 생성 스크립트.

출처: KRX 기업공시채널 KIND 상장법인목록 다운로드 (무료·무인증 공개)
  https://kind.krx.co.kr/corpgeneral/corpList.do?method=download&searchType=13&marketType=stockMkt   (유가=코스피)
  https://kind.krx.co.kr/corpgeneral/corpList.do?method=download&searchType=13&marketType=kosdaqMkt  (코스닥)

사용법:
  python3 scripts/gen_krx_master.py                 # KIND에서 새로 내려받아 data/krx_master.csv 생성
  python3 scripts/gen_krx_master.py --kospi a.xls --kosdaq b.xls   # 저장해 둔 파일로 재생성
  python3 scripts/gen_krx_master.py --date 2026-12-30             # 헤더 생성일 지정

출력 형식(UTF-8, LF): 주석(#) 헤더 + 한 줄에 `코드,한글명,시장` (시장: KS=코스피, KQ=코스닥)
포함 범위: KIND 상장법인목록은 '법인' 단위 목록이라 우선주가 별도 행으로 나오지 않고,
          ETF/ETN(집합투자기구)도 포함되지 않는다. 코넥스(konexMkt)는 받지 않는다.
"""
import argparse
import datetime
import html
import os
import re
import sys
import urllib.request

BASE = "https://kind.krx.co.kr/corpgeneral/corpList.do?method=download&searchType=13&marketType="
MARKETS = [("stockMkt", "KS", "유가"), ("kosdaqMkt", "KQ", "코스닥")]
CODE_RE = re.compile(r"^[0-9A-Z]{6}$")


def fetch(market: str) -> bytes:
    req = urllib.request.Request(BASE + market, headers={"User-Agent": "Mozilla/5.0"})
    with urllib.request.urlopen(req, timeout=60) as resp:
        return resp.read()


def parse(raw: bytes, expect_market: str):
    text = raw.decode("euc-kr", errors="replace")
    rows = []
    for tr in re.findall(r"<tr>\s*(.*?)</tr>", text, re.S):
        tds = [html.unescape(re.sub(r"<[^>]+>", "", x)).strip()
               for x in re.findall(r"<td[^>]*>(.*?)</td>", tr, re.S)]
        if len(tds) < 3:
            continue
        name, market, code = tds[0], re.sub(r"\s+", "", tds[1]), tds[2].upper()
        if market != expect_market:
            raise SystemExit(f"예상치 못한 시장구분: {market!r} ({name} {code})")
        if not CODE_RE.match(code):
            raise SystemExit(f"잘못된 종목코드: {code!r} ({name})")
        if not name or re.search(r"[,#\t]", name):
            raise SystemExit(f"잘못된 회사명: {name!r} ({code})")
        rows.append((code, name))
    if len(rows) < 500:
        raise SystemExit(f"행 수가 비정상적으로 적음: {len(rows)} ({expect_market}) — 응답 형식 변경 여부 확인")
    return rows


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--kospi")
    ap.add_argument("--kosdaq")
    ap.add_argument("--date", default=datetime.date.today().isoformat())
    ap.add_argument("--out", default=os.path.join(os.path.dirname(__file__), "..", "data", "krx_master.csv"))
    a = ap.parse_args()

    lines = []
    counts = {}
    seen = set()
    for market, suffix, label in MARKETS:
        local = a.kospi if market == "stockMkt" else a.kosdaq
        raw = open(local, "rb").read() if local else fetch(market)
        rows = parse(raw, label)
        counts[suffix] = len(rows)
        for code, name in sorted(rows):
            if code in seen:
                raise SystemExit(f"중복 코드: {code}")
            seen.add(code)
            lines.append(f"{code},{name},{suffix}")

    header = [
        "# K-터미널 코스피·코스닥 상장법인 마스터 (검색용)",
        "# 출처: KRX 기업공시채널 KIND 상장법인목록 다운로드 (무료·무인증 공개 데이터)",
        "#   https://kind.krx.co.kr/corpgeneral/corpList.do?method=download&searchType=13&marketType=stockMkt",
        "#   https://kind.krx.co.kr/corpgeneral/corpList.do?method=download&searchType=13&marketType=kosdaqMkt",
        f"# 생성일: {a.date} (KST) / 생성 스크립트: scripts/gen_krx_master.py",
        f"# 종목 수: 코스피(KS) {counts['KS']} + 코스닥(KQ) {counts['KQ']} = {counts['KS'] + counts['KQ']}",
        "# 범위: 상장법인 보통주 기준 (우선주·ETF·ETN·코넥스 제외)",
        "# 형식: 코드,한글명,시장(KS|KQ)",
    ]
    out = os.path.normpath(a.out)
    with open(out, "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(header + lines) + "\n")
    print(f"wrote {out}: KS {counts['KS']} / KQ {counts['KQ']}", file=sys.stderr)


if __name__ == "__main__":
    main()
