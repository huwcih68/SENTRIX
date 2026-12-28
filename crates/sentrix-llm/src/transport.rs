use crate::protocol::{Protocol, protocol};
use crate::{Message, Provider, Usage, vault};
use anyhow::{Result, anyhow, bail, ensure};
use reqwest::{
    Client, Response,
    header::{HeaderMap, HeaderValue},
};
use secrecy::{ExposeSecret, SecretString};
use serde_json::Value;
use std::{
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};
use tokio::time::{sleep, timeout};
use zeroize::Zeroizing;

const MAX_BODY: usize = 8 * 1024 * 1024;
const MAX_EVENT: usize = 1024 * 1024;

fn headers(wire: &dyn Protocol, key: Option<&SecretString>) -> Result<HeaderMap> {
    let mut result = HeaderMap::new();
    let name = wire.auth_header();
    if name == "x-api-key" {
        result.insert("anthropic-version", HeaderValue::from_static("2023-06-01"));
    }
    if let Some(key) = key {
        let prefix = if name == "authorization" {
            "Bearer "
        } else {
            ""
        };
        let token = Zeroizing::new(format!("{prefix}{}", key.expose_secret()));
        let mut value = HeaderValue::from_str(&token).map_err(|_| anyhow!("Invalid API key"))?;
        value.set_sensitive(true);
        result.insert(name, value);
    }
    Ok(result)
}

// Space every attempt, including retries, across callers targeting the same base URL.
pub(super) async fn pace(p: &Provider) -> Result<()> {
    use std::{
        collections::HashMap,
        sync::{LazyLock, Mutex},
    };
    use tokio::time::Instant;
    static NEXT: LazyLock<Mutex<HashMap<String, Instant>>> = LazyLock::new(Default::default);
    if p.requests_per_minute == 0 {
        return Ok(());
    }
    let endpoint = p.endpoint()?.as_str().trim_end_matches('/').to_string();
    loop {
        let wait_until = {
            let now = Instant::now();
            let mut slots = NEXT
                .lock()
                .map_err(|_| anyhow!("Provider limiter unavailable"))?;
            slots.retain(|_, time| *time > now);
            if let Some(&when) = slots.get(&endpoint) {
                when
            } else {
                slots.insert(
                    endpoint,
                    now + Duration::from_secs_f64(60.0 / f64::from(p.requests_per_minute)),
                );
                return Ok(());
            }
        };
        tokio::time::sleep_until(wait_until).await;
    }
}
async fn send(
    p: &Provider,
    path: &str,
    body: Option<&Value>,
    key: Option<&SecretString>,
) -> Result<Response> {
    let url = format!("{}/{}", p.endpoint()?.as_str().trim_end_matches('/'), path);
    let client = Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(10))
        .build()
        .map_err(|_| anyhow!("Could not initialize HTTPS client"))?;
    let headers = headers(protocol(p), key)?;
    for attempt in 0..=p.retries {
        pace(p).await?;
        let request = match body {
            Some(body) => client.post(&url).json(body),
            None => client.get(&url),
        };
        match request.headers(headers.clone()).send().await {
            Ok(response) => {
                let code = response.status();
                if code.is_success() {
                    return Ok(response);
                }
                if attempt == p.retries || !matches!(code.as_u16(), 429 | 502 | 503 | 504) {
                    // Response bodies and error URLs may contain secrets.
                    bail!("Provider returned HTTP {}", code.as_u16());
                }
            }
            Err(err) if !err.is_connect() || attempt == p.retries => {
                bail!("Provider connection failed. Check address, TLS and service availability");
            }
            Err(_) => {}
        }
        sleep(Duration::from_millis(250 << attempt)).await;
    }
    bail!("Provider retry limit reached")
}

fn parse(bytes: &[u8]) -> Result<Value> {
    let body: Value =
        serde_json::from_slice(bytes).map_err(|_| anyhow!("Malformed provider response"))?;
    ensure!(
        body["error"].is_null() && body["type"] != "error",
        "Provider reported an error"
    );
    Ok(body)
}

async fn json_body(mut response: Response) -> Result<Value> {
    let mut body = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|_| anyhow!("Provider response interrupted"))?
    {
        ensure!(
            body.len() + chunk.len() <= MAX_BODY,
            "Provider response exceeds size limit"
        );
        body.extend_from_slice(&chunk);
    }
    parse(&body)
}

/// List model identifiers using the same endpoint, vault and TLS policy as chat.
pub async fn models(provider: &Provider) -> Result<Vec<String>> {
    list(provider, vault::load(provider)).await
}

/// Read-only probe. A draft key is used only for this request, never persisted.
pub async fn discover(
    provider: &Provider,
    draft_key: &str,
    cancelled: &AtomicBool,
) -> Result<Vec<String>> {
    let credentials = async {
        if draft_key.is_empty() {
            vault::load(provider).await
        } else {
            vault::validate_key(draft_key)?;
            Ok(Some(SecretString::from(draft_key.to_owned())))
        }
    };
    tokio::select! {
        biased;
        _ = wait_cancel(cancelled) => bail!("Model discovery cancelled"),
        result = list(provider, credentials) => result,
    }
}

pub(super) async fn list(
    provider: &Provider,
    credentials: impl Future<Output = Result<Option<SecretString>>>,
) -> Result<Vec<String>> {
    provider.validate()?;
    timeout(Duration::from_secs(provider.timeout_secs), async {
        let key = credentials.await?;
        let response = send(provider, "models", None, key.as_ref()).await?;
        protocol(provider).models(&json_body(response).await?)
    })
    .await
    .map_err(|_| anyhow!("Model discovery timed out"))?
}

