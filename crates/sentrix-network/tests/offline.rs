use etherparse::PacketBuilder;
use sentrix_network::{EvidenceField, FrameLink, analyze, analyze_reader, frame::decode};
use std::{io::BufReader, sync::atomic::AtomicBool};

static RUN: AtomicBool = AtomicBool::new(false);

fn pcap(link: u32, frames: &[Vec<u8>]) -> Vec<u8> {
    let mut out = Vec::new();
    for v in [0xa1b2c3d4, 0x00040002, 0, 0, 65535, link] {
        out.extend(v.to_le_bytes());
    }
    for f in frames {
        for v in [123, 450, f.len() as u32, f.len() as u32] {
            out.extend(v.to_le_bytes());
        }
        out.extend(f);
    }
    out
}

fn http(body: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    PacketBuilder::ethernet2([0; 6], [1; 6])
        .ipv4([192, 0, 2, 7], [192, 0, 2, 8], 64)
        .tcp(51000, 80, 1, 100)
        .write(&mut out, body)
        .unwrap();
    out
}

#[test]
fn network_flows_and_sensitive_data_redaction() {
    let req =
        http(b"GET /my-private-path HTTP/1.1\r\nAuthorization: Bearer never-persist-this\r\n\r\n");
    let tls = http(&[22, 3, 3, 0, 3, 0, 0, 0]);
    let mut dns = Vec::new();
    PacketBuilder::ethernet2([0; 6], [1; 6])
        .ipv6([0; 16], [1; 16], 63)
        .udp(51515, 53)
        .write(
            &mut dns,
            &[0, 1, 1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1],
        )
        .unwrap();
    let data = pcap(1, &[req.clone(), req, tls, dns]);
    let a = analyze_reader(BufReader::with_capacity(3, &data[..]), &RUN).unwrap();
    assert!(a.summary.contains("4 packets") && a.summary.contains("2 flows"));
    assert_eq!(a.findings.len(), 1);
    assert_eq!(a.findings[0].severity, "High");
    assert_eq!(
        a.findings[0].source,
        FrameLink {
            number: 1,
            previous: None,
            field: EvidenceField::HttpAuthorization
        }
    );
    assert!(a.findings[0].evidence.contains("#1"));
    let text = format!("{a:?}");
    for tag in ["HTTP", "TLS record", "IPv6", "DNS", "192.0.2.7", "Unix 123"] {
        assert!(text.contains(tag));
    }
    assert!(!text.contains("never-persist-this") && !text.contains("my-private-path"));
}

#[test]
fn authorization_selects_name_only_and_ignores_body_and_incomplete_names() {
    for (head, expected) in [
        (
            "HTTP/1.1 200 OK\r\nX: test\r\naUthorizatioN: PRIVATE\r\n\r\n",
            true,
        ),
        ("GET / HTTP/1.1\r\n\r\nAuthorization: PRIVATE", false),
        ("GET / HTTP/1.1\r\nAuthorization", false),
    ] {
        let packet = http(head.as_bytes());
        let mut fields = vec![];
        decode(1, &packet, Some(&mut fields));
        let field = fields.iter().find(|f| f.name == "Authorization");
        assert_eq!(field.is_some(), expected);
        if let Some(f) = field {
            assert_eq!(&packet[f.start..f.start + f.len], b"aUthorizatioN");
            assert_eq!(f.value, "[redacted]");
        }
        let a = analyze(&pcap(1, &[packet]), &RUN).unwrap();
        assert_eq!(
            a.findings[0].source.field == EvidenceField::HttpAuthorization,
            expected
        );
    }
}

fn block(out: &mut Vec<u8>, kind: u32, payload: &[u8], big: bool) {
    let enc = |v: u32| {
        if big {
            v.to_be_bytes()
        } else {
            v.to_le_bytes()
        }
    };
    let len = enc((payload.len().next_multiple_of(4) + 12) as u32);
    out.extend(enc(kind));
    out.extend(len);
    out.extend(payload);
    out.resize(out.len().next_multiple_of(4), 0);
    out.extend(len);
}

