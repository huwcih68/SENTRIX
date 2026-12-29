use super::*;
use etherparse::PacketBuilder;
use std::collections::BTreeMap;
use std::io::{BufWriter, Write};

pub fn ip(i: usize) -> [u8; 4] {
    [10, 42, (i / 250) as u8, (i % 250 + 1) as u8]
}
fn mac(i: usize) -> [u8; 6] {
    let [a, b, c, d] = (i as u32).to_be_bytes();
    [2, 42, a, b, c, d]
}
fn dns(id: u16, response: bool) -> Vec<u8> {
    let mut v = id.to_be_bytes().to_vec();
    v.extend(if response {
        [129, 128, 0, 1, 0, 1]
    } else {
        [1, 0, 0, 1, 0, 0]
    });
    v.extend(b"\0\0\0\0\x07example\x04test\0\0\x01\0\x01");
    if response {
        v.extend([192, 12, 0, 1, 0, 1, 0, 0, 0, 60, 0, 4, 10, 42, 0, 1]);
    }
    v
}
fn beacon(radio: bool, seq: usize) -> Vec<u8> {
    let mut v = if radio {
        vec![0, 0, 13, 0, 40, 0, 0, 0, 108, 9, 160, 0, 210]
    } else {
        vec![]
    };
    v.extend([128, 0, 0, 0]);
    v.extend([255; 6]);
    v.extend(mac(1));
    v.extend(mac(1));
    v.extend(((seq as u16) << 4).to_le_bytes());
    v.extend((seq as u64 * 102400).to_le_bytes());
    v.extend([100, 0, 1, 4, 0, 4]);
    v.extend(b"LAB1");
    v.extend([1, 2, 130, 132, 3, 1, 1]);
    v
}
fn special(kind: &str, i: usize) -> Result<Vec<u8>> {
    let mut v = vec![];
    match kind {
        "ARP" => {
            v.extend([255; 6]);
            v.extend(mac(0));
            v.extend([8, 6, 0, 1, 8, 0, 6, 4, 0, 1]);
            v.extend(mac(0));
            v.extend(ip(0));
            v.extend([0; 6]);
            v.extend(ip(1));
        }
        "ICMP" => PacketBuilder::ethernet2(mac(0), mac(1))
            .ipv4(ip(0), ip(1), 64)
            .icmpv4_echo_request(1, i as u16)
            .write(&mut v, b"example.test")?,
        "IPv6" => PacketBuilder::ethernet2(mac(0), mac(1))
            .ipv6(
                [32, 1, 13, 184, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
                [32, 1, 13, 184, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2],
                64,
            )
            .udp(41000, 9999)
            .write(&mut v, b"example.test")?,
        _ => v = beacon(kind == "Radio", i),
    }
    Ok(v)
}
fn frame(kind: &str, flow: usize, k: usize, n: usize, c: &Config) -> Result<(Vec<u8>, bool)> {
    let a = flow % c.hosts;
    let b = (a + 1) % c.hosts;
    let reverse = if kind == "UDP" || kind == "DNS" {
        k % 2 == 1
    } else {
        k == 1 || k == n - 2 || (k >= 4 && k < n - 3 && k.is_multiple_of(2))
    };
    let src = 40000 + (flow / c.hosts) as u16;
    let dst = match kind {
        "DNS" => 53,
        "HTTP" => 80,
        "TLS" => 443,
        _ => 9999,
    };
    let (s, d, sp, dp) = if reverse {
        (b, a, dst, src)
    } else {
        (a, b, src, dst)
    };
    let packet = PacketBuilder::ethernet2(mac(s), mac(d)).ipv4(ip(s), ip(d), 64);
    let mut out = Vec::new();
    if matches!(kind, "DNS" | "UDP") {
        let p = if kind == "DNS" {
            dns((flow * 17 + k / 2) as u16, reverse)
        } else {
            b"example.test".to_vec()
        };
        packet.udp(sp, dp).write(&mut out, &p)?;
    } else {
        let (req, res): (&[u8], &[u8]) = match kind {
            "HTTP" => (
                b"GET /index HTTP/1.1\r\nHost: example.test\r\n\r\n",
                b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nOK",
            ),
            "TLS" => (
                b"\x17\x03\x03\x00\x08\x01\x02\x03\x04\x05\x06\x07\x08",
                b"\x17\x03\x03\x00\x08\x01\x02\x03\x04\x05\x06\x07\x08",
            ),
            _ => (b"ping", b"pong"),
        };
        let base = (c.seed as u32 & 0xffff) + flow as u32 * 100;
        let sent = k.min(n - 3).saturating_sub(3) as u32;
        let ca =
            base + u32::from(k > 0) + sent.div_ceil(2) * req.len() as u32 + u32::from(k > n - 3);
        let cb =
            base + 500 + u32::from(k > 1) + (sent / 2) * res.len() as u32 + u32::from(k > n - 2);
        let (seq, ack) = if reverse { (cb, ca) } else { (ca, cb) };
        let mut tcp = packet.tcp(sp, dp, seq, 32768);
        if k < 2 {
            tcp = tcp.syn()
        }
        if k > 0 {
            tcp = tcp.ack(ack)
        }
        if k == n - 3 || k == n - 2 {
            tcp = tcp.fin()
        }
        let payload = if (3..n - 3).contains(&k) {
            if reverse { res } else { req }
        } else {
            &[]
        };
        tcp.write(&mut out, payload)?;
    }
    Ok((out, reverse))
}
fn words(w: &mut impl Write, values: &[u32]) -> Result<()> {
    for v in values {
        w.write_all(&v.to_le_bytes())?;
    }
    Ok(())
}
pub fn capture(path: &Path, kind: &str, c: &Config) -> Result<Value> {
    let ng = path.extension().is_some_and(|s| s == "pcapng");
    let link = match kind {
        "Radio" => 127,
        "WiFi" => 105,
        _ => 1,
    };
    let interfaces = if kind == "Dual" { 2 } else { 1 };
    let mut w = BufWriter::new(fs::File::create(path)?);
    if ng {
        words(
            &mut w,
            &[0x0a0d0d0a, 28, 0x1a2b3c4d, 1, u32::MAX, u32::MAX, 28],
        )?;
        for _ in 0..interfaces {
            words(&mut w, &[1, 20, link, 65535, 20])?;
        }
    } else {
        words(&mut w, &[0xa1b2c3d4, 0x00040002, 0, 0, 65535, link])?;
    }
    let mut protocols = BTreeMap::new();
    let mut i = 0usize;
    let pairs = c.flows / 2;
    let special_kind = matches!(kind, "Radio" | "WiFi" | "ARP" | "ICMP" | "IPv6" | "Both");
    let total = if special_kind {
        16
    } else if matches!(kind, "Mixed" | "Dual") {
        c.packets
    } else {
        40
    };
    let groups = if special_kind {
        1
    } else if !matches!(kind, "Mixed" | "Dual") {
        2
    } else {
        pairs
    };
    for f in 0..groups {
        let n = total / groups + usize::from(f < total % groups);
        let proto = match kind {
            "Mixed" | "Dual" => c.mix[(f + c.seed as usize % c.mix.len()) % c.mix.len()].as_str(),
            _ => kind,
        };
        for k in 0..n {
            let proto = if kind == "Both" {
                if k % 2 == 0 { "IPv6" } else { "ICMP" }
            } else {
                proto
            };
            let data = if special_kind {
                special(proto, i)?
            } else {
                frame(proto, f, k, n, c)?.0
            };
            let label = match proto {
                "HTTP" | "TLS" if !(3..n - 3).contains(&k) => "TCP",
                "Both" | "IPv6" => "UDP",
                "Radio" | "WiFi" => "802.11",
                _ => proto,
            };
            *protocols.entry(label.to_string()).or_insert(0usize) += 1;
            let ts = c.start * 1_000_000
                + (((c.end - c.start) as u128 * 1_000_000 * i as u128) / (total - 1) as u128)
                    as u64;
            let len = data.len() as u32;
            if ng {
                let padded = len.next_multiple_of(4);
                let size = 32 + padded;
                words(
                    &mut w,
                    &[
                        6,
                        size,
                        i as u32 % interfaces,
                        (ts >> 32) as u32,
                        ts as u32,
                        len,
                        len,
                    ],
                )?;
                w.write_all(&data)?;
                w.write_all(&[0; 3][..(padded - len) as usize])?;
                words(&mut w, &[size])?;
            } else {
                words(
                    &mut w,
                    &[(ts / 1_000_000) as u32, (ts % 1_000_000) as u32, len, len],
                )?;
                w.write_all(&data)?;
            }
            i += 1;
        }
    }
    w.flush()?;
    let flows = match kind {
        "IPv6" | "Both" => 1,
        _ if special_kind => 0,
        _ => groups * 2,
    };
    let hosts = match kind {
        "WiFi" | "Radio" => 0,
        "Both" => 4,
        "ARP" => 1,
        _ if special_kind => 2,
        _ => c.hosts.min(groups + 1),
    };
    Ok(
        json!({"packets":i,"protocols":protocols,"flows":flows,"assets":hosts,"interfaces":interfaces}),
    )
}
