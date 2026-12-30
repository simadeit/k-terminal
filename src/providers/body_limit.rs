//! 원격 응답 본문을 상한까지만 읽는 공통 헬퍼 (OWASP 감사 P2-1, CWE-770 · MASVS-CODE-4).
//!
//! `Content-Length`가 상한을 넘으면 본문을 읽기 전에 거부하고, 길이를 모르거나(chunked)
//! 헤더와 실제 길이가 다른 경우에는 청크를 누적하면서 상한 초과 시점에 중단한다.
//! 문자열 변환은 reqwest `text()`(charset 기능 비활성)와 동일하게 UTF-8 손실 허용 변환이다.

/// Yahoo 차트 JSON. 실측 최대 약 28KB(AAPL 1Y 일봉) → 약 140배 여유.
pub const MAX_YAHOO_CHART_BYTES: usize = 4 * 1024 * 1024;
/// Upbit 티커·캔들 JSON. 실측 최대 약 90KB(일봉 200개) → 약 22배 여유.
pub const MAX_UPBIT_BYTES: usize = 2 * 1024 * 1024;
/// RSS/Atom 뉴스 XML. 실측 최대 약 116KB(아시아경제) → 약 18배 여유.
pub const MAX_NEWS_BYTES: usize = 2 * 1024 * 1024;
/// 원격 프리셋 JSON. 실측 약 7KB → 약 70배 여유.
pub const MAX_PRESETS_BYTES: usize = 512 * 1024;
/// 네이버 펀더멘털·Yahoo quoteSummary JSON. 실측 약 9KB → 200배 이상 여유.
pub const MAX_FUNDAMENTALS_BYTES: usize = 2 * 1024 * 1024;
/// Yahoo crumb 문자열(수십 바이트).
pub const MAX_CRUMB_BYTES: usize = 64 * 1024;

/// 공유 HTTP 클라이언트의 연결 수립 타임아웃.
pub const CONNECT_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(5);

#[derive(Debug)]
pub enum BodyLimitError {
    TooLarge { limit: usize },
    Network(reqwest::Error),
}

impl std::fmt::Display for BodyLimitError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BodyLimitError::TooLarge { limit } => write!(f, "response body exceeds {limit} bytes"),
            BodyLimitError::Network(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for BodyLimitError {}

/// 응답 본문을 최대 `max_bytes`까지 읽어 문자열로 돌려준다. 초과하면 `TooLarge`.
pub async fn read_body_capped(
    mut resp: reqwest::Response,
    max_bytes: usize,
) -> Result<String, BodyLimitError> {
    if let Some(len) = resp.content_length() {
        if len > max_bytes as u64 {
            return Err(BodyLimitError::TooLarge { limit: max_bytes });
        }
    }
    let mut buf: Vec<u8> = Vec::new();
    while let Some(chunk) = resp.chunk().await.map_err(BodyLimitError::Network)? {
        if chunk.len() > max_bytes.saturating_sub(buf.len()) {
            return Err(BodyLimitError::TooLarge { limit: max_bytes });
        }
        buf.extend_from_slice(&chunk);
    }
    Ok(String::from_utf8_lossy(&buf).into_owned())
}
