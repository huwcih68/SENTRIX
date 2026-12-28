use crate::{Analysis, RuleSet, rules::Budget};
use anyhow::Result;
use regex::Regex;
use serde_json::Value;
use std::{collections::HashMap, net::IpAddr};

#[derive(Default)]
struct Failures {
    first: usize,
    count: usize,
}

#[derive(Default)]
struct Metrics {
    failures: usize,
    successes: usize,
    blocked: usize,
    warnings: usize,
    errors: usize,
    http: [usize; 5],
    eve: usize,
    alerts: usize,
    malformed: usize,
    windows: usize,
    omitted_sources: usize,
}

pub(super) struct Logs {
    active: bool,
    sources: HashMap<IpAddr, Failures>,
    http: Regex,
    stamp: Regex,
    metrics: Metrics,
    timeline: Vec<String>,
}

impl Logs {
    pub(super) fn new(active: bool) -> Result<Self> {
        Ok(Self {
            active,
            sources: HashMap::new(),
            http: Regex::new(r#""[A-Z]{3,10}\s+[^"]+\s+HTTP/[0-9.]+"\s+([1-5])[0-9]{2}\s"#)?,
            stamp: Regex::new(
                r"(?x)
                \b(?:\d{4}-\d{2}-\d{2}[T\x20]\d{2}:\d{2}:\d{2}(?:[.,]\d{1,9})?(?:Z|[+-]\d{2}:?\d{2})?
                 |[A-Z][a-z]{2}\s{1,2}\d{1,2}\s\d{2}:\d{2}:\d{2}
                 |\d{2}/[A-Za-z]{3}/\d{4}:\d{2}:\d{2}:\d{2}\s[+-]\d{4})\b",
            )?,
            metrics: Metrics::default(),
            timeline: Vec::new(),
        })
    }

    fn activity(&mut self, n: usize, line: &str, label: &str) {
        if self.timeline.len() < 96 {
            let timestamp = self.stamp.find(line).map_or("—", |m| m.as_str());
            self.timeline
                .push(format!("Dòng {n} · {timestamp} · {label}"));
        }
    }

    // Correlation by exact source address and input ordering only. No time-based claim.
    fn auth(
        &mut self,
        n: usize,
        line: &str,
        ip: Option<IpAddr>,
        success: bool,
        out: &mut Analysis,
    ) {
        if success {
            self.metrics.successes += 1;
            self.activity(n, line, "Đăng nhập thành công");
        } else {
            self.metrics.failures += 1;
            self.activity(n, line, "Đăng nhập thất bại");
        }
        let Some(ip) = ip else { return };
        if success {
            if let Some(failures) = self.sources.remove(&ip)
                && failures.count >= 5
            {
                out.add("High", "Đăng nhập thành công sau nhiều lần thất bại cùng IP",
                    format!("Dòng {}–{n} · {ip} · {} lần thất bại rồi thành công", failures.first, failures.count),
                    "Đối chiếu tài khoản, múi giờ, VPN và NAT. Sự trùng khớp IP chưa chứng minh tài khoản bị chiếm.");
            }
            return;
        }
        if self.sources.len() >= 16_384 && !self.sources.contains_key(&ip) {
            self.metrics.omitted_sources += 1;
            return;
        }
        let state = self
            .sources
            .entry(ip)
            .or_insert(Failures { first: n, count: 0 });
        state.count += 1;
        if state.count == 5 {
            out.add("Medium", "Năm lần đăng nhập thất bại từ cùng IP",
                format!("Dòng {}–{n} · {ip} · lần thất bại thứ 5 trong tệp", state.first),
                "Kiểm tra khoảng thời gian, cấu hình máy khách và địa chỉ NAT. Chưa đủ để kết luận tấn công.");
        }
    }

    pub(super) fn check(
        &mut self,
        n: usize,
        line: &str,
        out: &mut Analysis,
        rules: &RuleSet,
        budget: &mut Budget,
    ) -> Result<()> {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            return Ok(());
        }
        if trimmed.starts_with('{') {
            if let Ok(event) = serde_json::from_str::<Value>(trimmed) {
                rules.check_json(n, &event, out, budget)?;
                self.json(n, line, &event, out);
            } else if self.active {
                self.metrics.malformed += 1;
            }
            return Ok(());
        }
        if !self.active {
            return Ok(());
        }
        if let Some(hit) = self.http.captures(trimmed) {
            let class = usize::from(hit[1].as_bytes()[0] - b'1');
            self.metrics.http[class] += 1;
            if class >= 3 {
                self.activity(n, line, if class == 3 { "HTTP 4xx" } else { "HTTP 5xx" });
            }
            return Ok(());
        }
        let lower = line.to_ascii_lowercase();
        let ssh = lower.contains("sshd")
            || lower.starts_with("failed password ")
            || lower.starts_with("accepted ");
        let fail =
            ssh && (lower.contains("failed password ") || lower.contains("failed publickey "));
        let success =
            ssh && (lower.contains("accepted password ") || lower.contains("accepted publickey "));
        if fail || success {
            let ip = lower
                .rsplit_once(" from ")
                .and_then(|(_, s)| s.split_whitespace().next()?.parse().ok());
            self.auth(n, line, ip, success, out);
        } else if lower.contains("authentication failure;") {
            let ip = lower
                .split_whitespace()
                .find_map(|s| s.strip_prefix("rhost=")?.parse().ok());
            self.auth(n, line, ip, false, out);
        } else if lower.contains("[ufw block]")
            || lower.contains("[ufw reject]")
            || (lower.contains("src=")
                && lower.contains("dst=")
                && (lower.contains("drop") || lower.contains("reject")))
        {
            self.metrics.blocked += 1;
            self.activity(n, line, "Gói tin bị chặn");
        } else if lower.contains("error") || lower.contains("fatal") || lower.contains("panic:") {
            self.metrics.errors += 1;
            self.activity(n, line, "Từ khóa lỗi ứng dụng");
        } else if lower.contains("warn") {
            self.metrics.warnings += 1;
            self.activity(n, line, "Từ khóa cảnh báo");
        }
        Ok(())
    }

