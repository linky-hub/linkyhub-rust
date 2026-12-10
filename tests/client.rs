use std::time::Duration;

use linkyhub::{apis::profile_api, retry_delay, LinkyHub};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

#[test]
fn retry_delay_rules() {
    assert_eq!(retry_delay(429, "POST", false, Some("2"), 0, 3), Some(Duration::from_secs(2)));
    assert_eq!(retry_delay(503, "GET", false, None, 1, 3), Some(Duration::from_millis(1000)));
    assert_eq!(retry_delay(503, "POST", false, None, 0, 3), None);
    assert!(retry_delay(503, "POST", true, None, 0, 3).is_some());
    assert_eq!(retry_delay(429, "GET", false, Some("1"), 3, 3), None);
    assert_eq!(retry_delay(404, "GET", false, None, 0, 3), None);
    assert_eq!(retry_delay(429, "GET", false, Some("3600"), 0, 3), Some(Duration::from_secs(60)));
}

#[tokio::test]
async fn sends_token_and_retries_429() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let server = tokio::spawn(async move {
        let mut seen = Vec::new();
        for i in 0..2 {
            let (mut sock, _) = listener.accept().await.unwrap();
            let mut buf = vec![0u8; 4096];
            let n = sock.read(&mut buf).await.unwrap();
            seen.push(String::from_utf8_lossy(&buf[..n]).to_lowercase());
            let resp = if i == 0 {
                "HTTP/1.1 429 Too Many Requests\r\nretry-after: 0\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{}".to_owned()
            } else {
                let body = r#"{"data":{"id":"user_1","username":"ana","displayName":null,"avatarUrl":null,"url":null},"id":"user_1"}"#;
                format!("HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}", body.len())
            };
            sock.write_all(resp.as_bytes()).await.unwrap();
        }
        seen
    });

    let config = LinkyHub::builder()
        .api_key("lh_test")
        .base_url(format!("http://127.0.0.1:{port}/api/v3/"))
        .build();
    let me = profile_api::profile_get(&config).await.unwrap();
    assert_eq!(me.data.id, "user_1");
    let seen = server.await.unwrap();
    assert_eq!(seen.len(), 2);
    assert!(seen.iter().all(|r| r.starts_with("get /api/v3/me ") && r.contains("authorization: bearer lh_test")));
}
