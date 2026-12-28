//! Explicitly configured workspace rules. A document containing a rule never installs it.
use crate::{Analysis, MIB};
use anyhow::{Result, anyhow, bail, ensure};
use regex::Regex;
use serde_json::Value;
use std::{
    collections::{HashMap, HashSet},
    net::IpAddr,
};

#[derive(Default)]
pub struct RuleSet {
    iocs: HashSet<String>,
    advisories: HashMap<String, HashSet<String>>,
    advisory_count: usize,
    sigma: Vec<Sigma>,
    yara: Vec<Literal>,
}

struct Literal {
    name: String,
    needle: String,
    nocase: bool,
}

struct Sigma {
    title: String,
    level: &'static str,
    windows: bool,
    fields: Vec<Field>,
}

struct Field {
    name: String,
    op: Operator,
    choices: Vec<String>,
}

enum Operator {
    Equal,
    Contains,
    Prefix,
    Suffix,
}

#[derive(Default)]
pub(super) struct Budget(usize);

impl Budget {
    fn charge(&mut self, bytes: usize, repetitions: usize) -> Result<()> {
        self.0 = self.0.saturating_add(bytes.saturating_mul(repetitions));
        ensure!(
            self.0 <= 256 * MIB,
            "Vượt ngân sách so khớp quy tắc. Hãy chia tệp hoặc giảm số quy tắc."
        );
        Ok(())
    }
}

pub(super) fn is_cve(value: &str) -> bool {
    let Some((year, number)) = value.strip_prefix("CVE-").and_then(|v| v.split_once('-')) else {
        return false;
    };
    year.len() == 4
        && (4..=12).contains(&number.len())
        && year
            .bytes()
            .chain(number.bytes())
            .all(|b| b.is_ascii_digit())
}

fn scalar(value: &Value) -> Option<String> {
    match value {
        Value::String(s) => Some(s.to_ascii_lowercase()),
        Value::Number(_) | Value::Bool(_) => Some(value.to_string()),
        _ => None,
    }
}

impl RuleSet {
    /// Match a complete IP, hostname, MD5, SHA-1 or SHA-256 token. No DNS resolution.
    pub fn add_ioc(&mut self, value: &str) -> Result<()> {
        ensure!(
            self.iocs.len() < 10_000 && value.len() <= 253,
            "Danh mục IOC quá lớn"
        );
        let value = value.trim().to_ascii_lowercase();
        let domain = value.contains('.')
            && value.bytes().any(|b| b.is_ascii_alphabetic())
            && value.split('.').all(|part| {
                (1..=63).contains(&part.len())
                    && !part.starts_with('-')
                    && !part.ends_with('-')
                    && part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
            });
        let hash =
            matches!(value.len(), 32 | 40 | 64) && value.bytes().all(|b| b.is_ascii_hexdigit());
        let ip = value.parse::<IpAddr>().ok();
        ensure!(domain || hash || ip.is_some(), "IOC không hợp lệ");
        self.iocs.insert(ip.map_or(value, |ip| ip.to_string()));
        Ok(())
    }

    /// Match a versioned PURL exactly, including qualifiers. Never infer vulnerable version ranges.
    pub fn add_cve(&mut self, purl: &str, cve: &str) -> Result<()> {
        let versioned = purl.starts_with("pkg:")
            && purl.rsplit_once('@').is_some_and(|(name, v)| {
                name.contains('/') && !v.is_empty() && !v.starts_with(['?', '#'])
            });
        ensure!(
            self.advisory_count < 10_000
                && purl.len() <= 512
                && versioned
                && !purl.contains(char::is_whitespace)
                && is_cve(cve),
            "Cần PURL có phiên bản, mã CVE hợp lệ và tối đa 10.000 cặp"
        );
        let entries = self.advisories.entry(purl.to_owned()).or_default();
        ensure!(entries.len() < 64, "Quá 64 CVE trên một PURL");
        if entries.insert(cve.to_owned()) {
            self.advisory_count += 1;
        }
        Ok(())
    }

    pub(super) fn cve_count(&self) -> usize {
        self.advisories.len()
    }

