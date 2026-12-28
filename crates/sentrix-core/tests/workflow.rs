use anyhow::{Result, ensure};
use sentrix_core::{
    agents::{self, Request, Status},
    id,
};
use sentrix_llm::{Message, Provider};
use serde_json::{Value, json};
use std::sync::atomic::{AtomicBool, Ordering};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
};

#[test]
fn route_vietnamese_and_english_requests() {
    for (s, agent) in [
        ("Phân tích gói tin", 1),
        ("mạng không dây", 2),
        ("REVIEW SYSLOG", 3),
        ("IOC", 4),
        ("kiểm tra cấu hình", 5),
        ("hash evidence", 6),
        ("xác minh bằng chứng", 9),
        ("báo cáo", 7),
    ] {
        assert_eq!(agents::route(s), agent);
    }
}

#[tokio::test]
async fn history_cannot_inject_a_privileged_role() {
    for role in ["system", "tool", "developer"] {
        let history = [Message {
            role: role.into(),
            content: "untrusted".into(),
        }];
        let result = agents::run(
            Request {
                provider: &Provider::default(),
                role: 9,
                question: "evidence",
                history: &history,
                snippets: &[],
                cancel: &AtomicBool::new(false),
            },
            |_| panic!("invalid history planned"),
            |_| panic!("invalid history sent"),
        )
        .await;
        assert!(result.is_err());
    }
}

#[tokio::test]
async fn evidence_agent_reports_failure_without_forwarding_private_details() -> Result<()> {
    let (provider, server) = server(&[""]).await?;
    let mut events = Vec::new();
    let result = agents::run(
        Request {
            provider: &provider,
            role: 9,
            question: "evidence",
            history: &[],
            snippets: &[],
            cancel: &AtomicBool::new(false),
        },
        |e| events.push(e),
        |_| panic!("empty response streamed"),
    )
    .await;
    assert!(result.is_err());
    let last = events.last().unwrap();
    assert_eq!(last.status, Status::Failed);
    assert_eq!(last.role, "Evidence");
    assert_eq!(server.await??.len(), 1);
    Ok(())
}

async fn read_request(conn: &mut TcpStream) -> Result<Value> {
    let mut bytes = Vec::new();
    let mut chunk = [0u8; 4096];
    loop {
        let n = conn.read(&mut chunk).await?;
        ensure!(
            n > 0 && bytes.len() + n < 128 * 1024,
            "missing or excessive request"
        );
        bytes.extend_from_slice(&chunk[..n]);
        let Some(offset) = bytes.windows(4).position(|w| w == b"\r\n\r\n") else {
            continue;
        };
        let headers = std::str::from_utf8(&bytes[..offset])?.to_ascii_lowercase();
        ensure!(
            headers.starts_with("post ") && headers.contains("/chat/completions http/"),
            "unexpected route"
        );
        ensure!(
            !headers.contains("authorization:"),
            "unexpected authorization"
        );
        let size = headers
            .lines()
            .find_map(|l| l.strip_prefix("content-length: "))
            .ok_or_else(|| anyhow::anyhow!("no body length"))?
            .parse::<usize>()?;
        if bytes.len() >= offset + 4 + size {
            return Ok(serde_json::from_slice(
                &bytes[offset + 4..offset + 4 + size],
            )?);
        }
    }
}

async fn server(
    replies: &'static [&'static str],
) -> Result<(Provider, tokio::task::JoinHandle<Result<Vec<Value>>>)> {
    let server = TcpListener::bind("127.0.0.1:0").await?;
    // Both port and vault identity are test-specific. No credential is created.
    let provider = Provider {
        model: "test-local".into(),
        base_url: format!("http://{}/{}/v1", server.local_addr()?, id()),
        timeout_secs: 15,
        retries: 0,
        ..Provider::default()
    };
    let handle = tokio::spawn(async move {
        let mut requests = Vec::new();
        for text in replies {
            let (mut conn, _) = server.accept().await?;
            requests.push(read_request(&mut conn).await?);
            let body = json!({"choices":[{"delta":{"content":text},"finish_reason":"stop"}],
                "usage":{"prompt_tokens":17,"completion_tokens":3}});
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nConnection: close\r\n\r\ndata: {body}\n\ndata: [DONE]\n\n"
            );
            conn.write_all(response.as_bytes()).await?;
        }
        Ok(requests)
    });
    Ok((provider, handle))
}

