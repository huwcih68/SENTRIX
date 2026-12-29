//! The digest is calculated on exactly the stream passed to the decoder.
use crate::{Finding, InputError, Record, id, now};
use anyhow::{Result, ensure};
use sentrix_analysis::RuleSet;
use sha2::{Digest, Sha256};
use std::{
    fs::File,
    io::{BufReader, Read, Seek},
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
    let (r, text, _) = inspect_indexed(path, cancel, rules, visit)?;
    Ok((r, text))
}
pub fn inspect_indexed(
    path: &Path,
    cancel: &AtomicBool,
    rules: &RuleSet,
    mut visit: impl FnMut(u64, u16, Option<i128>, u32, &[u8]),
) -> Result<(Record, String, Option<crate::exposure::Snapshot>)> {
    inspect_decoded(path, cancel, rules, |pos, link, ts, len, b, _| {
        visit(pos, link, ts, len, b)
    })
}

pub fn inspect_decoded(
    path: &Path,
    cancel: &AtomicBool,
    rules: &RuleSet,
    mut visit: impl FnMut(u64, u16, Option<i128>, u32, &[u8], sentrix_network::frame::Header),
) -> Result<(Record, String, Option<crate::exposure::Snapshot>)> {
    let start = Instant::now();
    let mut snapshot;
    ensure!(path.symlink_metadata()?.is_file(), InputError::Path);
    let mut file = File::open(path)?;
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
    let mut magic = [0; 4];
    let capture = file.read(&mut magic)? == 4
        && matches!(
            u32::from_be_bytes(magic),
            0xd4c3b2a1 | 0xa1b2c3d4 | 0xa1b23c4d | 0x4d3cb2a1 | 0x0a0d0d0a
        );
    file.rewind()?;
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
        let mut observations = crate::exposure::Snapshot {
            format: if magic == [10, 13, 13, 10] {
                "PCAPNG"
            } else {
                "PCAP"
            }
            .into(),
            ..Default::default()
        };
        let a = sentrix_network::analyze_with_frames(
            &mut input,
            cancel,
            |pos, link, ts, len, data| {
                let h = sentrix_network::frame::decode(link, data, None);
                observations.observe(&h, observations.packets + 1, ts);
                visit(pos, link, ts, len, data, h)
            },
        )?;
        snapshot = Some(observations);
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
        snapshot = crate::exposure::document(&data, &suffix, cancel)?;
        let mut a = sentrix_analysis::analyze_with_rules(&name, &data, cancel, rules)?;
        if let Some(ref snap) = snapshot {
            a.summary = snap.summary();
            if a.category == "Knowledge" {
                a.category = "Exposure".into()
            }
            a.details.insert(0, a.summary.clone());
            if snap.format == "JSON"
                && let Ok(rows) = serde_json::from_slice::<serde_json::Value>(&data)
                && let Some(rows) = rows.as_array()
            {
                for row in rows.iter().take(500) {
                    if let (Some(ip), Some(title)) = (row["ip"].as_str(), row["finding"].as_str())
                        && snap.assets.contains_key(ip)
                    {
                        add(
                            "Imported",
                            title.chars().take(256).collect(),
                            "Informational".into(),
                            format!("Report · {ip}"),
                            "Verify against the source report".into(),
                            None,
                        );
                    }
                }
            }
        }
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
    if let Some(s) = &mut snapshot {
        s.alerts = r.findings.len()
    }
    Ok((r, text, snapshot))
}