    pub(super) fn cves(&self, purl: &str) -> impl Iterator<Item = &String> {
        self.advisories.get(purl).into_iter().flatten()
    }

    /// Accept only one text string and its exact identifier as the condition.
    pub fn add_yara(&mut self, source: &str) -> Result<()> {
        ensure!(
            self.yara.len() < 32 && source.len() <= 4096,
            "Vượt giới hạn quy tắc YARA"
        );
        let parser = Regex::new(
            r#"(?x)\A\s*rule\s+([a-zA-Z_][a-zA-Z_0-9]{0,95})\s*\{
            \s*strings\s*:\s*\$([a-zA-Z_][a-zA-Z_0-9]*)\s*=\s*"([^"\\\r\n]{1,256})"
            (?:\s+(nocase))?\s+condition\s*:\s*\$([a-zA-Z_][a-zA-Z_0-9]*)\s*\}\s*\z"#,
        )?;
        let captures = parser
            .captures(source)
            .ok_or_else(|| anyhow!("Cú pháp YARA ngoài tập hỗ trợ"))?;
        ensure!(
            captures[2] == captures[5] && captures[3].is_ascii(),
            "Cần một chuỗi ASCII và đúng tên biến"
        );
        let nocase = captures.get(4).is_some();
        self.yara.push(Literal {
            name: captures[1].into(),
            needle: if nocase {
                captures[3].to_ascii_lowercase()
            } else {
                captures[3].into()
            },
            nocase,
        });
        Ok(())
    }

    /// One Sigma selection with conjunctive JSON fields and disjunctive scalar choices.
    pub fn add_sigma(&mut self, yaml: &str) -> Result<()> {
        ensure!(
            self.sigma.len() < 32 && yaml.len() <= 16 * 1024,
            "Vượt giới hạn quy tắc Sigma"
        );
        let mut limits = serde_saphyr::Budget::default();
        limits.max_aliases = 0;
        limits.max_anchors = 0;
        limits.max_events = 2048;
        limits.max_depth = 20;
        limits.flow_nesting_limit = 20;
        let mut options = serde_saphyr::Options::default();
        options.budget = Some(limits);
        options.reject_unsupported_tags = true;
        options.duplicate_keys = serde_saphyr::DuplicateKeyPolicy::Error;
        let rule: Value = serde_saphyr::from_str_with_options(yaml, options)
            .map_err(|_| anyhow!("YAML không hợp lệ hoặc vượt quá giới hạn"))?;
        let title = rule["title"]
            .as_str()
            .ok_or_else(|| anyhow!("Thiếu title"))?;
        ensure!(
            (1..=160).contains(&title.len()) && !title.contains(char::is_control),
            "Tên quy tắc không hợp lệ"
        );
        let level = match rule["level"].as_str().unwrap_or("informational") {
            "critical" => "Critical",
            "high" => "High",
            "medium" => "Medium",
            "low" => "Low",
            "informational" => "Informational",
            _ => bail!("Mức độ Sigma không hợp lệ"),
        };
        let windows = if let Some(source) = rule.get("logsource") {
            let source = source
                .as_object()
                .ok_or_else(|| anyhow!("logsource cần là ánh xạ"))?;
            ensure!(
                source.is_empty()
                    || (source.len() == 1
                        && source.get("product").and_then(Value::as_str) == Some("windows")),
                "Chỉ hỗ trợ logsource trống hoặc product windows"
            );
            !source.is_empty()
        } else {
            false
        };
        let detection = rule["detection"]
            .as_object()
            .ok_or_else(|| anyhow!("Thiếu detection"))?;
        ensure!(
            detection.len() == 2 && rule["detection"]["condition"] == "selection",
            "Chỉ hỗ trợ condition selection"
        );
        let selection = rule["detection"]["selection"]
            .as_object()
            .ok_or_else(|| anyhow!("Thiếu selection"))?;
        ensure!(
            (1..=16).contains(&selection.len()),
            "Chỉ hỗ trợ từ 1 đến 16 trường"
        );
        let mut fields = Vec::new();
        for (key, value) in selection {
            let (name, modifier) = key.split_once('|').unwrap_or((key, ""));
            ensure!(
                !name.is_empty() && name.len() <= 128,
                "Tên trường không hợp lệ"
            );
            let op = match modifier {
                "" => Operator::Equal,
                "contains" => Operator::Contains,
                "startswith" => Operator::Prefix,
                "endswith" => Operator::Suffix,
                _ => bail!("Toán tử Sigma chưa hỗ trợ"),
            };
            let values = value
                .as_array()
                .map_or(std::slice::from_ref(value), Vec::as_slice);
            ensure!(
                (1..=16).contains(&values.len()),
                "Chỉ hỗ trợ tối đa 16 giá trị mỗi trường"
            );
            let mut choices = Vec::new();
            for value in values {
                let text = scalar(value).ok_or_else(|| anyhow!("Cần giá trị vô hướng"))?;
                ensure!(
                    (1..=256).contains(&text.len()) && !text.contains(['*', '?']),
                    "Không hỗ trợ wildcard hoặc giá trị rỗng"
                );
                choices.push(text);
            }
            fields.push(Field {
                name: name.into(),
                op,
                choices,
            });
        }
        self.sigma.push(Sigma {
            title: title.into(),
            level,
            windows,
            fields,
        });
        Ok(())
    }

    pub(super) fn check_json(
        &self,
        n: usize,
        event: &Value,
        out: &mut Analysis,
        budget: &mut Budget,
    ) -> Result<()> {
        'rules: for rule in &self.sigma {
            if rule.windows
                && event.get("EventID").is_none()
                && event.pointer("/Event/System/EventID").is_none()
            {
                continue;
            }
            for field in &rule.fields {
                budget.charge(64, 1)?;
                let Some(value) = event.get(&field.name).and_then(scalar) else {
                    continue 'rules;
                };
                budget.charge(value.len(), field.choices.len())?;
                if !field.choices.iter().any(|p| match field.op {
                    Operator::Equal => &value == p,
                    Operator::Contains => value.contains(p),
                    Operator::Prefix => value.starts_with(p),
                    Operator::Suffix => value.ends_with(p),
                }) {
                    continue 'rules;
                }
            }
            out.add(rule.level, &format!("Sigma · {}", rule.title), format!("Dòng {n} · khớp {} trường", rule.fields.len()),
                "Xác minh dữ liệu nguồn, phạm vi logsource và các trường hợp dương tính giả của quy tắc.");
            out.category = "Threat".into();
        }
        Ok(())
    }

    pub(super) fn check_text(
        &self,
        n: usize,
        line: &str,
        out: &mut Analysis,
        budget: &mut Budget,
    ) -> Result<()> {
        if self.iocs.is_empty() && self.yara.is_empty() {
            return Ok(());
        }
        budget.charge(line.len().max(16), 1 + self.yara.len())?;
        let lower = line.to_ascii_lowercase();
        if !self.iocs.is_empty() {
            let found = lower
                .split(|c: char| !c.is_ascii_alphanumeric() && !matches!(c, '.' | '-' | ':'))
                .any(|token| {
                    let token = token.trim_end_matches('.');
                    if token.contains(':')
                        && let Ok(ip) = token.parse::<IpAddr>()
                    {
                        return self.iocs.contains(&ip.to_string());
                    }
                    token
                        .split(':')
                        .any(|part| !part.is_empty() && self.iocs.contains(part))
                });
            if found {
                out.add(
                    "Medium",
                    "Trùng IOC cục bộ",
                    format!("Dòng {n} · so khớp nguyên chỉ báo"),
                    "Kiểm tra tuổi thọ IOC, nguồn tình báo và lý do xuất hiện trong tệp.",
                );
                out.category = "Threat".into();
            }
        }
        for rule in &self.yara {
            let haystack = if rule.nocase { lower.as_str() } else { line };
            if let Some(offset) = haystack.find(&rule.needle) {
                out.add(
                    "Medium",
                    &format!("YARA · {}", rule.name),
                    format!("Dòng {n} · byte {}", offset + 1),
                    "Xem ngữ cảnh chuỗi. Một chuỗi đơn lẻ không đủ để xác nhận mã độc.",
                );
                out.category = "Threat".into();
            }
        }
        Ok(())
    }
}
