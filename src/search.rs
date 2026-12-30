use crate::models::{BoardKind, SourceKind, SymbolEntry};
use crate::presets::all_presets;
use std::sync::OnceLock;

/// 프리셋에 없는 주요 한/미 인기 종목 16개
pub const EXTRA_SYMBOLS: &[SymbolEntry] = &[
    // 한국 (Yahoo, board Kr) 8종목
    SymbolEntry { symbol: "051910.KS", name_ko: "LG화학", chosung: "LGㅎㅎ", board: BoardKind::Kr, source: SourceKind::Yahoo },
    SymbolEntry { symbol: "006400.KS", name_ko: "삼성SDI", chosung: "ㅅㅅSDI", board: BoardKind::Kr, source: SourceKind::Yahoo },
    SymbolEntry { symbol: "005490.KS", name_ko: "POSCO홀딩스", chosung: "POSCOㅎㄷㅅ", board: BoardKind::Kr, source: SourceKind::Yahoo },
    SymbolEntry { symbol: "105560.KS", name_ko: "KB금융", chosung: "KBㄱㅇ", board: BoardKind::Kr, source: SourceKind::Yahoo },
    SymbolEntry { symbol: "055550.KS", name_ko: "신한지주", chosung: "ㅅㅎㅈㅈ", board: BoardKind::Kr, source: SourceKind::Yahoo },
    SymbolEntry { symbol: "012330.KS", name_ko: "현대모비스", chosung: "ㅎㄷㅁㅂㅅ", board: BoardKind::Kr, source: SourceKind::Yahoo },
    SymbolEntry { symbol: "066570.KS", name_ko: "LG전자", chosung: "LGㅈㅈ", board: BoardKind::Kr, source: SourceKind::Yahoo },
    SymbolEntry { symbol: "028260.KS", name_ko: "삼성물산", chosung: "ㅅㅅㅁㅅ", board: BoardKind::Kr, source: SourceKind::Yahoo },
    // 미국 (Yahoo, board Us) 8종목
    SymbolEntry { symbol: "NFLX", name_ko: "넷플릭스", chosung: "ㄴㅍㄹㅅ", board: BoardKind::Us, source: SourceKind::Yahoo },
    SymbolEntry { symbol: "AMD", name_ko: "AMD", chosung: "", board: BoardKind::Us, source: SourceKind::Yahoo },
    SymbolEntry { symbol: "INTC", name_ko: "인텔", chosung: "ㅇㅌ", board: BoardKind::Us, source: SourceKind::Yahoo },
    SymbolEntry { symbol: "AVGO", name_ko: "브로드컴", chosung: "ㅂㄹㄷㅋㅁ", board: BoardKind::Us, source: SourceKind::Yahoo },
    SymbolEntry { symbol: "JPM", name_ko: "JP모건", chosung: "JPㅁㄱ", board: BoardKind::Us, source: SourceKind::Yahoo },
    SymbolEntry { symbol: "BRK-B", name_ko: "버크셔해서웨이", chosung: "ㅂㅋㅅㅎㅅㅇㅇ", board: BoardKind::Us, source: SourceKind::Yahoo },
    SymbolEntry { symbol: "V", name_ko: "비자", chosung: "ㅂㅈ", board: BoardKind::Us, source: SourceKind::Yahoo },
    SymbolEntry { symbol: "KO", name_ko: "코카콜라", chosung: "ㅋㅋㅋㄹ", board: BoardKind::Us, source: SourceKind::Yahoo },
];

/// 검색 결과 최대 개수
pub const SEARCH_RESULT_LIMIT: usize = 30;

/// 코스피·코스닥 상장법인 마스터 (scripts/gen_krx_master.py 생성, 바이너리에 번들)
const KRX_MASTER_CSV: &str = include_str!("../data/krx_master.csv");

/// 전체 사전 (프리셋 29종목 + EXTRA_SYMBOLS 16종목 = 총 45종목)
pub fn dictionary() -> Vec<&'static SymbolEntry> {
    let mut result = all_presets().to_vec();
    result.extend(EXTRA_SYMBOLS.iter());
    result
}

/// 마스터 한 줄. 문자열은 모두 'static (CSV 슬라이스 또는 프로세스 수명 동안 유지되는 leak).
struct MasterRow {
    entry: SymbolEntry,
    /// 같은 심볼이 프리셋/EXTRA 사전에 있으면 그 항목 (결과 표기는 사전 항목 우선)
    dict: Option<&'static SymbolEntry>,
}

