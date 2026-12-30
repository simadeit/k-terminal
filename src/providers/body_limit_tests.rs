//! 원격 응답 크기 상한 공통 헬퍼 (OWASP 감사 P2-1, CWE-770).
use super::body_limit::{read_body_capped, BodyLimitError};

async fn serve_once(response: Vec<u8>) -> String {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    std::thread::spawn(move || {
        use std::io::{Read, Write};
        if let Ok((mut s, _)) = listener.accept() {
            let mut buf = [0u8; 4096];
            let _ = s.read(&mut buf);
            let _ = s.write_all(&response);
            let _ = s.flush();
        }
    });
    format!("http://{addr}/")
}

fn with_length(body: &[u8]) -> Vec<u8> {
    let mut r = format!(
        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    )
    .into_bytes();
    r.extend_from_slice(body);
    r
}

fn chunked(body: &[u8], piece: usize) -> Vec<u8> {
    let mut r = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n".to_vec();
    for c in body.chunks(piece) {
        r.extend_from_slice(format!("{:x}\r\n", c.len()).as_bytes());
        r.extend_from_slice(c);
        r.extend_from_slice(b"\r\n");
    }
    r.extend_from_slice(b"0\r\n\r\n");
    r
}

async fn get(url: String, max: usize) -> Result<String, BodyLimitError> {
    let resp = reqwest::Client::new().get(url).send().await.unwrap();
    read_body_capped(resp, max).await
}

#[tokio::test]
async fn body_within_limit_is_returned_intact() {
    let body = "가나다 시세 {\"a\":1}".repeat(1000);
    let url = serve_once(with_length(body.as_bytes())).await;
    assert_eq!(get(url, 1024 * 1024).await.unwrap(), body);
}

#[tokio::test]
async fn body_exactly_at_limit_is_allowed() {
    let body = vec![b'x'; 4096];
    let url = serve_once(chunked(&body, 1000)).await;
    assert_eq!(get(url, 4096).await.unwrap().len(), 4096);
}

#[tokio::test]
async fn content_length_over_limit_is_rejected_early() {
    let body = vec![b'x'; 10_000];
    let url = serve_once(with_length(&body)).await;
    assert!(matches!(get(url, 9_999).await, Err(BodyLimitError::TooLarge { limit: 9_999 })));
}

#[tokio::test]
async fn chunked_body_over_limit_is_rejected_while_streaming() {
    let body = vec![b'y'; 50_000];
    let url = serve_once(chunked(&body, 3000)).await;
    assert!(matches!(get(url, 20_000).await, Err(BodyLimitError::TooLarge { .. })));
}

#[tokio::test]
async fn invalid_utf8_is_replaced_like_reqwest_text() {
    let url = serve_once(with_length(&[b'a', 0xff, b'b'])).await;
    assert_eq!(get(url, 100).await.unwrap(), "a\u{FFFD}b");
}
