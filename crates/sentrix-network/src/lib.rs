//! Passive, offline capture analysis. The caller supplies an authorized byte
//! stream. No adapter access, external process, DNS lookup or packet transmission.
#![forbid(unsafe_code)]

mod capture;
pub mod frame;
mod wireless;

use anyhow::{Result, ensure};
use etherparse::{NetSlice, SlicedPacket, TransportSlice};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    io::Read,
    net::{IpAddr, Ipv4Addr, SocketAddr},
    sync::atomic::AtomicBool,
};

#[derive(Debug)]
pub struct Analysis {
    pub summary: String,
    pub findings: Vec<Finding>,
    pub details: Vec<String>,
}

#[derive(Debug)]
pub struct Finding {
    pub source: FrameLink,
    pub title: String,
    pub severity: String,
    pub evidence: String,
    pub remediation: String,
}

/// One-based ordinals within the capture identified by the owning record's digest.
/// Byte offsets are resolved only after the selected frame has been reverified.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FrameLink {
    pub number: u64,
    pub previous: Option<u64>,
    pub field: EvidenceField,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceField {
    SourcePort,
    DestinationPort,
    TlsType,
    DnsId,
    HttpStart,
    HttpAuthorization,
    ArpSender,
    WifiPrivacy,
    WifiControl,
    #[serde(other)]
    Unknown,
}

impl EvidenceField {
    pub fn name(self) -> Option<&'static str> {
        match self {
            Self::SourcePort => Some("Source port"),
            Self::DestinationPort => Some("Destination port"),
            Self::TlsType => Some("Record type"),
            Self::DnsId => Some("Transaction ID"),
            Self::HttpStart => Some("Start line"),
            Self::HttpAuthorization => Some("Authorization"),
            Self::ArpSender => Some("Sender hardware"),
            Self::WifiPrivacy => Some("Privacy flag"),
            Self::WifiControl => Some("Frame control"),
            Self::Unknown => None,
        }
    }
}

pub fn analyze(data: &[u8], cancelled: &AtomicBool) -> Result<Analysis> {
    analyze_reader(data, cancelled)
}

/// Pass a buffered reader for large files. Only one bounded block and a capped
/// set of aggregates are retained. Invalid containers fail without partial results.
pub fn analyze_reader(input: impl Read, cancelled: &AtomicBool) -> Result<Analysis> {
    analyze_with_frames(input, cancelled, |_, _, _, _, _| {})
}

/// Visit validated frame envelopes in file order. Offsets are relative to byte zero.
/// A failed scan invalidates the entire index, including earlier frames.
pub fn analyze_with_frames(
    input: impl Read,
    cancelled: &AtomicBool,
    mut visit: impl FnMut(u64, u16, Option<i128>, u32, &[u8]),
) -> Result<Analysis> {
    Ok(capture::scan(input, cancelled, &mut visit)?.finish())
}

const MAX_KEYS: usize = 16_384;
const MAX_FINDINGS: usize = 128;

#[derive(Default)]
struct Count {
    first: u64,
    packets: u64,
    bytes: u64,
}

impl Count {
    fn add(&mut self, n: u64, bytes: usize) {
        if self.packets == 0 {
            self.first = n;
        }
        self.packets += 1;
        self.bytes += bytes as u64;
    }
}