fn section(out: &mut Vec<u8>, big: bool, iface: u32) {
    let enc = |v: u32| {
        if big {
            v.to_be_bytes()
        } else {
            v.to_le_bytes()
        }
    };
    let shb = [0x1a2b3c4d, if big { 65536 } else { 1 }, u32::MAX, u32::MAX]
        .map(enc)
        .concat();
    block(out, 0x0a0d0d0a, &shb, big);
    let idb = [if big { 65536 } else { 1 }, 65535].map(enc).concat();
    block(out, 1, &idb, big);
    let pkt = http(b"GET / HTTP/1.1\r\n\r\n");
    let len = pkt.len() as u32;
    let mut epb = [iface, 0, 3_000_000, len, len].map(enc).concat();
    epb.extend(&pkt);
    block(out, 6, &epb, big);
    let mut simple = enc(len).to_vec();
    simple.extend(pkt);
    block(out, 3, &simple, big);
}

#[test]
fn mixed_endian_sections_simple_and_enhanced_packets() {
    let mut data = Vec::new();
    section(&mut data, false, 0);
    section(&mut data, true, 0);
    let result = analyze(&data, &RUN).unwrap();
    assert!(result.summary.contains("PCAPNG · 4 packets"));
    assert!(
        result
            .details
            .iter()
            .any(|line| line.contains("Unix 3 · 2 packets"))
    );
    assert!(
        result
            .details
            .iter()
            .any(|line| line.contains("HTTP · 4 packets"))
    );
    let mut bad = data;
    *bad.last_mut().unwrap() ^= 1;
    assert!(analyze(&bad, &RUN).is_err());
}

#[test]
fn invalid_containers_and_cancelled_jobs_return_errors() {
    let mut malformed = Vec::new();
    section(&mut malformed, false, 7);
    assert!(analyze(&malformed, &RUN).is_err());
    assert!(analyze(b"not capture data", &RUN).is_err());
    let bytes = pcap(1, &[http(b"")]);
    assert!(analyze(&bytes, &AtomicBool::new(true)).is_err());
    for end in 0..bytes.len() {
        if end != 24 {
            assert!(analyze(&bytes[..end], &RUN).is_err());
        }
    }
    let mut huge = pcap(1, &[]);
    huge.extend([0, 0, u32::MAX, u32::MAX].map(u32::to_le_bytes).concat());
    assert!(analyze(&huge, &RUN).is_err());
}

fn management(id: u8, subtype: u8, secure: bool) -> Vec<u8> {
    let mut pkt = vec![0, 0, 13, 0, 0x28, 0, 0, 0, 0x6c, 0x09, 0, 0, 0xd6];
    let mut frame = vec![0u8; if subtype == 0xc0 { 26 } else { 36 }];
    frame[0] = subtype;
    frame[21] = id;
    if subtype == 0x80 {
        frame.extend([0, 4, b't', b'e', b's', b't']);
        if secure {
            frame[34] = 0x10;
            frame.extend([
                48, 18, 1, 0, 0, 15, 172, 4, 1, 0, 0, 15, 172, 4, 1, 0, 0, 15, 172, 8,
            ]);
        }
    }
    pkt.extend(frame);
    pkt
}

#[test]
fn radio_inventory_and_observable_alert_thresholds() {
    let mut frames = vec![management(1, 0x80, true), management(2, 0x80, false)];
    frames.extend(vec![management(1, 0xc0, false); 19]);
    let original = analyze(&pcap(127, &frames), &RUN).unwrap();
    assert_eq!(original.findings.len(), 2);
    assert!(
        original
            .findings
            .iter()
            .any(|f| f.title.contains("evil twin") && f.evidence.contains("#1 and #2"))
    );
    frames.push(management(1, 0xc0, false));
    let updated = analyze(&pcap(127, &frames), &RUN).unwrap();
    assert_eq!(updated.findings.len(), 3);
    let links: Vec<_> = updated.findings.iter().map(|f| f.source).collect();
    assert_eq!(
        links[0],
        FrameLink {
            number: 2,
            previous: None,
            field: EvidenceField::WifiPrivacy
        }
    );
    assert_eq!(
        links[1],
        FrameLink {
            number: 2,
            previous: Some(1),
            field: EvidenceField::WifiPrivacy
        }
    );
    assert_eq!(
        links[2],
        FrameLink {
            number: 22,
            previous: Some(3),
            field: EvidenceField::WifiControl
        }
    );
    for link in links {
        let mut fields = vec![];
        decode(127, &frames[link.number as usize - 1], Some(&mut fields));
        let f = fields
            .iter()
            .find(|f| Some(f.name) == link.field.name())
            .unwrap();
        assert_eq!(
            (f.start, f.len),
            if link.number == 22 { (13, 2) } else { (47, 1) }
        );
    }
    assert!(updated.findings[2].evidence.contains("#22"));
    assert!(
        updated
            .details
            .iter()
            .any(|d| d.contains("Ch 1 · -42 dBm · WPA3-SAE"))
    );
}

