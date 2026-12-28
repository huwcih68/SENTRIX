//! Local, read-only analysis. The caller supplies bytes, never file handles or paths to open.
//! Every finding refers to a 1-based input line or a verified JSON location.
//! Treat extracted text as untrusted data, including after best-effort masking.
#![forbid(unsafe_code)]

mod audit;
mod document;
mod logs;
mod rules;

use anyhow::{Result, ensure};
use regex::Regex;
pub use rules::RuleSet;
use std::sync::atomic::{AtomicBool, Ordering};

const MIB: usize = 1024 * 1024;
const MAX_INPUT: usize = 32 * MIB;
const MAX_TEXT: usize = 16 * MIB;
const MAX_LINE: usize = 128 * 1024;
const MAX_LINES: usize = 500_000;
const MAX_FINDINGS: usize = 500;
const MAX_DETAILS: usize = 200;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub title: String,
    pub severity: String,
    pub evidence: String,
    pub remediation: String,
}

#[derive(Default)]
pub struct Analysis {
    pub summary: String,
    pub findings: Vec<Finding>,
    pub details: Vec<String>,
    pub text: String,
    pub category: String,
}

impl Analysis {
    fn detail(&mut self, value: String) {
        if self.details.len() < MAX_DETAILS {
            self.details.push(value);
        }
    }

    fn add(&mut self, severity: &str, title: &str, evidence: String, remediation: &str) {
        if self.findings.len() < MAX_FINDINGS {
            self.findings.push(Finding {
                title: title.into(),
                severity: severity.into(),
                evidence,
                remediation: remediation.into(),
            });
        }
    }
}

fn checkpoint(flag: &AtomicBool) -> Result<()> {
    ensure!(!flag.load(Ordering::Relaxed), "Đã hủy phân tích");
    Ok(())
}

/// Import with only built-in checks. No global or cross-workspace rule cache.
pub fn analyze(name: &str, data: &[u8], cancelled: &AtomicBool) -> Result<Analysis> {
    analyze_with_rules(name, data, cancelled, &RuleSet::default())
}

/// Call from a bounded worker pool. Caller owns the workspace-specific rule set.
pub fn analyze_with_rules(
    name: &str,
    data: &[u8],
    cancelled: &AtomicBool,
    rules: &RuleSet,
) -> Result<Analysis> {
    checkpoint(cancelled)?;
    ensure!(
        !data.is_empty() && data.len() <= MAX_INPUT,
        "Tệp rỗng hoặc vượt quá 32 MiB"
    );
    ensure!(
        !name.is_empty() && name.len() <= 4096,
        "Tên tệp không hợp lệ"
    );
    let file = name
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    let ext = file.rsplit_once('.').map_or("", |(_, ext)| ext);
    let (raw, origin) = document::extract(ext, data, cancelled)?;
    let text = raw.trim_start_matches('\u{feff}');
    ensure!(
        text.len() <= MAX_TEXT && !text.trim().is_empty(),
        "Không có văn bản hoặc nội dung vượt quá 16 MiB"
    );
    ensure!(!text.contains('\0'), "Dữ liệu nhị phân không được hỗ trợ");

    let mut result = Analysis {
        category: "Knowledge".into(),
        ..Analysis::default()
    };
    result.detail(format!("{origin} · {} byte", data.len()));
    let mut audit = audit::Audit::new(&file, ext);
    if matches!(ext, "json" | "cdx" | "spdx") && text.len() <= 4 * MIB {
        audit.sbom(text, &mut result, rules, cancelled)?;
    }
    let is_log = matches!(ext, "log" | "jsonl" | "ndjson" | "eve")
        || matches!(
            file.as_str(),
            "syslog" | "messages" | "secure" | "auth" | "eve.json"
        )
        || file.contains(".log.");
    let json_logs = matches!(ext, "json" | "jsonl" | "ndjson" | "eve");
    let mut logs = logs::Logs::new(is_log)?;
    let mut line_count = 0;
    let mut hidden = 0;
    let mut private_key = false;
    // Omit an entire matching line. Arbitrary secrets may still occur in local documents.
    let sensitive = Regex::new(
        r#"(?ix)
        (?:password|passwd|pwd|secret|access[_-]?key(?:[_-]?id)?|api[_-]?key|private[_-]?key|
          token|authorization|cookie|x-auth-token)["']?\s*[:=]
        |\bbearer\s+\S+|\bsk-[a-z0-9_-]{12,}|://[^/\s:@]+:[^@\s/]+@
    "#,
    )?;
    let mut budget = rules::Budget::default();
    for (index, line) in text.lines().enumerate() {
        let n = index + 1;
        ensure!(n <= MAX_LINES, "Quá 500.000 dòng");
        if n % 256 == 1 {
            checkpoint(cancelled)?;
        }
        ensure!(
            line.len() <= MAX_LINE || audit.is_sbom(),
            "Dòng {n} vượt quá 128 KiB"
        );
        line_count = n;
        private_key |= line.contains("-----BEGIN ") && line.contains("PRIVATE KEY-----");
        let masked = private_key || sensitive.is_match(line);
        if masked {
            hidden += 1;
            result.text.push_str("[Đã ẩn]");
        } else {
            result.text.push_str(line);
        }
        if line.contains("-----END ") && line.contains("PRIVATE KEY-----") {
            private_key = false;
        }
        result.text.push('\n');
        ensure!(result.text.len() <= MAX_TEXT + 1, "Văn bản vượt quá 16 MiB");

        if !audit.is_sbom() {
            audit.check(n, line, &mut result);
            if is_log || json_logs {
                logs.check(n, line, &mut result, rules, &mut budget)?;
            }
            if !masked {
                rules.check_text(n, line, &mut result, &mut budget)?;
            }
        }
    }
    checkpoint(cancelled)?;
    if hidden > 0 {
        result.detail(format!(
            "Đã ẩn {hidden} dòng có thể chứa thông tin xác thực"
        ));
    }
    if audit.active() {
        result.category = "Audit".into();
        audit.finish(&mut result);
    } else {
        logs.finish(&mut result);
    }
    if result.findings.len() == MAX_FINDINGS {
        result
            .details
            .insert(0, format!("Chỉ giữ {MAX_FINDINGS} phát hiện đầu tiên"));
    }
    result.summary = format!("{line_count} dòng · {} phát hiện", result.findings.len());
    Ok(result)
}
