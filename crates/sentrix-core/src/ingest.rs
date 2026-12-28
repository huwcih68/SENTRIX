//! The digest is calculated on exactly the stream passed to the decoder.
use crate::{Finding, InputError, Record, id, now};
use anyhow::{Result, ensure};
use sentrix_analysis::RuleSet;
use sha2::{Digest, Sha256};
use std::{
    fs::File,
    io::{BufReader, Read},
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
    time::Instant,
};

struct Meter<'a> {
    file: BufReader<File>,
    hash: Sha256,
    n: u64,
    limit: u64,
    cancel: &'a AtomicBool,
}
impl Read for Meter<'_> {
    fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> {
        if self.cancel.load(Ordering::Relaxed) {
            return Err(std::io::Error::other(InputError::Cancelled));
        }
        let n = self.file.read(b)?;
        self.n += n as u64;
        if self.n > self.limit {
            return Err(std::io::Error::other(InputError::Limit));
        }
        self.hash.update(&b[..n]);
        Ok(n)
    }
}
pub fn load_rules(rows: &[(String, String)]) -> Result<RuleSet> {
    let mut r = RuleSet::default();
    for (kind, body) in rows {
        match kind.as_str() {
            "Sigma" => r.add_sigma(body)?,
            "YARA" => r.add_yara(body)?,
            "IOC" => r.add_ioc(body.trim())?,
            "CVE" => {
                let (p, c) = body
                    .trim()
                    .split_once(' ')
                    .ok_or(anyhow::anyhow!("purl CVE-ID"))?;
                r.add_cve(p, c)?
            }
            _ => anyhow::bail!("Unknown rule"),
        }
    }
    Ok(r)
}
pub fn inspect(path: &Path, cancel: &AtomicBool, rules: &RuleSet) -> Result<(Record, String)> {
    inspect_with_frames(path, cancel, rules, |_, _, _, _, _| {})
}
pub fn inspect_with_frames(
    path: &Path,
    cancel: &AtomicBool,
    rules: &RuleSet,
    visit: impl FnMut(u64, u16, Option<i128>, u32, &[u8]),
) -> Result<(Record, String)> {
    let start = Instant::now();
    ensure!(path.symlink_metadata()?.is_file(), InputError::Path);
    let file = File::open(path)?;
    let meta = file.metadata()?;
    ensure!(meta.is_file(), InputError::Path);
    let name = path
        .file_name()
        .ok_or(InputError::Path)?
        .to_string_lossy()
        .replace(char::is_control, " ");
    let suffix = path
        .extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_lowercase();
    let capture = matches!(suffix.as_str(), "pcap" | "pcapng" | "cap");
    let limit = if capture { 4u64 << 30 } else { 32 << 20 };
    ensure!(meta.len() <= limit, InputError::Limit);
    let mut input = Meter {
        file: BufReader::new(file),
        hash: Sha256::new(),
        n: 0,
        limit,
        cancel,
    };
    let mut findings = vec![];
    let mut add = |agent: &str,
                   title: String,
                   severity: String,
                   evidence: String,
                   remediation: String,
                   frame| {
        if !evidence.trim().is_empty()
            && !findings
                .iter()
                .any(|f: &Finding| f.evidence == evidence && f.title == title)
        {
            findings.push(Finding {
                frame,
                id: id(),
                title,
                severity,
                evidence,
                remediation,
                agent: agent.into(),
                status: "Open".into(),
                confidence: "Needs review".into(),
            })
        }
    };
    let (category, summary, details, text) = if capture {
        let a = sentrix_network::analyze_with_frames(&mut input, cancel, visit)?;
        std::io::copy(&mut input, &mut std::io::sink())?;
        let wireless = a
            .details
            .iter()
            .any(|s| s.contains("BSSID") || s.contains("802.11") || s.contains("SSID"));
        for f in a.findings {
            add(
                if f.evidence.contains("BSSID") {
                    "Wireless"
                } else {
                    "Network"
                },
                f.title,
                f.severity,
                f.evidence,
                f.remediation,
                Some(f.source),
            )
        }
        let text = format!("{}\n{}", a.summary, a.details.join("\n"));
        (
            if wireless { "Wireless" } else { "Network" }.to_string(),
            a.summary,
            a.details,
            text,
        )
    } else {
        let mut data = vec![];
        input.read_to_end(&mut data)?;
        let a = sentrix_analysis::analyze_with_rules(&name, &data, cancel, rules)?;
        for f in a.findings {
            add(
                &a.category,
                f.title,
                f.severity,
                f.evidence,
                f.remediation,
                None,
            )
        }
        (a.category, a.summary, a.details, a.text)
    };
    ensure!(input.n == meta.len(), "File changed while reading");
    ensure!(!cancel.load(Ordering::Relaxed), InputError::Cancelled);
    let r = Record {
        id: id(),
        name,
        sha256: format!("{:x}", input.hash.finalize()),
        bytes: input.n,
        category,
        summary,
        created: now(),
        details,
        findings,
        elapsed_ms: start.elapsed().as_millis() as u64,
    };
    Ok((r, text))
}