#[test]
fn truncated_radiotap_is_not_reported_as_open_wifi() {
    let frame = management(1, 0x80, true);
    let mut inputs = Vec::new();
    for end in 0..frame.len() {
        inputs.push(frame[..end].to_vec());
    }
    let result = analyze(&pcap(127, &inputs), &RUN).unwrap();
    assert!(result.findings.is_empty());
    assert!(result.details.iter().any(|v| v.contains("Undecodable")));
}

#[test]
fn conflicting_arp_sources_preserve_both_packet_numbers() {
    let mut first = vec![0; 12];
    first.extend([8, 6, 0, 1, 8, 0, 6, 4, 0, 2]);
    first.extend([
        2, 0, 0, 0, 0, 1, 192, 0, 2, 5, 2, 0, 0, 0, 0, 7, 192, 0, 2, 6,
    ]);
    let mut other = first.clone();
    other[27] = 2;
    let result = analyze(&pcap(1, &[first, other]), &RUN).unwrap();
    assert_eq!(result.findings.len(), 1);
    assert!(
        result.findings[0]
            .evidence
            .contains("Packets #1 and #2 · 192.0.2.5")
    );
}

#[test]
fn cancellation_during_stream_returns_no_partial_analysis() {
    use std::io::{Read, Result};
    use std::sync::atomic::Ordering;
    struct Stop<'a>(&'a [u8], &'a AtomicBool, usize);
    impl Read for Stop<'_> {
        fn read(&mut self, buf: &mut [u8]) -> Result<usize> {
            let got = self.0.read(buf)?;
            self.2 += got;
            if self.2 > 40 {
                self.1.store(true, Ordering::Release);
            }
            Ok(got)
        }
    }
    let bytes = pcap(1, &[http(b"GET / HTTP/1.1\r\n\r\n"), http(b"")]);
    let stop = AtomicBool::new(false);
    let err = analyze_reader(Stop(&bytes, &stop, 0), &stop).unwrap_err();
    assert!(err.to_string().contains("cancelled"));
}

#[test]
fn non_ascii_ssid_is_preserved_but_controls_are_escaped() {
    let mut ap = management(1, 0x80, false);
    ap.truncate(13 + 36);
    let name = "Mạng\nriêng";
    ap.extend([0, name.len() as u8]);
    ap.extend(name.as_bytes());
    let result = analyze(&pcap(127, &[ap]), &RUN).unwrap();
    assert!(
        result
            .details
            .iter()
            .any(|line| line.contains("Mạng\\nriêng"))
    );
}

#[test]
#[ignore = "Run explicitly for a local parser throughput measurement"]
fn benchmark_offline_pcap() {
    let pkt = http(b"GET / HTTP/1.1\r\nHost: example.invalid\r\n\r\n");
    let single = pcap(1, &[pkt]);
    let mut bytes = single[..24].to_vec();
    let packets = 250_000;
    for _ in 0..packets {
        bytes.extend_from_slice(&single[24..]);
    }
    let mut times = Vec::new();
    for _ in 0..5 {
        let start = std::time::Instant::now();
        let result = analyze(&bytes, &RUN).unwrap();
        times.push(start.elapsed());
        assert!(result.summary.contains("250000 packets"));
        assert_eq!(result.findings.len(), 1);
    }
    times.sort_unstable();
    println!(
        "{} bytes, {packets} packets, 5 runs: {times:?}, median {:.1} MiB/s",
        bytes.len(),
        bytes.len() as f64 / 1_048_576.0 / times[2].as_secs_f64()
    );
}
