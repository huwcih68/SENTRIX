//! Display a bounded, single-segment HTTP preview. Never assemble missing data.
use regex::Regex;
use serde_json::{Value, json};
use std::sync::LazyLock;
static SENSITIVE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)cookie|authorization|password|passwd|api[-_]?key|secret|token|bearer|session[-_]?id",
    )
    .unwrap()
});
pub fn mask(text: &str) -> String {
    text.lines()
        .map(|line| {
            if SENSITIVE.is_match(line) {
                "[redacted]"
            } else {
                line
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}
pub fn http(bytes: &[u8]) -> Value {
    let text = String::from_utf8_lossy(&bytes[..bytes.len().min(131072)]);
    let Some((head, body)) = text.split_once("\r\n\r\n") else {
        return json!({"raw":mask(&text),"message":"Incomplete HTTP headers"});
    };
    let mut lines = head.lines();
    let first = lines.next().unwrap_or("");
    let mut headers = vec![];
    let mut sensitive = false;
    for line in lines.take(200) {
        if line.starts_with([' ', '\t']) && sensitive {
            continue;
        }
        sensitive = SENSITIVE.is_match(line);
        let safe = if sensitive {
            format!(
                "{}: [redacted]",
                line.split_once(':').map_or("Header", |v| v.0)
            )
        } else {
            line.to_owned()
        };
        headers.push(safe);
    }
    let safe_body = if SENSITIVE.is_match(body) {
        "[redacted]"
    } else {
        body
    };
    let pretty = serde_json::from_str::<Value>(safe_body)
        .ok()
        .and_then(|v| serde_json::to_string_pretty(&v).ok());
    let title = mask(first);
    json!({"kind":if first.starts_with("HTTP/"){"Response"}else{"Request"},"headers":headers,"first":title,"body":safe_body,"json":pretty,"raw":format!("{}\n{}\n\n{}",title,headers.join("\n"),safe_body),"truncated":bytes.len()>131072})
}
#[test]
fn masks_headers_and_body() {
    let t=http(b"GET / HTTP/1.1\r\nCookie: sid=PRIVATE\r\n  PRIVATE\r\nX-Api-Key: PRIVATE\r\n\r\n{\"password\":\"PRIVATE\"}");
    assert!(!t.to_string().contains("PRIVATE"));
    assert_eq!(t["kind"], "Request");
}
