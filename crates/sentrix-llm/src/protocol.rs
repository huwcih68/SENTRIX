use crate::{Message, Provider};
use anyhow::{Result, ensure};
use serde_json::{Value, json};

/// The wire adapter only translates data. It never sees a credential or a client.
pub(crate) trait Protocol: Sync {
    fn auth_header(&self) -> &'static str;
    fn request(&self, p: &Provider, messages: &[Message]) -> Result<(String, Value)>;
    fn decode<'a>(&self, body: &'a Value) -> Frame<'a>;
    fn models(&self, body: &Value) -> Result<Vec<String>> {
        ids(body, "data", "id")
    }
}

#[derive(Default)]
pub(crate) struct Frame<'a> {
    pub text: Vec<&'a str>,
    pub input: Option<u64>,
    pub output: Option<u64>,
    pub done: bool,
}

pub(crate) fn protocol(p: &Provider) -> &'static dyn Protocol {
    match p.kind.as_str() {
        "Anthropic" => &Anthropic,
        "Gemini" => &Gemini,
        _ => &Compatible,
    }
}

fn ids(body: &Value, field: &str, id: &str) -> Result<Vec<String>> {
    let models = body[field]
        .as_array()
        .ok_or_else(|| anyhow::anyhow!("Unsupported model list"))?;
    let mut result: Vec<_> = models
        .iter()
        .filter_map(|m| m[id].as_str())
        .filter(|s| !s.is_empty() && s.len() <= 256 && !s.chars().any(char::is_control))
        .take(4096)
        .map(|s| s.trim_start_matches("models/").to_owned())
        .collect();
    result.sort_unstable();
    result.dedup();
    Ok(result)
}

struct Compatible;

impl Protocol for Compatible {
    fn auth_header(&self) -> &'static str {
        "authorization"
    }

    fn request(&self, p: &Provider, messages: &[Message]) -> Result<(String, Value)> {
        let mut body = json!({
            "model": p.model, "messages": messages, "stream": p.streaming
        });
        if p.kind == "OpenAI" {
            body["max_completion_tokens"] = json!(p.max_tokens);
            if p.streaming {
                body["stream_options"] = json!({"include_usage":true});
            }
        } else {
            body["max_tokens"] = json!(p.max_tokens);
        }
        // Several reasoning models reject explicit sampling parameters.
        if p.kind != "OpenAI"
            || !["gpt-5", "o1", "o3", "o4"]
                .iter()
                .any(|prefix| p.model.starts_with(prefix))
        {
            body["temperature"] = json!(p.temperature);
        }
        Ok(("chat/completions".into(), body))
    }

    fn decode<'a>(&self, body: &'a Value) -> Frame<'a> {
        let choice = &body["choices"][0];
        Frame {
            text: choice["delta"]["content"]
                .as_str()
                .or_else(|| choice["message"]["content"].as_str())
                .into_iter()
                .collect(),
            input: body["usage"]["prompt_tokens"].as_u64(),
            output: body["usage"]["completion_tokens"].as_u64(),
            done: choice["finish_reason"].is_string(),
        }
    }
}

fn split_system(messages: &[Message]) -> (String, Vec<&Message>) {
    let (system, rest): (Vec<_>, Vec<_>) = messages.iter().partition(|m| m.role == "system");
    (
        system
            .iter()
            .map(|m| m.content.as_str())
            .collect::<Vec<_>>()
            .join("\n"),
        rest,
    )
}

struct Anthropic;

impl Protocol for Anthropic {
    fn auth_header(&self) -> &'static str {
        "x-api-key"
    }

    fn request(&self, p: &Provider, messages: &[Message]) -> Result<(String, Value)> {
        let (system, messages) = split_system(messages);
        let mut body = json!({"model": p.model, "max_tokens": p.max_tokens,
            "stream": p.streaming, "messages": messages});
        if !system.is_empty() {
            body["system"] = json!(system);
        }
        if !["4-7", "4-8", "-5-"]
            .iter()
            .any(|version| p.model.contains(version))
        {
            body["temperature"] = json!(p.temperature);
        }
        Ok(("messages".into(), body))
    }

    fn decode<'a>(&self, body: &'a Value) -> Frame<'a> {
        let usage = if body["type"] == "message_start" {
            &body["message"]["usage"]
        } else {
            &body["usage"]
        };
        let text = if body["type"] == "content_block_delta" && body["delta"]["type"] == "text_delta"
        {
            body["delta"]["text"].as_str().into_iter().collect()
        } else {
            body["content"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|c| c["type"] == "text")
                .filter_map(|c| c["text"].as_str())
                .collect()
        };
        Frame {
            text,
            input: usage["input_tokens"].as_u64(),
            output: usage["output_tokens"].as_u64(),
            done: body["type"] == "message_stop",
        }
    }
}

struct Gemini;

impl Protocol for Gemini {
    fn auth_header(&self) -> &'static str {
        "x-goog-api-key"
    }

    fn request(&self, p: &Provider, messages: &[Message]) -> Result<(String, Value)> {
        let model = p.model.strip_prefix("models/").unwrap_or(&p.model);
        ensure!(
            !model.is_empty()
                && model
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b)),
            "Invalid Gemini model ID"
        );
        let (system, messages) = split_system(messages);
        let contents: Vec<_> = messages
            .iter()
            .map(|m| {
                let role = if m.role == "assistant" {
                    "model"
                } else {
                    "user"
                };
                json!({"role":role,"parts":[{"text":m.content}]})
            })
            .collect();
        let mut body = json!({"contents":contents,"generationConfig":{
            "temperature":p.temperature,"maxOutputTokens":p.max_tokens
        }});
        if !system.is_empty() {
            body["systemInstruction"] = json!({"parts":[{"text":system}]});
        }
        let action = if p.streaming {
            "streamGenerateContent?alt=sse"
        } else {
            "generateContent"
        };
        Ok((format!("models/{model}:{action}"), body))
    }

    fn decode<'a>(&self, body: &'a Value) -> Frame<'a> {
        let candidate = &body["candidates"][0];
        let text = candidate["content"]["parts"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|c| c["thought"] != true)
            .filter_map(|c| c["text"].as_str())
            .collect();
        let usage = &body["usageMetadata"];
        Frame {
            text,
            input: usage["promptTokenCount"].as_u64(),
            output: usage["candidatesTokenCount"]
                .as_u64()
                .map(|n| n.saturating_add(usage["thoughtsTokenCount"].as_u64().unwrap_or(0))),
            done: candidate["finishReason"].is_string(),
        }
    }

    fn models(&self, body: &Value) -> Result<Vec<String>> {
        ids(body, "models", "name")
    }
}
