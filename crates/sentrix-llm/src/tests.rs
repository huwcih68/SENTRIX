use super::*;
use serde_json::json;
use std::sync::atomic::AtomicBool;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::time::{Duration, sleep};
use transport::{generate, list};

fn messages() -> [Message; 2] {
    [
        Message {
            role: "system".into(),
            content: "Evidence only".into(),
        },
        Message {
            role: "user".into(),
            content: "Xin chào".into(),
        },
    ]
}

#[test]
fn endpoints_and_credentials_are_scoped() {
    for url in [
        "http://example.org/v1",
        "https://ignored@remote.test",
        "https://somewhere.test/?key=hidden",
        "http://127.0.0.1@remote.test",
        "file:///tmp",
        "http://localhost:1234",
        "https://remote.test/#token",
        "http://[::1]/../v1",
    ] {
        let p = Provider {
            base_url: url.into(),
            ..Provider::default()
        };
        assert!(p.validate().is_err());
        assert!(!p.is_local());
        assert!(!format!("{p:?}").contains(url));
    }
    for url in ["http://127.0.0.1:1234/v1", "http://[::1]:11434/v1"] {
        assert!(
            Provider {
                base_url: url.into(),
                ..Provider::default()
            }
            .is_local()
        );
    }
    assert!(serde_json::from_value::<Provider>(json!({"api_key":"unexpected"})).is_err());
    assert!(save_key(&Provider::default(), "invalid\r\nvalue").is_err());
}

#[test]
#[cfg(any(windows, target_os = "linux"))]
fn profile_slots_preserve_the_original_account_and_separate_keys() -> Result<()> {
    use sha2::{Digest, Sha256};
    let mut p: Provider = serde_json::from_value(json!({
        "kind":"Ollama","base_url":"http://127.0.0.1:11434/v1/"
    }))?;
    let legacy = format!("{:x}", Sha256::digest(b"Ollama:http://127.0.0.1:11434/v1"));
    assert_eq!(p.route(), "Ollama");
    assert_eq!(vault::account(&p)?, legacy);
    p.slot = 1;
    let second = vault::account(&p)?;
    assert_eq!(p.route(), "Ollama #2");
    assert_ne!(second, legacy);
    p.model = "another-model".into();
    assert_eq!(vault::account(&p)?, second);
    p.base_url.push_str("other");
    assert_ne!(vault::account(&p)?, second);
    p.slot = 8;
    assert!(vault::account(&p).is_err());
    Ok(())
}

#[tokio::test]
async fn discovery_checks_temporary_keys_and_sanitizes_failures() {
    let p = server(vec![
        "HTTP/1.1 401 Unauthorized\r\nConnection: close\r\n\r\nprivate response",
    ])
    .await;
    let run = AtomicBool::new(false);
    assert!(discover(&p, "bad\nkey", &run).await.is_err());
    let error = discover(&p, "temporary", &run)
        .await
        .unwrap_err()
        .to_string();
    assert_eq!(error, "Provider returned HTTP 401");
    let error = discover(&p, "temporary", &AtomicBool::new(true))
        .await
        .unwrap_err();
    assert!(error.to_string().contains("cancelled"));
}

#[test]
fn adapters_map_roles_and_skip_non_answer_content() -> Result<()> {
    for kind in [
        "Anthropic",
        "Gemini",
        "OpenAI",
        "Ollama",
        "LM Studio",
        "DeepSeek",
        "Custom",
        "OpenAI-compatible",
    ] {
        let mut p = Provider::preset(kind);
        p.model = "my-model".into();
        let wire = protocol::protocol(&p);
        let (path, body) = wire.request(&p, &messages())?;
        assert!(body["tools"].is_null());
        match kind {
            "Anthropic" => {
                assert_eq!(path, "messages");
                assert_eq!(body["system"], "Evidence only");
                assert_eq!(body["messages"][0]["role"], "user");
                let event = json!({"type":"message","content":[{"type":"thinking","thinking":"private"},{"type":"text","text":"answer"}]});
                assert_eq!(wire.decode(&event).text, ["answer"]);
            }
            "Gemini" => {
                assert_eq!(path, "models/my-model:streamGenerateContent?alt=sse");
                assert_eq!(
                    body["systemInstruction"]["parts"][0]["text"],
                    "Evidence only"
                );
                let event = json!({"candidates":[{"content":{"parts":[{"thought":true,"text":"private"},{"text":"answer"}]}}]});
                assert_eq!(wire.decode(&event).text, ["answer"]);
                p.model = "../bad?query".into();
                assert!(wire.request(&p, &messages()).is_err());
            }
            _ => {
                assert_eq!(path, "chat/completions");
                assert_eq!(body["messages"][0]["role"], "system");
                let event = json!({"choices":[{"delta":{"reasoning_content":"private","tool_calls":[{}]}}]});
                assert!(wire.decode(&event).text.is_empty());
            }
        }
    }
    Ok(())
}

