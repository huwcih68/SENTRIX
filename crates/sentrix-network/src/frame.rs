//! Index metadata and selected-frame fields share the same decoder.
//! Ranges are relative to the captured frame, never to a reconstructed stream.
use etherparse::{NetSlice, SlicedPacket, TransportSlice};
use std::net::{IpAddr, Ipv4Addr};

#[derive(Default, Debug, Clone)]
pub struct Header {
    pub src: Option<IpAddr>,
    pub dst: Option<IpAddr>,
    pub sport: u16,
    pub dport: u16,
    pub ttl: Option<u8>,
    pub flags: u8,
    pub channel: Option<u16>,
    pub dns_request: bool,
    pub transport: &'static str,
    pub protocol: &'static str,
    pub query: Option<Box<str>>,
    pub mac: Option<[u8; 6]>,
    pub dest_mac: Option<[u8; 6]>,
}
impl Header {
    pub fn flags_text(&self) -> String {
        ["FIN", "SYN", "RST", "PSH", "ACK", "URG", "ECE", "CWR"]
            .iter()
            .enumerate()
            .filter_map(|(n, f)| (self.flags & (1 << n) != 0).then_some(*f))
            .collect::<Vec<_>>()
            .join(" ")
    }
    pub fn info(&self) -> String {
        if let Some(q) = &self.query {
            return q.to_string();
        }
        if !self.transport.is_empty() {
            return format!("{} → {}  {}", self.sport, self.dport, self.flags_text());
        }
        self.protocol.into()
    }
}
#[derive(Debug)]
pub struct Field {
    pub name: &'static str,
    pub value: String,
    pub start: usize,
    pub len: usize,
    pub layer: bool,
}
pub fn mac(s: &[u8]) -> String {
    s.iter()
        .map(|x| format!("{x:02x}"))
        .collect::<Vec<_>>()
        .join(":")
}
pub fn decode(link: u16, data: &[u8], mut fields: Option<&mut Vec<Field>>) -> Header {
    let mut h = Header {
        protocol: "Unknown",
        ..Default::default()
    };
    macro_rules! add {
        ($layer:expr,$name:expr,$val:expr,$pos:expr,$len:expr) => {
            if let Some(ref mut list) = fields {
                let (start, len): (usize, usize) = ($pos, $len);
                if len > 0 && start.saturating_add(len) <= data.len() {
                    list.push(Field {
                        name: $name,
                        value: ($val).to_string(),
                        start,
                        len,
                        layer: $layer,
                    });
                }
            }
        };
    }
    macro_rules! layer {
        ($n:expr,$p:expr,$l:expr) => {
            add!(true, $n, "", $p, $l)
        };
    }
    macro_rules! field {
        ($n:expr,$v:expr,$p:expr,$l:expr) => {
            add!(false, $n, $v, $p, $l)
        };
    }
    let offset = |s: &[u8]| (s.as_ptr() as usize).saturating_sub(data.as_ptr() as usize);
    layer!("Frame", 0, data.len());
    field!("Captured bytes", data.len(), 0, data.len());
    if link == 105 || link == 127 {
        let mut pos = 0;
        if link == 127 {
            if data.len() < 8 {
                return h;
            }
            pos = u16::from_le_bytes([data[2], data[3]]) as usize;
            if !(8..=data.len()).contains(&pos) {
                return h;
            }
            h.channel = super::wireless::observed_channel(data);
            layer!("Radiotap", 0, pos);
            field!("Header length", pos, 2, 2);
            field!("Present bitmap", mac(&data[4..8]), 4, 4);
        }
        if data.len() >= pos + 2 {
            h.protocol = "802.11";
            layer!("IEEE 802.11", pos, data.len() - pos);
            field!("Frame control", mac(&data[pos..pos + 2]), pos, 2);
            if matches!(data[pos], 0x80 | 0x50) && data.len() >= pos + 36 {
                field!("Privacy flag", data[pos + 34] & 0x10 != 0, pos + 34, 1);
            }
            h.dest_mac = data.get(pos + 4..pos + 10).and_then(|v| v.try_into().ok());
            let control = data[pos] & 0x0c == 4;
            if !control {
                h.mac = data.get(pos + 10..pos + 16).and_then(|v| v.try_into().ok());
            }
            for (i, n) in ["Receiver", "Transmitter", "Address 3"]
                .iter()
                .take(if control { 1 } else { 3 })
                .enumerate()
            {
                let p = pos + 4 + i * 6;
                field!(*n, mac(&data[p..p + 6]), p, 6);
            }
        }
        return h;
    }
    let packet = match link {
        1 => {
            if data.len() >= 14 {
                layer!("Ethernet II", 0, 14);
                h.mac = data[6..12].try_into().ok();
                h.dest_mac = data[..6].try_into().ok();
                field!("Destination", mac(&data[..6]), 0, 6);
                field!("Source", mac(&data[6..12]), 6, 6);
                field!(
                    "EtherType",
                    format!("0x{:02x}{:02x}", data[12], data[13]),
                    12,
                    2
                );
            }
            SlicedPacket::from_ethernet(data)
        }
        113 => SlicedPacket::from_linux_sll(data),
        276 if data.len() >= 20 => SlicedPacket::from_ether_type(
            etherparse::EtherType(u16::from_be_bytes([data[0], data[1]])),
            &data[20..],
        ),
        101 | 228 | 229 => SlicedPacket::from_ip(data),
        _ => return h,
    };
    let Ok(packet) = packet else { return h };
    match packet.net {
        Some(NetSlice::Ipv4(p)) => {
            let ip = p.header();
            let i = offset(ip.slice());
            h.protocol = "IPv4";
            h.src = Some(ip.source_addr().into());
            h.dst = Some(ip.destination_addr().into());
            h.ttl = Some(ip.ttl());
            layer!("IPv4", i, ip.slice().len());
            field!("Version / IHL", format!("4 / {} B", ip.slice().len()), i, 1);
            field!("Total length", ip.total_len(), i + 2, 2);
            field!("Identification", ip.identification(), i + 4, 2);
            field!("Time to live", ip.ttl(), i + 8, 1);
            field!("Protocol", ip.protocol().0, i + 9, 1);
            field!("Checksum", ip.header_checksum(), i + 10, 2);
            field!("Source", ip.source_addr(), i + 12, 4);
            field!("Destination", ip.destination_addr(), i + 16, 4);
        }
        Some(NetSlice::Ipv6(p)) => {
            let ip = p.header();
            let i = offset(ip.slice());
            h.protocol = "IPv6";
            h.src = Some(ip.source_addr().into());
            h.dst = Some(ip.destination_addr().into());
            h.ttl = Some(ip.hop_limit());
            layer!("IPv6", i, 40);
            field!("Payload length", ip.payload_length(), i + 4, 2);
            field!("Next header", ip.next_header().0, i + 6, 1);
            field!("Hop limit", ip.hop_limit(), i + 7, 1);
            field!("Source", ip.source_addr(), i + 8, 16);
            field!("Destination", ip.destination_addr(), i + 24, 16);
        }
        Some(NetSlice::Arp(p)) => {
            h.protocol = "ARP";
            let s = p.sender_protocol_addr();
            let t = p.target_protocol_addr();
            let i = offset(p.sender_hw_addr()).saturating_sub(8);
            layer!("ARP", i, offset(t) + t.len() - i);
            field!("Operation", p.operation().0, i + 6, 2);
            field!(
                "Sender hardware",
                mac(p.sender_hw_addr()),
                i + 8,
                p.sender_hw_addr().len()
            );
            if let (Ok(src), Ok(dst)) = (<[u8; 4]>::try_from(s), <[u8; 4]>::try_from(t)) {
                h.src = Some(Ipv4Addr::from(src).into());
                h.dst = Some(Ipv4Addr::from(dst).into());
                field!("Sender", Ipv4Addr::from(src), offset(s), 4);
                field!("Target", Ipv4Addr::from(dst), offset(t), 4);
            }
            return h;
        }
        None => return h,
    }
    let payload = match packet.transport {
        Some(TransportSlice::Tcp(t)) => {
            let i = offset(t.slice());
            h.transport = "TCP";
            h.sport = t.source_port();
            h.dport = t.destination_port();
            h.flags = t.slice()[13];
            layer!("TCP", i, t.slice().len() - t.payload().len());
            field!("Source port", h.sport, i, 2);
            field!("Destination port", h.dport, i + 2, 2);
            field!("Sequence number", t.sequence_number(), i + 4, 4);
            field!("Acknowledgment", t.acknowledgment_number(), i + 8, 4);
            field!("Flags", h.flags_text(), i + 13, 1);
            field!("Window", t.window_size(), i + 14, 2);
            field!("Checksum", t.checksum(), i + 16, 2);
            t.payload()
        }
        Some(TransportSlice::Udp(u)) => {
            let i = offset(u.slice());
            h.transport = "UDP";
            h.sport = u.source_port();
            h.dport = u.destination_port();
            layer!("UDP", i, 8);
            field!("Source port", h.sport, i, 2);
            field!("Destination port", h.dport, i + 2, 2);
            field!("Length", u.length(), i + 4, 2);
            field!("Checksum", u.checksum(), i + 6, 2);
            u.payload()
        }
        Some(TransportSlice::Icmpv4(t)) => {
            h.protocol = "ICMP";
            let i = offset(t.slice());
            layer!("ICMP", i, t.slice().len());
            field!("Type", data[i], i, 1);
            field!("Code", data[i + 1], i + 1, 1);
            return h;
        }
        Some(TransportSlice::Icmpv6(t)) => {
            h.protocol = "ICMPv6";
            let i = offset(t.slice());
            layer!("ICMPv6", i, t.slice().len());
            field!("Type", data[i], i, 1);
            field!("Code", data[i + 1], i + 1, 1);
            return h;
        }
        _ => return h,
    };
    h.protocol = h.transport;
    let tcp = h.transport == "TCP";
    let i = offset(payload);
    if (h.sport == 53 || h.dport == 53) && super::dns_header(payload, tcp) {
        h.protocol = "DNS";
        let start = i + if tcp { 2 } else { 0 };
        layer!("DNS", start, payload.len() - (start - i));
        for (j, n) in [
            "Transaction ID",
            "Flags",
            "Questions",
            "Answers",
            "Authority",
            "Additional",
        ]
        .iter()
        .enumerate()
        {
            let k = start + 2 * j;
            field!(*n, u16::from_be_bytes([data[k], data[k + 1]]), k, 2);
        }
        h.dns_request = data[start + 2] & 0x80 == 0;
        if data[start + 4..start + 6] == [0, 0] {
            return h;
        }
        let mut pos = start + 12;
        let mut labels = Vec::new();
        while pos < i + payload.len() && pos - start < 267 {
            let n = data[pos] as usize;
            pos += 1;
            if n == 0 {
                if !labels.is_empty() {
                    let q = labels.join(".");
                    field!("Question name", &q, start + 12, pos - start - 12);
                    h.query = Some(q.into());
                }
                break;
            }
            if n > 63
                || pos + n > i + payload.len()
                || !data[pos..pos + n].iter().all(u8::is_ascii_graphic)
            {
                break;
            }
            labels.push(String::from_utf8_lossy(&data[pos..pos + n]));
            pos += n;
        }
    } else if tcp && super::http_header(payload) {
        h.protocol = "HTTP";
        layer!("HTTP", i, payload.len());
        if fields.is_some()
            && let Some(at) = super::authorization_offset(payload)
        {
            // Select the name only. The header value must not be copied to tree metadata.
            field!(
                "Authorization",
                "[redacted]",
                i + at,
                b"Authorization".len()
            );
        }
        let line = payload
            .split(|b| *b == 13 || *b == 10)
            .next()
            .unwrap_or_default();
        field!(
            "Start line",
            String::from_utf8_lossy(&line[..line.len().min(300)]),
            i,
            line.len()
        );
    } else if tcp
        && matches!(payload,[20..=24,3,0..=3,a,b,..] if (1..=18432).contains(&u16::from_be_bytes([*a,*b])))
    {
        h.protocol = "TLS";
        layer!("TLS", i, payload.len());
        field!("Record type", payload[0], i, 1);
        field!("Legacy version", mac(&payload[1..3]), i + 1, 2);
        field!(
            "Record length",
            u16::from_be_bytes([payload[3], payload[4]]),
            i + 3,
            2
        );
    } else if !payload.is_empty() {
        layer!("Payload", i, payload.len());
    }
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn radio_channel_and_field_boundaries() {
        let mut data = vec![0, 0, 12, 0, 8, 0, 0, 0, 0x6c, 0x09, 0, 0, 0x80, 0, 0, 0];
        data.extend(0u8..20);
        for n in 0..=data.len() {
            let mut fields = Vec::new();
            let h = decode(127, &data[..n], Some(&mut fields));
            assert!(fields.iter().all(|f| f.start + f.len <= n));
            if n == data.len() {
                assert_eq!(h.channel, Some(1));
                assert_eq!(h.mac, Some([6, 7, 8, 9, 10, 11]));
                assert_eq!(h.dest_mac, Some([0, 1, 2, 3, 4, 5]));
            }
        }
    }
}
