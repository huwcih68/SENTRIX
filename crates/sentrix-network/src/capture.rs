//! A streaming envelope around pcap-parser. Check lengths before allocating,
//! skip unrelated metadata (including decryption secrets) and retain no payloads.
use crate::Stats;
use anyhow::{Context, Result, anyhow, bail, ensure};
use pcap_parser::{
    Block, parse_block_be, parse_block_le, parse_pcap_header, traits::PcapNGPacketBlock,
};
use std::{
    io::Read,
    sync::atomic::{AtomicBool, Ordering},
};

const LIMIT: usize = 4 * 1024 * 1024;
const SHB: [u8; 4] = 0x0a0d0d0au32.to_le_bytes();

#[derive(Clone, Copy)]
struct Interface {
    link: u16,
    snap: u32,
    units: u64,
    offset: i64,
}

fn number(big: bool, bytes: &[u8]) -> u32 {
    let raw = [bytes[0], bytes[1], bytes[2], bytes[3]];
    if big {
        u32::from_be_bytes(raw)
    } else {
        u32::from_le_bytes(raw)
    }
}

fn next_prefix(input: &mut impl Read, header: &mut [u8]) -> Result<bool> {
    if input.read(&mut header[..1])? == 0 {
        return Ok(false);
    }
    input
        .read_exact(&mut header[1..])
        .context("Truncated capture header")?;
    Ok(true)
}

fn check(cancelled: &AtomicBool) -> Result<()> {
    ensure!(!cancelled.load(Ordering::Relaxed), "Analysis cancelled");
    Ok(())
}

pub(crate) type Visitor<'a> = dyn FnMut(u64, u16, Option<i128>, u32, &[u8]) + 'a;

pub(crate) fn scan(
    mut input: impl Read,
    cancelled: &AtomicBool,
    visit: &mut Visitor<'_>,
) -> Result<Stats> {
    check(cancelled)?;
    let mut header = [0; 24];
    input
        .read_exact(&mut header[..4])
        .context("Missing capture signature")?;
    let mut stats = Stats::default();
    if header[..4] == SHB {
        stats.format = "PCAPNG";
        ng(input, cancelled, &mut stats, visit)?;
    } else {
        stats.format = "PCAP";
        input
            .read_exact(&mut header[4..])
            .context("Truncated PCAP header")?;
        let (_, h) =
            parse_pcap_header(&header).map_err(|_| anyhow!("Unrecognized PCAP signature"))?;
        ensure!(
            !h.is_modified_format() && h.version_major == 2 && h.version_minor == 4,
            "Unsupported PCAP version"
        );
        let big = h.is_bigendian();
        let mut data = Vec::new();
        let mut frame = [0; 16];
        let mut pos = 24u64;
        while next_prefix(&mut input, &mut frame)? {
            check(cancelled)?;
            let sec = number(big, &frame);
            let frac = number(big, &frame[4..]);
            let cap = number(big, &frame[8..]);
            let orig = number(big, &frame[12..]);
            let ticks = if h.is_nanosecond_precision() {
                1_000_000_000
            } else {
                1_000_000
            };
            ensure!(frac < ticks, "Invalid PCAP subsecond timestamp");
            ensure!(
                cap as usize <= LIMIT && cap <= orig && (h.snaplen == 0 || cap <= h.snaplen),
                "Invalid or oversized PCAP record #{}",
                stats.n + 1
            );
            data.resize(cap as usize, 0);
            input
                .read_exact(&mut data)
                .with_context(|| format!("Truncated PCAP record #{}", stats.n + 1))?;
            visit(
                pos + 16,
                h.network.0 as u16,
                Some(sec as i128 * 1_000_000_000 + frac as i128 * (1_000_000_000 / ticks) as i128),
                orig,
                &data,
            );
            pos += 16 + cap as u64;
            stats.packet(h.network.0 as u16, Some(sec.into()), &data, cap < orig)?;
        }
    }
    check(cancelled)?;
    Ok(stats)
}