/// Loopback only. Mock credentials are injected so tests never touch a user's vault.
async fn server(replies: Vec<&'static str>) -> Provider {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move {
        for reply in replies {
            let (mut conn, _) = listener.accept().await.unwrap();
            let mut request = vec![0; 8192];
            let mut read = 0;
            loop {
                let len = conn.read(&mut request[read..]).await.unwrap();
                if len == 0 {
                    return;
                }
                read += len;
                let request = String::from_utf8_lossy(&request[..read]).to_lowercase();
                if let Some((header, body)) = request.split_once("\r\n\r\n") {
                    let len = header
                        .lines()
                        .find_map(|l| l.strip_prefix("content-length: "))
                        .and_then(|n| n.parse::<usize>().ok())
                        .unwrap_or(0);
                    if body.len() >= len {
                        break;
                    }
                }
            }
            if reply.is_empty() {
                sleep(Duration::from_secs(5)).await;
                return;
            }
            for chunk in reply.as_bytes().chunks(7) {
                if conn.write_all(chunk).await.is_err() {
                    return;
                }
                tokio::task::yield_now().await;
            }
        }
    });
    Provider {
        model: "test-local".into(),
        base_url: format!("http://{address}/v1"),
        timeout_secs: 2,
        ..Provider::default()
    }
}

#[tokio::test]
async fn streams_utf8_and_provider_counts_after_retry() -> Result<()> {
    let p=server(vec!["HTTP/1.1 503 Busy\r\nContent-Length: 0\r\n\r\n",
        "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nConnection: close\r\n\r\n: ping\r\n\r\ndata: {\"choices\":[{\"delta\":{\"content\":\"Điều tra\"}}]}\r\n\r\ndata: {\"usage\":{\"prompt_tokens\":6,\"completion_tokens\":3}}\n\ndata: [DONE]\n\n"]).await;
    let mut result = String::new();
    let usage = generate(
        &p,
        &messages(),
        &AtomicBool::new(false),
        |s| result.push_str(s),
        async { Ok(None) },
    )
    .await?;
    assert_eq!(result, "Điều tra");
    assert_eq!((usage.input, usage.output, usage.estimated), (6, 3, false));
    Ok(())
}

#[tokio::test]
async fn lists_models_and_rejects_redirect_and_partial_data() -> Result<()> {
    let p=server(vec!["HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n{\"data\":[{\"id\":\"one\"},{\"id\":\"two\"},{\"id\":\"one\"}]}"]).await;
    assert_eq!(list(&p, async { Ok(None) }).await?, ["one", "two"]);
    let p = server(vec![
        "HTTP/1.1 302 Redirect\r\nLocation: http://127.0.0.1:1/\r\nConnection: close\r\n\r\nsecret",
    ])
    .await;
    let err = list(&p, async { Ok(None) }).await.unwrap_err().to_string();
    assert!(err.contains("302") && !err.contains("secret"));
    let p=server(vec!["HTTP/1.1 200 OK\r\nConnection: close\r\n\r\ndata: {\"choices\":[{\"delta\":{\"content\":\"partial\"}}]}\n\n"]).await;
    assert!(
        generate(&p, &messages(), &AtomicBool::new(false), |_| {}, async {
            Ok(None)
        })
        .await
        .is_err()
    );
    Ok(())
}

#[tokio::test]
async fn cancellation_and_budget_prevent_unbounded_work() {
    let mut p = server(vec![""]).await;
    let cancel = AtomicBool::new(false);
    let prompts = messages();
    let (result, ()) = tokio::join!(
        generate(&p, &prompts, &cancel, |_| {}, async { Ok(None) }),
        async {
            sleep(Duration::from_millis(60)).await;
            cancel.store(true, std::sync::atomic::Ordering::Relaxed);
        }
    );
    assert!(result.unwrap_err().to_string().contains("cancelled"));
    p.token_budget = p.max_tokens + 1;
    let result = generate(&p, &messages(), &AtomicBool::new(false), |_| {}, async {
        panic!("must reject before key access")
    })
    .await;
    assert!(result.unwrap_err().to_string().contains("budget"));
}

#[tokio::test]
async fn handles_json_without_usage_and_invalid_usage() -> Result<()> {
    let mut p=server(vec!["HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nConnection: close\r\n\r\n{\"choices\":[{\"message\":{\"content\":\"OK\"}}]}"]).await;
    p.streaming = false;
    let mut text = String::new();
    let usage = generate(
        &p,
        &messages(),
        &AtomicBool::new(false),
        |s| text.push_str(s),
        async { Ok(None) },
    )
    .await?;
    assert_eq!(text, "OK");
    assert!(usage.estimated);
    let p=server(vec!["HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nConnection: close\r\n\r\n{\"choices\":[{\"message\":{\"content\":\"OK\"}}],\"usage\":{\"prompt_tokens\":18446744073709551615}}"]).await;
    let result = generate(
        &p,
        &messages(),
        &AtomicBool::new(false),
        |_| panic!("bad counters"),
        async { Ok(None) },
    )
    .await;
    assert!(result.unwrap_err().to_string().contains("usage"));
    Ok(())
}

#[tokio::test]
async fn deadline_includes_stalled_request() {
    let mut p = server(vec![""]).await;
    p.timeout_secs = 1;
    let result = generate(&p, &messages(), &AtomicBool::new(false), |_| {}, async {
        Ok(None)
    })
    .await;
    assert!(result.unwrap_err().to_string().contains("timed out"));
}

#[tokio::test]
async fn pricing_and_pacing() -> Result<()> {
    let mut p = Provider::default();
    let usage = Usage {
        input: 1000,
        output: 500,
        estimated: false,
    };
    assert!(p.estimate_usd(usage).is_none());
    p.usd_per_million = Some([2., 6.]);
    assert_eq!(p.estimate_usd(usage), Some(0.005));
    p.requests_per_minute = 1200;
    p.validate()?;
    let now = std::time::Instant::now();
    transport::pace(&p).await?;
    transport::pace(&p).await?;
    assert!(now.elapsed() >= Duration::from_millis(49));
    p.usd_per_million = Some([0., -1.]);
    assert!(p.validate().is_err());
    Ok(())
}