    fn json(&mut self, n: usize, line: &str, event: &Value, out: &mut Analysis) {
        if let Some(kind) = event["event_type"].as_str()
            && (kind == "alert" || event.get("flow_id").is_some() || event.get("src_ip").is_some())
        {
            self.active = true;
            self.metrics.eve += 1;
            if kind == "alert" && event["alert"].is_object() {
                self.metrics.alerts += 1;
                let alert = &event["alert"];
                let severity = match alert["severity"].as_u64() {
                    Some(1) => "High",
                    Some(2) => "Medium",
                    Some(3) => "Low",
                    _ => "Informational",
                };
                let sid = alert["signature_id"]
                    .as_u64()
                    .map_or_else(|| "—".into(), |v| v.to_string());
                let ip = |key: &str| {
                    event[key]
                        .as_str()
                        .and_then(|v| v.parse::<IpAddr>().ok())
                        .map_or_else(|| "—".into(), |v| v.to_string())
                };
                let packet = event["pcap_cnt"]
                    .as_u64()
                    .map_or_else(String::new, |v| format!(" · gói {v}"));
                out.add(severity, &format!("Suricata EVE · SID {sid}"),
                    format!("Dòng {n} · {} → {}{packet} · /alert", ip("src_ip"), ip("dest_ip")),
                    "Đối chiếu chữ ký, action và lưu lượng của flow tương ứng. Chữ ký có thể báo nhầm.");
                self.activity(n, line, "Cảnh báo Suricata");
                out.category = "Threat".into();
            }
        }
        let id = event
            .get("EventID")
            .or_else(|| event.pointer("/Event/System/EventID"))
            .or_else(|| event.pointer("/winlog/event_id"))
            .and_then(|value| value.as_u64().or_else(|| value.as_str()?.parse().ok()));
        if let Some(id) = id {
            self.active = true;
            self.metrics.windows += 1;
            let ip = event
                .get("IpAddress")
                .or_else(|| event.pointer("/Event/EventData/IpAddress"))
                .or_else(|| event.pointer("/winlog/event_data/IpAddress"))
                .and_then(|v| v.as_str()?.parse().ok());
            match id {
                4624 | 4625 => self.auth(n, line, ip, id == 4624, out),
                1102 => {
                    self.activity(n, line, "Windows Event ID 1102");
                    out.add("High", "Windows Event ID 1102 · cần xác minh xóa nhật ký",
                        format!("Dòng {n} · EventID 1102 · giả thuyết MITRE ATT&CK T1070.001"),
                        "Xác nhận kênh Security, nhà cung cấp Eventlog và lịch bảo trì. Đối chiếu bản sao nhật ký từ xa.");
                }
                _ => {}
            }
        }
        if event["event_type"] == "tool_call"
            && event["agent_id"].is_string()
            && matches!(event["status"].as_str(), Some("denied" | "blocked"))
        {
            self.active = true;
            self.activity(n, line, "Agent bị từ chối gọi công cụ");
            out.add("Low", "Yêu cầu công cụ của agent bị chặn", format!("Dòng {n} · tool_call · denied/blocked"),
                "Đối chiếu quyền agent với tác vụ và nguồn chỉ dẫn. Có thể là thao tác được kiểm soát hợp lệ.");
        }
        match event["level"]
            .as_str()
            .map(str::to_ascii_lowercase)
            .as_deref()
        {
            Some("error" | "fatal") => {
                self.active = true;
                self.metrics.errors += 1;
                self.activity(n, line, "Lỗi ứng dụng");
            }
            Some("warn" | "warning") => {
                self.active = true;
                self.metrics.warnings += 1;
                self.activity(n, line, "Cảnh báo ứng dụng");
            }
            _ => {}
        }
    }