fn ng(
    mut input: impl Read,
    cancelled: &AtomicBool,
    stats: &mut Stats,
    visit: &mut Visitor<'_>,
) -> Result<()> {
    let mut pos = 0u64;
    let mut prefix = [0; 12];
    prefix[..4].copy_from_slice(&SHB);
    input
        .read_exact(&mut prefix[4..])
        .context("Truncated PCAPNG header")?;
    let mut big = false;
    let mut interfaces: Vec<Interface> = Vec::new();
    let mut block = Vec::new();
    let mut blocks = 0u32;
    loop {
        check(cancelled)?;
        blocks += 1;
        ensure!(blocks <= 4_000_000, "PCAPNG block limit reached");
        if prefix[..4] == SHB {
            big = match &prefix[8..] {
                [0x1a, 0x2b, 0x3c, 0x4d] => true,
                [0x4d, 0x3c, 0x2b, 0x1a] => false,
                _ => bail!("Invalid PCAPNG byte order"),
            };
            interfaces.clear();
        }
        let kind = number(big, &prefix);
        let len = number(big, &prefix[4..]) as usize;
        ensure!(
            (12..=LIMIT).contains(&len) && len.is_multiple_of(4),
            "Invalid PCAPNG length at block {blocks}"
        );
        block.resize(len, 0);
        block[..12].copy_from_slice(&prefix);
        input
            .read_exact(&mut block[12..])
            .with_context(|| format!("Truncated PCAPNG block {blocks}"))?;
        ensure!(
            block[4..8] == block[len - 4..],
            "PCAPNG length mismatch at block {blocks}"
        );
        ensure!(kind != 2, "Obsolete PCAPNG Packet Block is not supported");
        if matches!(kind, 0x0a0d0d0a | 1 | 3 | 6) {
            // Limit option vectors separately from packet bytes.
            if kind == 6 {
                ensure!(
                    len >= 32 && len.saturating_sub(number(big, &block[20..]) as usize) <= 65_536,
                    "Bad PCAPNG record or oversized options"
                );
            } else if kind != 3 {
                ensure!(len <= 65_536, "Oversized PCAPNG metadata");
            }
            let parse = if big { parse_block_be } else { parse_block_le };
            let (_, parsed) =
                parse(&block).map_err(|_| anyhow!("Invalid PCAPNG block {blocks}"))?;
            match parsed {
                Block::SectionHeader(h) => {
                    ensure!(h.major_version == 1, "Unsupported PCAPNG section version")
                }
                Block::InterfaceDescription(i) => {
                    ensure!(interfaces.len() < 256, "Too many PCAPNG interfaces");
                    let res = i.if_tsresol;
                    let units = if res & 128 == 0 {
                        10u64.checked_pow(res.into())
                    } else {
                        1u64.checked_shl((res & 127).into())
                    }
                    .context("Unsupported PCAPNG time resolution")?;
                    // pcap-parser 0.17 reads the time offset as little-endian.
                    let offset = if big {
                        i.ts_offset().swap_bytes()
                    } else {
                        i.ts_offset()
                    };
                    interfaces.push(Interface {
                        link: i.linktype.0 as u16,
                        snap: i.snaplen,
                        units,
                        offset,
                    });
                }
                Block::EnhancedPacket(p) => {
                    let i = interfaces
                        .get(p.if_id as usize)
                        .context("Unknown PCAPNG interface")?;
                    ensure!(
                        p.caplen <= p.origlen && (i.snap == 0 || p.caplen <= i.snap),
                        "Invalid PCAPNG captured length"
                    );
                    let ticks = (u64::from(p.ts_high) << 32) | u64::from(p.ts_low);
                    let ts = i64::try_from(ticks / i.units)?
                        .checked_add(i.offset)
                        .context("PCAPNG time overflow")?;
                    let nanos = ts as i128 * 1_000_000_000
                        + (ticks % i.units) as i128 * 1_000_000_000 / i.units as i128;
                    visit(pos + 28, i.link, Some(nanos), p.origlen, p.packet_data());
                    stats.packet(i.link, Some(ts), p.packet_data(), p.caplen < p.origlen)?;
                }
                Block::SimplePacket(p) => {
                    let i = interfaces.first().context("Missing PCAPNG interface")?;
                    let cap = if i.snap == 0 {
                        p.origlen
                    } else {
                        i.snap.min(p.origlen)
                    } as usize;
                    ensure!(
                        cap <= LIMIT && p.data.len() == cap.next_multiple_of(4),
                        "Invalid simple packet length"
                    );
                    visit(pos + 12, i.link, None, p.origlen, &p.data[..cap]);
                    stats.packet(i.link, None, &p.data[..cap], cap < p.origlen as usize)?;
                }
                _ => {}
            }
        }
        pos += len as u64;
        if !next_prefix(&mut input, &mut prefix)? {
            break;
        }
    }
    Ok(())
}
