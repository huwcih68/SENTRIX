//! Text-only model clients. No response, including tool calls, can trigger actions.
#![forbid(unsafe_code)]

mod protocol;
mod transport;
mod vault;

pub use transport::{chat, discover, models};
pub use vault::{delete_key, save_key};

use anyhow::{Result, ensure};
use reqwest::Url;
use serde::{Deserialize, Serialize};
use std::net::IpAddr;

/// Public settings only. Never serialize credentials, headers or URL parameters.
#[derive(Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Provider {
    pub kind: String,
    /// Zero is the original, unsuffixed profile and vault account.
    pub slot: u8,
    pub base_url: String,
    pub model: String,
    pub temperature: f32,
    pub max_tokens: u32,
    pub context_window: u32,
    pub timeout_secs: u64,
    pub retries: u8,
    pub streaming: bool,
    pub token_budget: u32,
    pub requests_per_minute: u32,
    pub usd_per_million: Option<[f64; 2]>,
}

impl std::fmt::Debug for Provider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Provider")
            .field("local", &self.is_local())
            .finish_non_exhaustive()
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Message {
    pub role: String,
    pub content: String,
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct Usage {
    pub input: u64,
    pub output: u64,
    pub estimated: bool,
}

impl Default for Provider {
    fn default() -> Self {
        Self::preset("Ollama")
    }
}

impl Provider {
    pub fn preset(kind: &str) -> Self {
        let (base, model) = match kind {
            "Ollama" => ("http://127.0.0.1:11434/v1", ""),
            "LM Studio" => ("http://127.0.0.1:1234/v1", ""),
            "OpenAI" => ("https://api.openai.com/v1", ""),
            "Anthropic" => ("https://api.anthropic.com/v1", ""),
            "Gemini" => ("https://generativelanguage.googleapis.com/v1beta", ""),
            "DeepSeek" => ("https://api.deepseek.com/v1", ""),
            _ => ("", ""),
        };
        Self {
            kind: kind.into(),
            slot: 0,
            base_url: base.into(),
            model: model.into(),
            temperature: 0.2,
            max_tokens: 1024,
            context_window: 8192,
            timeout_secs: 90,
            retries: 1,
            streaming: true,
            token_budget: 8192,
            requests_per_minute: 0,
            usd_per_million: None,
        }
    }

    pub fn route(&self) -> String {
        if self.slot == 0 {
            self.kind.clone()
        } else {
            format!("{} #{}", self.kind, u16::from(self.slot) + 1)
        }
    }

    pub fn estimate_usd(&self, usage: Usage) -> Option<f64> {
        self.usd_per_million
            .map(|[i, o]| (i * usage.input as f64 + o * usage.output as f64) / 1_000_000.0)
    }
    fn endpoint(&self) -> Result<Url> {
        let raw = &self.base_url;
        ensure!(
            raw.len() <= 2048
                && !raw.chars().any(char::is_whitespace)
                && !raw.contains(['\\', '@', '%'])
                && !raw.split('/').any(|s| matches!(s, "." | "..")),
            "Invalid endpoint"
        );
        let url = Url::parse(raw).map_err(|_| anyhow::anyhow!("Invalid endpoint"))?;
        ensure!(
            url.has_host()
                && url.username().is_empty()
                && url.password().is_none()
                && url.query().is_none()
                && url.fragment().is_none()
                && (url.scheme() == "https" || (url.scheme() == "http" && loopback(&url))),
            "Use HTTPS or a numeric loopback HTTP address without credentials, query or fragment"
        );
        Ok(url)
    }

    pub fn is_local(&self) -> bool {
        self.endpoint().is_ok_and(|url| loopback(&url))
    }

    /// Model selection can occur after listing the endpoint's models.
    pub fn validate(&self) -> Result<()> {
        self.endpoint()?;
        ensure!(self.slot < 8, "Invalid provider profile");
        ensure!(
            self.requests_per_minute <= 6000
                && self
                    .usd_per_million
                    .is_none_or(|rates| rates.iter().all(|r| (0.0..=1_000_000.0).contains(r))),
            "Invalid provider pricing or request limit"
        );
        ensure!(
            matches!(
                self.kind.as_str(),
                "OpenAI"
                    | "Ollama"
                    | "LM Studio"
                    | "Anthropic"
                    | "Gemini"
                    | "DeepSeek"
                    | "Custom"
                    | "OpenAI-compatible"
            ),
            "Unknown provider"
        );
        ensure!(
            self.model.len() <= 256 && !self.model.chars().any(char::is_control),
            "Invalid model ID"
        );
        ensure!(
            (0.0..=2.0).contains(&self.temperature)
                && (self.kind != "Anthropic" || self.temperature <= 1.0),
            "Invalid temperature"
        );
        ensure!(
            (1..=131072).contains(&self.max_tokens)
                && (1..=4_194_304).contains(&self.context_window)
                && self.max_tokens < self.context_window.min(self.token_budget),
            "Check token, context and budget limits"
        );
        ensure!(
            (1..=900).contains(&self.timeout_secs) && self.retries <= 3,
            "Invalid timeout or retry limit"
        );
        Ok(())
    }
}

fn loopback(url: &Url) -> bool {
    url.host_str()
        .and_then(|h| h.trim_matches(['[', ']']).parse::<IpAddr>().ok())
        .is_some_and(|ip| ip.is_loopback())
}

#[cfg(test)]
mod tests;