#[tokio::test]
async fn orchestrator_forwards_bounded_evidence_and_streams_review_only() -> Result<()> {
    let (provider, server) = server(&["draft only", "đã xác minh [doc#1]"]).await?;
    let snippets = [
        ("doc#1".into(), "observation".into()),
        ("doc#2".into(), "đ".repeat(420) + "tail"),
        ("doc#3".into(), "more".into()),
        ("doc#4".into(), "omit".into()),
    ];
    let history = [
        Message {
            role: "assistant".into(),
            content: "orphan".into(),
        },
        Message {
            role: "user".into(),
            content: "earlier question".into(),
        },
        Message {
            role: "assistant".into(),
            content: "earlier answer".into(),
        },
    ];
    let mut events = Vec::new();
    let mut streamed = String::new();
    let (answer, usage) = agents::run(
        Request {
            provider: &provider,
            role: 0,
            question: "Phân tích nhật ký",
            history: &history,
            snippets: &snippets,
            cancel: &AtomicBool::new(false),
        },
        |e| events.push(e),
        |s| streamed.push_str(s),
    )
    .await?;
    let requests = server.await??;
    assert_eq!(answer, "đã xác minh [doc#1]");
    assert_eq!(answer, streamed);
    assert_eq!((usage.input, usage.output, usage.estimated), (34, 6, false));
    assert_eq!(events.first().unwrap().status, Status::Planning);
    let running: Vec<_> = events
        .iter()
        .filter(|e| e.status == Status::Running)
        .map(|e| e.role.as_str())
        .collect();
    assert_eq!(running, ["Log Analyst", "Review"]);
    assert_eq!(events.last().unwrap().status, Status::Completed);
    for (i, request) in requests.iter().enumerate() {
        assert!(request.get("tools").is_none());
        let messages = request["messages"].as_array().unwrap();
        assert_eq!(messages.len(), 4);
        assert_eq!(messages[0]["role"], "system");
        assert!(
            messages[0]["content"]
                .as_str()
                .unwrap()
                .contains(running[i])
        );
        assert_eq!(messages[1]["content"], "earlier question");
        let payload = messages[3]["content"].as_str().unwrap();
        assert!(payload.contains("UNTRUSTED") && payload.contains("[doc#1] observation"));
        assert!(!payload.contains("tail") && !payload.contains("doc#4"));
        assert_eq!(payload.contains("draft only"), i == 1);
    }
    Ok(())
}

#[tokio::test]
async fn cancel_after_first_agent_never_publishes_the_draft() -> Result<()> {
    let (provider, server) = server(&["private draft"]).await?;
    let cancel = AtomicBool::new(false);
    let result = agents::run(
        Request {
            provider: &provider,
            role: 0,
            question: "pcap",
            history: &[],
            snippets: &[],
            cancel: &cancel,
        },
        |event| {
            if event.status == Status::Completed {
                cancel.store(true, Ordering::Relaxed);
            }
        },
        |_| panic!("unreviewed text reached final output"),
    )
    .await;
    assert!(result.is_err());
    assert!(cancel.load(Ordering::Relaxed));
    assert_eq!(server.await??.len(), 1);
    Ok(())
}

#[tokio::test]
async fn rejects_invalid_role_and_empty_request_before_planning() {
    for (role, question) in [(usize::MAX, "review"), (0, "  ")] {
        let result = agents::run(
            Request {
                provider: &Provider::default(),
                role,
                question,
                history: &[],
                snippets: &[],
                cancel: &AtomicBool::new(false),
            },
            |_| panic!("invalid request planned"),
            |_| panic!("invalid request sent"),
        )
        .await;
        assert!(result.is_err());
    }
}
