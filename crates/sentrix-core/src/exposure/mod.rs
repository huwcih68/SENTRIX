//! Evidence scoped to a single immutable import. No network access.
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    net::IpAddr,
    sync::atomic::{AtomicBool, Ordering},
};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};
mod parse;
pub use parse::document;

#[derive(Default, Clone, Debug, Serialize, Deserialize)]
pub struct Snapshot {
    #[serde(default)]
    pub session: String,
    pub format: String,
    pub scope: String,
    pub limited: bool,
    pub packets: u64,
    pub alerts: usize,
    pub assets: BTreeMap<String, Asset>,
    pub flows: BTreeMap<String, Flow>,
}
#[derive(Default, Clone, Debug, Serialize, Deserialize)]
pub struct Asset {
    pub hostname: String,
    pub mac: String,
    pub vendor: String,
    pub os: String,
    pub device: String,
    pub segment: String,
    pub first: String,
    pub last: String,
    pub notes: String,
    pub tags: String,
    pub line: u64,
    pub ports: BTreeMap<String, Port>,
}
#[derive(Default, Clone, Debug, Serialize, Deserialize)]
pub struct Port {
    pub protocol: String,
    pub port: u16,
    pub state: String,
    pub service: String,
    pub product: String,
    pub version: String,
    pub encryption: String,
    pub basis: String,
    pub first: String,
    pub last: String,
    pub packet: u64,
    pub field: String,
    pub line: u64,
}
#[derive(Default, Clone, Debug, Serialize, Deserialize)]
pub struct Flow {
    pub src: String,
    pub dst: String,
    pub sport: u16,
    pub dport: u16,
    pub protocol: String,
    pub application: String,
    pub metadata: String,
    pub packet: u64,
    pub packets: u64,
    pub field: String,
}
fn bounds(first: &mut String, last: &mut String, value: &str) {
    if value.is_empty() {
        return;
    }
    if first.is_empty() || value < &**first {
        *first = value.into()
    }
    if value > &**last {
        *last = value.into()
    }
}
fn stamp(ts: OffsetDateTime) -> String {
    ts.to_offset(time::UtcOffset::UTC)
        .replace_nanosecond(0)
        .unwrap_or(ts)
        .format(&Rfc3339)
        .unwrap_or_default()
}
fn timestamp(raw: &str) -> Result<String> {
    if raw.is_empty() || raw == "-" {
        return Ok(String::new());
    }
    if let Ok(t) = raw.parse::<i64>() {
        return Ok(stamp(OffsetDateTime::from_unix_timestamp(t)?));
    }
    if let Some((sec, frac)) = raw.split_once('.')
        && frac.bytes().all(|b| b.is_ascii_digit())
        && let Ok(t) = sec.parse::<i64>()
    {
        return Ok(stamp(OffsetDateTime::from_unix_timestamp(t)?));
    }
    // EVE commonly uses ±HHMM instead of the RFC 3339 ±HH:MM offset.
    let mut normalized = raw.to_owned();
    if raw.len() >= 5
        && matches!(raw.as_bytes()[raw.len() - 5], b'+' | b'-')
        && raw.as_bytes()[raw.len() - 4..]
            .iter()
            .all(u8::is_ascii_digit)
    {
        normalized.insert(raw.len() - 2, ':');
    }
    Ok(stamp(
        OffsetDateTime::parse(&normalized, &Rfc3339).context("Invalid timestamp")?,
    ))
}
fn state(raw: &str) -> Result<String> {
    Ok(match raw.to_ascii_lowercase().as_str() {
        "open" => "Open",
        "closed" => "Closed",
        "filtered" => "Filtered",
        "open|filtered" | "open or filtered" => "Open or Filtered",
        "observed" => "Observed",
        "" | "unknown" | "unfiltered" | "closed|filtered" => "Unknown",
        _ => bail!("Unknown port state"),
    }
    .into())
}
impl Port {
    fn key(&self) -> String {
        format!("{}/{}", self.protocol, self.port)
    }
    fn validate(&self) -> Result<()> {
        ensure!(
            matches!(self.protocol.as_str(), "TCP" | "UDP" | "SCTP"),
            "Invalid port protocol"
        );
        Ok(())
    }
}
impl Snapshot {
    /// Combine an import session in chronological order. Preserve conflicting
    /// port observations as uncertainty instead of inventing a state change.
    pub fn combine(&mut self, other: Self) {
        self.limited |= other.limited || self.format != other.format || self.scope != other.scope;
        self.alerts += other.alerts;
        self.packets += other.packets;
        for (ip, mut incoming) in other.assets {
            if let Some(previous) = self.assets.remove(&ip) {
                for time in [&previous.first, &previous.last] {
                    bounds(&mut incoming.first, &mut incoming.last, time);
                }
                if incoming.hostname.is_empty() {
                    incoming.hostname = previous.hostname
                }
                for (key, p) in previous.ports {
                    if let Some(next) = incoming.ports.get_mut(&key) {
                        if p.state != next.state {
                            next.state = "Unknown".into();
                            self.limited = true
                        }
                        if p.version != next.version || p.service != next.service {
                            self.limited = true
                        }
                    } else {
                        incoming.ports.insert(key, p);
                    }
                }
            }
            self.assets.insert(ip, incoming);
        }
        for (key, flow) in other.flows {
            self.flows
                .entry(key)
                .and_modify(|v| v.packets = v.packets.saturating_add(flow.packets))
                .or_insert(flow);
        }
    }
    pub fn summary(&self) -> String {
        let ports = self.assets.values().map(|a| a.ports.len()).sum::<usize>();
        format!(
            "{} · {} assets · {ports} ports · {} flows{}",
            self.format,
            self.assets.len(),
            self.flows.len(),
            if self.limited { " · partial" } else { "" }
        )
    }
    pub fn observe(&mut self, h: &sentrix_network::frame::Header, no: u64, ts: Option<i128>) {
        self.packets += 1;
        let Some(src) = h.src else { return };
        let time = ts
            .and_then(|v| OffsetDateTime::from_unix_timestamp_nanos(v).ok())
            .map(stamp)
            .unwrap_or_default();
        let src = src.to_string();
        let dst = h.dst.map(|v| v.to_string()).unwrap_or_default();
        let app = matches!(h.protocol, "DNS" | "HTTP" | "TLS");
        let field = match h.protocol {
            "DNS" => "Transaction ID",
            "HTTP" => "Start line",
            "TLS" => "Record type",
            _ => "Destination port",
        };
        let transport = matches!(h.transport, "TCP" | "UDP");
        let key = format!("{} [{src}]:{} → [{dst}]:{}", h.transport, h.sport, h.dport);
        if transport {
            if self.flows.len() >= 100_000 && !self.flows.contains_key(&key) {
                self.limited = true;
                return;
            }
            let f = self.flows.entry(key).or_insert_with(|| Flow {
                src: src.clone(),
                dst: dst.clone(),
                sport: h.sport,
                dport: h.dport,
                protocol: h.transport.into(),
                packet: no,
                field: field.into(),
                ..Default::default()
            });
            f.packets += 1;
            if app && f.application.is_empty() {
                f.application = h.protocol.into();
                f.metadata = match h.protocol {
                    "TLS" => "TLS record · handshake and encryption not verified".into(),
                    "HTTP" => "HTTP/1.x · cleartext start line".into(),
                    _ => h.query.as_deref().unwrap_or_default().into(),
                };
                f.packet = no;
                f.field = field.into();
            }
        }
        for (ip, port, sender) in [(src, h.sport, true), (dst, h.dport, false)] {
            if ip.is_empty() || (!sender && h.protocol == "ARP") {
                continue;
            }
            if self.assets.len() >= 50000 && !self.assets.contains_key(&ip) {
                self.limited = true;
                continue;
            }
            let a = self.assets.entry(ip).or_default();
            bounds(&mut a.first, &mut a.last, &time);
            if h.protocol == "ARP"
                && let Some(mac) = h.mac
            {
                a.mac = sentrix_network::frame::mac(&mac)
            }
            if !transport {
                continue;
            }
            let p = a
                .ports
                .entry(format!("{}/{port}", h.transport))
                .or_insert_with(|| Port {
                    protocol: h.transport.into(),
                    port,
                    state: "Observed".into(),
                    basis: "Traffic".into(),
                    packet: no,
                    field: if sender {
                        "Source port"
                    } else {
                        "Destination port"
                    }
                    .into(),
                    ..Default::default()
                });
            bounds(&mut p.first, &mut p.last, &time);
            // Application evidence belongs to the conversation. Attribute a service only
            // to the request destination (or DNS reply source), never the client port.
            if app
                && p.service.is_empty()
                && match h.protocol {
                    "DNS" => sender != h.dns_request,
                    "HTTP" => !sender && port == 80,
                    "TLS" => port == 443,
                    _ => false,
                }
            {
                p.service = h.protocol.into();
                p.basis = "Protocol + endpoint".into();
                p.packet = no;
                p.field = field.into();
                p.encryption = match h.protocol {
                    "HTTP" => "Cleartext",
                    "TLS" => "TLS record",
                    _ => "",
                }
                .into();
            }
        }
    }
}