type Flow = (&'static str, SocketAddr, SocketAddr);

#[derive(Default)]
struct Stats {
    format: &'static str,
    n: u64,
    bytes: u64,
    malformed: u64,
    short: u64,
    unknown: BTreeSet<u16>,
    limited: bool,
    omitted: usize,
    protocols: BTreeMap<&'static str, Count>,
    src: BTreeMap<IpAddr, Count>,
    dst: BTreeMap<IpAddr, Count>,
    flows: BTreeMap<Flow, Count>,
    timeline: BTreeMap<i64, Count>,
    arp: BTreeMap<Ipv4Addr, ([u8; 6], u64)>,
    http_seen: BTreeSet<(IpAddr, IpAddr, bool)>,
    radio: wireless::Inventory,
    findings: Vec<Finding>,
    errors: Vec<u64>,
}

fn record<K: Ord>(map: &mut BTreeMap<K, Count>, key: K, n: u64, len: usize) -> bool {
    if map.len() >= MAX_KEYS && !map.contains_key(&key) {
        return false;
    }
    map.entry(key).or_default().add(n, len);
    true
}

fn top<K: Ord>(map: &BTreeMap<K, Count>, limit: usize) -> Vec<(&K, &Count)> {
    let mut rows: Vec<_> = map.iter().collect();
    rows.sort_unstable_by_key(|(_, v)| (std::cmp::Reverse(v.packets), v.first));
    rows.truncate(limit);
    rows
}

impl Stats {
    fn finding(
        &mut self,
        field: EvidenceField,
        previous: Option<u64>,
        title: &str,
        severity: &str,
        evidence: String,
        remediation: &str,
    ) {
        if self.findings.len() >= MAX_FINDINGS {
            self.omitted += 1;
            return;
        }
        self.findings.push(Finding {
            source: FrameLink {
                number: self.n,
                previous,
                field,
            },
            title: title.into(),
            severity: severity.into(),
            evidence,
            remediation: remediation.into(),
        });
    }

    fn mark(&mut self, name: &'static str) {
        self.protocols.entry(name).or_default().add(self.n, 0);
    }

    fn packet(&mut self, link: u16, time: Option<i64>, data: &[u8], truncated: bool) -> Result<()> {
        ensure!(self.n < 2_000_000, "Capture exceeds 2,000,000 packets");
        self.n += 1;
        self.bytes += data.len() as u64;
        self.short += u64::from(truncated);
        if let Some(sec) = time {
            self.limited |= !record(&mut self.timeline, sec, self.n, data.len());
        }
        let valid = match link {
            105 | 127 => self.wifi(link, time, data),
            1 | 101 | 113 | 228 | 229 | 276 => self.wired(link, data),
            _ => {
                self.unknown.insert(link);
                true
            }
        };
        if !valid {
            self.malformed += 1;
            if self.errors.len() < 8 {
                self.errors.push(self.n);
            }
        }
        Ok(())
    }

    fn wired(&mut self, link: u16, data: &[u8]) -> bool {
        let parsed = match link {
            1 => {
                self.mark("Ethernet");
                SlicedPacket::from_ethernet(data)
            }
            113 => SlicedPacket::from_linux_sll(data),
            276 if data.len() >= 20 => SlicedPacket::from_ether_type(
                etherparse::EtherType(u16::from_be_bytes([data[0], data[1]])),
                &data[20..],
            ),
            276 => return false,
            _ => SlicedPacket::from_ip(data),
        };
        let Ok(packet) = parsed else {
            return false;
        };
        let (src, dst): (IpAddr, IpAddr) = match packet.net {
            Some(NetSlice::Ipv4(p)) => {
                self.mark("IPv4");
                (
                    p.header().source_addr().into(),
                    p.header().destination_addr().into(),
                )
            }
            Some(NetSlice::Ipv6(p)) => {
                self.mark("IPv6");
                (
                    p.header().source_addr().into(),
                    p.header().destination_addr().into(),
                )
            }
            Some(NetSlice::Arp(p)) => {
                self.mark("ARP");
                if let (Ok(addr), Ok(hw)) = (
                    <[u8; 4]>::try_from(p.sender_protocol_addr()),
                    <[u8; 6]>::try_from(p.sender_hw_addr()),
                ) && addr != [0; 4]
                {
                    let ip = Ipv4Addr::from(addr);
                    if self.arp.len() < MAX_KEYS || self.arp.contains_key(&ip) {
                        if let Some((old, first)) = self.arp.insert(ip, (hw, self.n))
                            && old != hw
                        {
                            self.finding(
                                EvidenceField::ArpSender,
                                Some(first),
                                "ARP address mapping changed",
                                "Medium",
                                format!("Packets #{first} and #{} · {ip} · {} → {}",
                                    self.n, wireless::mac(old), wireless::mac(hw)),
                                "Check DHCP leases and gateway failover history before investigating a possible address conflict.",
                            );
                        }
                    } else {
                        self.limited = true;
                    }
                }
                return true;
            }
            None => return true,
        };
        self.limited |= !record(&mut self.src, src, self.n, data.len());
        self.limited |= !record(&mut self.dst, dst, self.n, data.len());
        let (protocol, sp, dp, payload) = match packet.transport {
            Some(TransportSlice::Tcp(p)) => {
                ("TCP", p.source_port(), p.destination_port(), p.payload())
            }
            Some(TransportSlice::Udp(p)) => {
                ("UDP", p.source_port(), p.destination_port(), p.payload())
            }
            Some(TransportSlice::Icmpv4(_)) => {
                self.mark("ICMP");
                return true;
            }
            Some(TransportSlice::Icmpv6(_)) => {
                self.mark("ICMPv6");
                return true;
            }
            Some(TransportSlice::Igmp(_)) => {
                self.mark("IGMP");
                return true;
            }
            None => return true,
        };
        self.mark(protocol);
        let flow = (protocol, SocketAddr::new(src, sp), SocketAddr::new(dst, dp));
        self.limited |= !record(&mut self.flows, flow, self.n, data.len());
        if (sp == 53 || dp == 53) && dns_header(payload, protocol == "TCP") {
            self.mark("DNS");
        } else if protocol == "TCP" {
            if http_header(payload) {
                self.mark("HTTP");
                let auth = authorization_offset(payload).is_some();
                if self.http_seen.len() < MAX_KEYS && self.http_seen.insert((src, dst, auth)) {
                    let (title, severity) = if auth {
                        ("Authorization header in cleartext HTTP", "High")
                    } else {
                        ("Cleartext HTTP observed", "Low")
                    };
                    self.finding(
                        if auth { EvidenceField::HttpAuthorization } else { EvidenceField::HttpStart },
                        None,
                        title,
                        severity,
                        format!("Packet #{} · {} → {} · HTTP/1.x", self.n, flow.1, flow.2),
                        "Confirm the connection is expected. Use HTTPS and rotate any exposed credentials.",
                    );
                } else if self.http_seen.len() >= MAX_KEYS {
                    self.limited = true;
                }
            } else if matches!(payload,[20..=24,3,0..=3,hi,lo,..] if (1..=18432).contains(&u16::from_be_bytes([*hi,*lo])))
            {
                self.mark("TLS record");
            }
        }
        true
    }

    fn finish(self) -> Analysis {
        let mut details = Vec::new();
        if !self.unknown.is_empty() {
            details.push(format!(
                "Unsupported link types (packets counted only) · {:?}",
                self.unknown.iter().take(12).collect::<Vec<_>>()
            ));
        }
        if self.malformed > 0 || self.short > 0 {
            details.push(format!(
                "Truncated by capture: {} · Undecodable: {} · First packet numbers: {:?}",
                self.short, self.malformed, self.errors
            ));
        }
        if self.limited {
            details.push("Aggregate key limit reached. Address, flow, radio or timeline statistics are partial.".into());
        }
        if self.omitted > 0 {
            details.push(format!(
                "{} further findings omitted (limit {MAX_FINDINGS})",
                self.omitted
            ));
        }
        for (proto, c) in &self.protocols {
            details.push(format!(
                "{proto} · {} packets · first #{}",
                c.packets, c.first
            ));
        }
        self.radio.describe(&mut details);
        for (label, map) in [("Source", &self.src), ("Destination", &self.dst)] {
            for (ip, c) in top(map, 10) {
                details.push(format!(
                    "{label} {ip} · {} packets · {} B · first #{}",
                    c.packets, c.bytes, c.first
                ));
            }
        }
        for ((proto, a, b), c) in top(&self.flows, 20) {
            details.push(format!(
                "{proto} {a} → {b} · {} packets · {} B · first #{}",
                c.packets, c.bytes, c.first
            ));
        }
        if self.timeline.len() > 24 {
            details.push(format!(
                "First 24 of {} observed seconds",
                self.timeline.len()
            ));
        }
        for (t, c) in self.timeline.iter().take(24) {
            details.push(format!(
                "Unix {t} · {} packets · {} B · first #{}",
                c.packets, c.bytes, c.first
            ));
        }
        let summary = format!(
            "{} · {} packets · {} B · {} flows · {} BSSIDs",
            self.format,
            self.n,
            self.bytes,
            self.flows.len(),
            self.radio.len()
        );
        Analysis {
            summary,
            details,
            findings: self.findings,
        }
    }
}

fn dns_header(mut data: &[u8], tcp: bool) -> bool {
    if tcp {
        let [a, b, rest @ ..] = data else {
            return false;
        };
        let n = u16::from_be_bytes([*a, *b]) as usize;
        if n < 12 || n > rest.len() {
            return false;
        }
        data = &rest[..n];
    }
    data.len() >= 12 && (data[2] >> 3) & 15 <= 6 && (data[2] & 128 != 0 || data[4..6] != [0, 0])
}

/// Match only the field name in the bounded header, never text in the body.
fn authorization_offset(payload: &[u8]) -> Option<usize> {
    let mut offset = 0;
    for line in payload[..payload.len().min(8192)].split_inclusive(|&b| b == b'\n') {
        if line == b"\r\n" || line == b"\n" {
            break;
        }
        if line
            .get(..14)
            .is_some_and(|s| s.eq_ignore_ascii_case(b"authorization:"))
        {
            return Some(offset);
        }
        offset += line.len();
    }
    None
}

fn http_header(data: &[u8]) -> bool {
    let Some(line) = data[..data.len().min(4096)].split(|&b| b == b'\n').next() else {
        return false;
    };
    let line = line.strip_suffix(b"\r").unwrap_or(line);
    line.starts_with(b"HTTP/1.0 ")
        || line.starts_with(b"HTTP/1.1 ")
        || ((line.ends_with(b" HTTP/1.0") || line.ends_with(b" HTTP/1.1"))
            && matches!(
                line.split(|&b| b == b' ').next(),
                Some(
                    b"GET"
                        | b"POST"
                        | b"HEAD"
                        | b"PUT"
                        | b"PATCH"
                        | b"DELETE"
                        | b"OPTIONS"
                        | b"CONNECT"
                        | b"TRACE"
                )
            ))
}