    pub(super) fn finish(self, out: &mut Analysis) {
        if !self.active {
            return;
        }
        if out.category != "Threat" {
            out.category = "Logs".into();
        }
        let m = self.metrics;
        if m.failures + m.successes > 0 {
            out.detail(format!(
                "Xác thực · {} thất bại · {} thành công · tương quan theo IP và thứ tự dòng",
                m.failures, m.successes
            ));
        }
        if m.omitted_sources != 0 {
            out.detail(format!(
                "Vượt 16.384 IP theo dõi, bỏ qua tương quan {} sự kiện",
                m.omitted_sources
            ));
        }
        if m.http.iter().sum::<usize>() > 0 {
            out.detail(format!(
                "HTTP · 1xx {} · 2xx {} · 3xx {} · 4xx {} · 5xx {}",
                m.http[0], m.http[1], m.http[2], m.http[3], m.http[4]
            ));
        }
        if m.eve > 0 {
            out.detail(format!("EVE · {} sự kiện · {} cảnh báo", m.eve, m.alerts));
        }
        if m.windows > 0 {
            out.detail(format!("Windows · {} sự kiện có Event ID", m.windows));
        }
        if m.blocked + m.warnings + m.errors > 0 {
            out.detail(format!(
                "Tường lửa chặn {} · Cảnh báo {} · Lỗi {}",
                m.blocked, m.warnings, m.errors
            ));
        }
        if m.malformed > 0 {
            out.detail(format!(
                "Bỏ qua {} dòng JSON không hợp lệ hoặc không nằm trọn trên một dòng",
                m.malformed
            ));
        }
        if !self.timeline.is_empty() {
            out.detail("Diễn biến theo thứ tự tệp · tối đa 96 mục · giữ thời gian nguồn".into());
            for item in self.timeline {
                out.detail(item);
            }
        }
    }
}