static KRX_MASTER: OnceLock<Vec<MasterRow>> = OnceLock::new();

fn leak(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

/// 한글 음절 → 초성, 영문·숫자는 대문자 유지, 그 외 문자는 제외
pub fn chosung_of(name: &str) -> String {
    const CHO: [char; 19] = [
        'ㄱ', 'ㄲ', 'ㄴ', 'ㄷ', 'ㄸ', 'ㄹ', 'ㅁ', 'ㅂ', 'ㅃ', 'ㅅ', 'ㅆ', 'ㅇ', 'ㅈ', 'ㅉ', 'ㅊ', 'ㅋ', 'ㅌ', 'ㅍ', 'ㅎ',
    ];
    let mut out = String::with_capacity(name.len());
    for c in name.chars() {
        let u = c as u32;
        if (0xAC00..=0xD7A3).contains(&u) {
            out.push(CHO[((u - 0xAC00) / 588) as usize]);
        } else if ('ㄱ'..='ㅎ').contains(&c) {
            out.push(c);
        } else if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_uppercase());
        }
    }
    out
}

fn parse_master(csv: &'static str) -> Vec<MasterRow> {
    let dict = dictionary();
    let mut rows = Vec::with_capacity(2700);
    for line in csv.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut it = line.split(',');
        let (Some(code), Some(name), Some(market)) = (it.next(), it.next(), it.next()) else {
            continue;
        };
        let suffix = match market {
            "KS" => ".KS",
            "KQ" => ".KQ",
            _ => continue,
        };
        if code.len() != 6 || name.is_empty() {
            continue;
        }
        let symbol: &'static str = leak(format!("{code}{suffix}"));
        let dict_entry = dict.iter().copied().find(|e| e.symbol == symbol);
        rows.push(MasterRow {
            entry: SymbolEntry {
                symbol,
                name_ko: name,
                chosung: leak(chosung_of(name)),
                board: BoardKind::Kr,
                source: SourceKind::Yahoo,
            },
            dict: dict_entry,
        });
    }
    rows
}

fn master_rows() -> &'static [MasterRow] {
    KRX_MASTER.get_or_init(|| parse_master(KRX_MASTER_CSV))
}

/// 번들된 코스피·코스닥 마스터 (최초 호출 시 1회 파싱)
pub fn krx_master() -> Vec<&'static SymbolEntry> {
    master_rows().iter().map(|r| &r.entry).collect()
}

/// 심볼로 한글명 조회: 프리셋/EXTRA 사전 우선, 없으면 코스피·코스닥 마스터
pub fn lookup_kr_name(symbol: &str) -> Option<&'static str> {
    let sym = symbol.trim();
    if let Some(e) = dictionary().into_iter().find(|e| e.symbol.eq_ignore_ascii_case(sym)) {
        return Some(e.name_ko);
    }
    master_rows()
        .iter()
        .find(|r| r.entry.symbol.eq_ignore_ascii_case(sym))
        .map(|r| r.dict.map(|d| d.name_ko).unwrap_or(r.entry.name_ko))
}

fn norm(s: &str) -> String {
    s.replace(' ', "").to_lowercase()
}

/// 6자리 KRX 단축코드 형태인지 (숫자 6자리 또는 영문 혼합 6자리, 예: 0220W0)
fn is_krx_code_query(q: &str) -> bool {
    q.len() == 6 && q.bytes().all(|b| b.is_ascii_alphanumeric()) && q.bytes().any(|b| b.is_ascii_digit())
}

fn code_of(symbol: &str) -> &str {
    symbol.split('.').next().unwrap_or(symbol)
}

/// 일치 등급: 0 정확(코드/심볼/이름) < 1 접두 < 2 부분. 불일치면 None
fn match_rank(
    symbol: &str,
    name_ko: &str,
    chosung: &str,
    q_lower: &str,
    q_ns: &str,
    has_chosung: bool,
) -> Option<u8> {
    let sym = symbol.to_lowercase();
    let code = code_of(&sym);
    let name = norm(name_ko);
    let cho = norm(chosung);
    let cho_ok = has_chosung && !cho.is_empty();

    if sym == q_lower || code == q_ns || (!q_ns.is_empty() && name == q_ns) {
        return Some(0);
    }
    if sym.starts_with(q_lower)
        || code.starts_with(q_ns)
        || (!q_ns.is_empty() && name.starts_with(q_ns))
        || (cho_ok && cho.starts_with(q_ns))
    {
        return Some(1);
    }
    if sym.contains(q_lower)
        || (!q_ns.is_empty() && name.contains(q_ns))
        || (cho_ok && cho.contains(q_ns))
    {
        return Some(2);
    }
    None
}