#[derive(Debug, Serialize, Clone)]
pub struct Change {
    pub ip: String,
    pub endpoint: String,
    pub field: String,
    pub before: String,
    pub after: String,
    pub change: String,
}
pub fn compare(a: &Snapshot, b: &Snapshot) -> Vec<Change> {
    let mut out = vec![];
    let mut emit =
        |ip: &str, endpoint: &str, field: &str, left: &str, right: &str, comparable: bool| {
            if left.is_empty() && right.is_empty() {
                return;
            }
            let change = if field == "Reported exposure" {
                "Removed"
            } else if !comparable || right.is_empty() {
                "Insufficient Data"
            } else if left.is_empty() {
                "Added"
            } else if left == right {
                "Unchanged"
            } else {
                "Modified"
            };
            out.push(Change {
                ip: ip.into(),
                endpoint: endpoint.into(),
                field: field.into(),
                before: left.into(),
                after: right.into(),
                change: change.into(),
            });
        };
    let comparable = !a.limited && !b.limited && a.format == b.format && a.scope == b.scope;
    for ip in a
        .assets
        .keys()
        .chain(b.assets.keys())
        .collect::<BTreeSet<_>>()
    {
        let (l, r) = (a.assets.get(ip), b.assets.get(ip));
        emit(
            ip,
            "",
            "Asset",
            l.map_or("", |_| "Seen"),
            r.map_or("", |_| "Seen"),
            l.is_some() || comparable,
        );
        let empty = Asset::default();
        let (l, r) = (l.unwrap_or(&empty), r.unwrap_or(&empty));
        emit(
            ip,
            "",
            "Hostname",
            &l.hostname,
            &r.hostname,
            !l.hostname.is_empty() || comparable,
        );
        for key in l
            .ports
            .keys()
            .chain(r.ports.keys())
            .collect::<BTreeSet<_>>()
        {
            let (x, y) = (l.ports.get(key), r.ports.get(key));
            let blank = Port::default();
            let (x, y) = (x.unwrap_or(&blank), y.unwrap_or(&blank));
            let both = !x.state.is_empty() && !y.state.is_empty();
            let states = !both
                || ((x.state == "Observed") == (y.state == "Observed")
                    && x.state != "Unknown"
                    && y.state != "Unknown");
            emit(
                ip,
                key,
                "State",
                &x.state,
                &y.state,
                states && (!x.state.is_empty() || comparable),
            );
            emit(
                ip,
                key,
                "Service",
                &x.service,
                &y.service,
                (!x.service.is_empty() || comparable)
                    && x.basis != "Port hint"
                    && y.basis != "Port hint",
            );
            if x.state == "Open" && y.state == "Closed" {
                emit(ip, key, "Reported exposure", "Open", "Closed", true);
            }
            emit(
                ip,
                key,
                "Version",
                &x.version,
                &y.version,
                (x.version.is_empty() && comparable)
                    || (x.service.eq_ignore_ascii_case(&y.service) && x.product == y.product),
            );
            emit(
                ip,
                key,
                "Encryption",
                &x.encryption,
                &y.encryption,
                !x.encryption.is_empty() || comparable,
            );
        }
    }
    for (field, x, y) in [
        ("Packets", a.packets, b.packets),
        ("Flows", a.flows.len() as u64, b.flows.len() as u64),
        ("Alerts", a.alerts as u64, b.alerts as u64),
    ] {
        if x + y > 0 {
            emit("", "", field, &x.to_string(), &y.to_string(), comparable)
        }
    }
    out
}