struct Output<'a> {
    wire: &'a dyn Protocol,
    on_delta: &'a mut (dyn FnMut(&str) + Send),
    input: Option<u64>,
    output: Option<u64>,
    text_bytes: usize,
    text_limit: usize,
    done: bool,
}

impl Output<'_> {
    fn accept(&mut self, value: &Value) -> Result<()> {
        let frame = self.wire.decode(value);
        ensure!(
            frame.input.is_none_or(|n| n <= u32::MAX as u64)
                && frame.output.is_none_or(|n| n <= u32::MAX as u64),
            "Invalid provider usage counters"
        );
        self.input = frame.input.or(self.input);
        self.output = frame.output.or(self.output);
        self.done |= frame.done;
        for text in frame.text {
            self.text_bytes += text.len();
            ensure!(
                self.text_bytes <= self.text_limit,
                "Model output exceeds size limit"
            );
            if !text.is_empty() {
                (self.on_delta)(text);
            }
        }
        Ok(())
    }

    fn event(&mut self, data: &[u8]) -> Result<bool> {
        if data.trim_ascii() == b"[DONE]" {
            self.done = true;
            return Ok(true);
        }
        if !data.is_empty() {
            self.accept(&parse(data)?)?;
        }
        Ok(false)
    }

    async fn stream(&mut self, mut response: Response) -> Result<()> {
        // Parse complete SSE lines, not TCP chunks. A split UTF-8 sequence must
        // remain bytes until its entire JSON event has arrived.
        let mut line = Vec::new();
        let mut data = Vec::new();
        let mut total = 0;
        while let Some(chunk) = response
            .chunk()
            .await
            .map_err(|_| anyhow!("Provider stream interrupted"))?
        {
            total += chunk.len();
            ensure!(total <= MAX_BODY, "Provider stream exceeds size limit");
            for &byte in chunk.iter() {
                if byte != b'\n' {
                    line.push(byte);
                    ensure!(
                        line.len() + data.len() <= MAX_EVENT,
                        "SSE event exceeds size limit"
                    );
                    continue;
                }
                if line.last() == Some(&b'\r') {
                    line.pop();
                }
                if line.is_empty() {
                    if self.event(&data)? {
                        return Ok(());
                    }
                    data.clear();
                } else if let Some(payload) = line.strip_prefix(b"data:") {
                    if !data.is_empty() {
                        data.push(b'\n');
                    }
                    data.extend_from_slice(payload);
                }
                line.clear();
            }
        }
        if let Some(payload) = line.strip_prefix(b"data:") {
            data.extend_from_slice(payload);
        }
        self.event(&data)?;
        ensure!(self.done, "Provider stream ended early");
        Ok(())
    }
}

fn validate_messages(provider: &Provider, messages: &[Message]) -> Result<u64> {
    provider.validate()?;
    ensure!(!provider.model.trim().is_empty(), "Choose a model ID");
    ensure!(
        !messages.is_empty() && messages.len() <= 512 && messages.iter().any(|m| m.role == "user"),
        "Missing user message or too much history"
    );
    let mut bytes = 0u64;
    for m in messages {
        ensure!(
            matches!(m.role.as_str(), "user" | "system" | "assistant"),
            "Invalid role"
        );
        bytes += m.content.len() as u64 + 12;
    }
    // Conservative preflight reservation. Server tokenization is model-specific.
    ensure!(
        bytes + provider.max_tokens as u64
            <= provider.context_window.min(provider.token_budget) as u64,
        "Context or token budget exceeded. Shorten the conversation or raise the limit"
    );
    Ok(bytes.div_ceil(3))
}

async fn wait_cancel(cancelled: &AtomicBool) {
    while !cancelled.load(Ordering::Relaxed) {
        sleep(Duration::from_millis(40)).await;
    }
}

/// Streams visible answer text only. The caller must authorize any cloud context
/// before invoking this function. Dropping the future closes the request.
pub async fn chat(
    provider: &Provider,
    messages: &[Message],
    cancelled: &AtomicBool,
    on_delta: impl FnMut(&str) + Send,
) -> Result<Usage> {
    generate(
        provider,
        messages,
        cancelled,
        on_delta,
        vault::load(provider),
    )
    .await
}

pub(super) async fn generate(
    provider: &Provider,
    messages: &[Message],
    cancelled: &AtomicBool,
    mut on_delta: impl FnMut(&str) + Send,
    credentials: impl Future<Output = Result<Option<SecretString>>>,
) -> Result<Usage> {
    let input_estimate = validate_messages(provider, messages)?;
    let wire = protocol(provider);
    let job = async {
        let (path, body) = wire.request(provider, messages)?;
        let key = credentials.await?;
        let response = send(provider, &path, Some(&body), key.as_ref()).await?;
        let mut output = Output {
            wire,
            on_delta: &mut on_delta,
            input: None,
            output: None,
            text_bytes: 0,
            text_limit: provider.max_tokens as usize * 32,
            done: false,
        };
        let is_json = response
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .is_some_and(|v| v.starts_with("application/json"));
        if provider.streaming && !is_json {
            output.stream(response).await?;
        } else {
            output.accept(&json_body(response).await?)?;
        }
        ensure!(output.text_bytes > 0, "Provider returned no visible text");
        Ok(Usage {
            input: output.input.unwrap_or(input_estimate),
            output: output
                .output
                .unwrap_or((output.text_bytes as u64).div_ceil(3)),
            estimated: output.input.is_none() || output.output.is_none(),
        })
    };
    tokio::select! {
        biased;
        _ = wait_cancel(cancelled) => Err(anyhow!("Generation cancelled")),
        result = timeout(Duration::from_secs(provider.timeout_secs), job) =>
            result.map_err(|_| anyhow!("Generation timed out"))?,
    }
}