/// 쿼리로 종목 검색 (티커/코드/한글명/초성)
/// 정렬: 정확 일치 > 접두 일치 > 부분 일치, 같은 등급이면 프리셋/EXTRA 사전 우선, 이후 심볼순. 최대 30개.
pub fn search_symbols(query: &str) -> Vec<&'static SymbolEntry> {
    let query = query.trim();
    if query.is_empty() {
        return vec![];
    }

    let q_lower = query.to_lowercase();
    let q_ns = norm(query);
    if q_ns.is_empty() {
        return vec![];
    }
    let has_chosung = q_ns.chars().any(|c| matches!(c, 'ㄱ'..='ㅎ'));
    let code_query = is_krx_code_query(&query.to_uppercase());

    // (등급, 출처 우선순위 0=사전 1=마스터, 항목)
    let mut hits: Vec<(u8, u8, &'static SymbolEntry)> = Vec::new();

    for entry in dictionary() {
        if let Some(rank) = match_rank(entry.symbol, entry.name_ko, entry.chosung, &q_lower, &q_ns, has_chosung) {
            hits.push((rank, 0, entry));
        }
    }

    for row in master_rows() {
        let m = &row.entry;
        let mut rank = match_rank(m.symbol, m.name_ko, m.chosung, &q_lower, &q_ns, has_chosung);
        // 6자리 코드 입력은 코드 정확 일치만 즉시 매칭 (부분 코드 일치는 일반 규칙 유지)
        if code_query && code_of(m.symbol).eq_ignore_ascii_case(query) {
            rank = Some(0);
        }
        if let Some(r) = rank {
            match row.dict {
                Some(d) => {
                    // 사전 표기(약칭)와 KRX 정식명이 다를 수 있으므로 마스터 이름으로도 매칭하되 사전 항목을 반환
                    if let Some(existing) = hits.iter_mut().find(|h| h.2.symbol == d.symbol) {
                        if r < existing.0 {
                            existing.0 = r;
                        }
                    } else {
                        hits.push((r, 0, d));
                    }
                }
                None => hits.push((r, 1, m)),
            }
        }
    }

    hits.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)).then(a.2.symbol.cmp(b.2.symbol)));
    hits.dedup_by(|a, b| a.2.symbol == b.2.symbol);
    hits.truncate(SEARCH_RESULT_LIMIT);
    hits.into_iter().map(|h| h.2).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_search_chosung_ss() {
        let results = search_symbols("ㅅㅅ");
        assert!(results.iter().any(|e| e.symbol == "005930.KS"));
    }

    #[test]
    fn test_search_samsung_korean() {
        let results = search_symbols("삼성");
        assert!(results.iter().any(|e| e.name_ko.contains("삼성")));
    }

    #[test]
    fn test_search_tsla_lowercase() {
        let results = search_symbols("tsla");
        assert!(results.iter().any(|e| e.symbol == "TSLA"));
    }

    #[test]
    fn test_search_tsla_uppercase() {
        let results = search_symbols("TSLA");
        assert!(results.iter().any(|e| e.symbol == "TSLA"));
    }

    #[test]
    fn test_search_nv() {
        let results = search_symbols("nv");
        assert!(results.iter().any(|e| e.name_ko.contains("엔비")));
    }

    #[test]
    fn test_search_btc() {
        let results = search_symbols("btc");
        assert!(results.iter().any(|e| e.name_ko.contains("비트")));
    }

    #[test]
    fn test_search_empty() {
        assert!(search_symbols("").is_empty());
    }

    #[test]
    fn test_search_no_match() {
        assert!(search_symbols("zzzzzz").is_empty());
    }

    #[test]
    fn test_dictionary_length() {
        assert_eq!(dictionary().len(), 45, "프리셋 29 + EXTRA 16 = 45");
    }

    // ── 코스피·코스닥 전 종목 마스터 검색 ──

    fn syms(q: &str) -> Vec<&'static str> {
        search_symbols(q).iter().map(|e| e.symbol).collect()
    }

    #[test]
    fn test_master_counts_kospi_kosdaq() {
        let m = krx_master();
        assert_eq!(m.iter().filter(|e| e.symbol.ends_with(".KS")).count(), 828);
        assert_eq!(m.iter().filter(|e| e.symbol.ends_with(".KQ")).count(), 1839);
        assert_eq!(m.len(), 2667);
    }

    #[test]
    fn test_master_kosdaq_name_search() {
        let r = search_symbols("에코프로비엠");
        assert_eq!(r.first().map(|e| e.symbol), Some("247540.KQ"));
        assert_eq!(r[0].name_ko, "에코프로비엠");
        assert_eq!(r[0].board, BoardKind::Kr);
        assert_eq!(r[0].source, SourceKind::Yahoo);
        assert_eq!(search_symbols("알테오젠").first().map(|e| e.symbol), Some("196170.KQ"));
    }

    #[test]
    fn test_master_kosdaq_chosung_search() {
        assert!(syms("ㅇㅋㅍㄹㅂㅇ").contains(&"247540.KQ"));
        assert!(syms("ㅇㅌㅇㅈ").contains(&"196170.KQ"));
    }

    #[test]
    fn test_six_digit_code_direct_match() {
        assert_eq!(syms("247540").first().copied(), Some("247540.KQ"));
        assert_eq!(syms("196170").first().copied(), Some("196170.KQ"));
        assert_eq!(syms("005930").first().copied(), Some("005930.KS"));
    }

    #[test]
    fn test_alphanumeric_krx_code_match() {
        // 2024년 이후 신규 단축코드는 영문이 섞일 수 있음 (예: 0220W0)
        let r = search_symbols("0220w0");
        assert_eq!(r.first().map(|e| e.symbol), Some("0220W0.KS"));
    }

    #[test]
    fn test_exact_name_ranks_above_partial() {
        // "에코프로"는 정확 이름 일치가 부분/접두 일치(에코프로비엠 등)보다 위
        let r = syms("에코프로");
        assert_eq!(r.first().copied(), Some("086520.KQ"));
        let pos_bm = r.iter().position(|s| *s == "247540.KQ").expect("에코프로비엠 포함");
        assert!(pos_bm > 0);
    }

    #[test]
    fn test_prefix_ranks_above_substring() {
        // 접두 일치가 부분 일치보다 앞
        let r = search_symbols("화학");
        let mut seen_substring = false;
        for e in &r {
            let n = e.name_ko.replace(' ', "");
            if n.starts_with("화학") {
                assert!(!seen_substring, "접두 일치가 부분 일치 뒤에 옴: {}", e.name_ko);
            } else if n.contains("화학") {
                seen_substring = true;
            }
        }
        assert!(seen_substring, "부분 일치 사례가 있어야 의미 있는 검증");
    }

    #[test]
    fn test_result_limit_30() {
        assert!(search_symbols("ㅅ").len() <= 30);
        assert!(search_symbols("테크").len() <= 30);
        assert_eq!(search_symbols("스팩").len(), 30);
    }

    #[test]
    fn test_preset_preferred_on_duplicate_and_alias() {
        // 중복 종목은 프리셋 표기 유지, 프리셋 약칭과 KRX 정식명 모두 검색 가능
        let r = search_symbols("현대차");
        let hyundai: Vec<_> = r.iter().filter(|e| e.symbol == "005380.KS").collect();
        assert_eq!(hyundai.len(), 1, "중복 제거");
        assert_eq!(hyundai[0].name_ko, "현대차");
        assert!(syms("현대자동차").contains(&"005380.KS"));
        let samsung: Vec<_> = syms("삼성전자").into_iter().filter(|s| *s == "005930.KS").collect();
        assert_eq!(samsung.len(), 1);
    }

    #[test]
    fn test_lookup_kr_name() {
        assert_eq!(lookup_kr_name("247540.KQ"), Some("에코프로비엠"));
        assert_eq!(lookup_kr_name("196170.kq"), Some("알테오젠"));
        assert_eq!(lookup_kr_name("005930.KS"), Some("삼성전자"));
        assert_eq!(lookup_kr_name("TSLA"), Some("테슬라"));
        assert_eq!(lookup_kr_name("999999.KQ"), None);
    }
}
