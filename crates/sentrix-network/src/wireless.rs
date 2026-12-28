//! Passive management-frame inventory. Every alert describes an observation
//! or a hypothesis. BSSIDs and SSIDs are unauthenticated broadcast data.
use super::{Count, MAX_KEYS, Stats, record};
use std::collections::{BTreeMap, BTreeSet};

type Mac = [u8; 6];
pub(super) fn mac([a, b, c, d, e, f]: Mac) -> String {
    format!("{a:02x}:{b:02x}:{c:02x}:{d:02x}:{e:02x}:{f:02x}")
}

#[derive(Default)]
pub(super) struct Inventory {
    access: BTreeMap<Mac, AccessPoint>,
    ssids: BTreeMap<Vec<u8>, (Mac, bool, u64)>,
    deauth: BTreeMap<(Mac, i64), Count>,
    warned: BTreeSet<Mac>,
}
struct AccessPoint {
    name: Vec<u8>,
    channel: Option<u16>,
    rssi: Option<i8>,
    security: &'static str,
    first: u64,
}

impl Inventory {
    pub fn len(&self) -> usize {
        self.access.len()
    }
    pub fn describe(&self, details: &mut Vec<String>) {
        if self.access.len() > 64 {
            details.push(format!(
                "First 64 of {} BSSIDs sorted by address",
                self.access.len()
            ));
        }
        for (address, ap) in self.access.iter().take(64) {
            let name = if ap.name.is_empty() {
                "(hidden)".to_string()
            } else {
                String::from_utf8_lossy(&ap.name)
                    .chars()
                    .flat_map(char::escape_debug)
                    .collect()
            };
            let ch = ap.channel.map_or_else(|| "n/a".into(), |v| v.to_string());
            let db = ap.rssi.map_or_else(|| "n/a".into(), |v| format!("{v} dBm"));
            details.push(format!(
                "SSID {name} · BSSID {} · Ch {ch} · {db} · {} · #{}",
                mac(*address),
                ap.security,
                ap.first
            ));
        }
    }
}

#[derive(Default)]
struct Radio {
    channel: Option<u16>,
    rssi: Option<i8>,
}

fn channel(freq: u16) -> Option<u16> {
    match freq {
        2484 => Some(14),
        2412..=2472 => Some((freq - 2407) / 5),
        5005..=5895 => Some((freq - 5000) / 5),
        5935 => Some(2),
        5955..=7115 => Some((freq - 5950) / 5),
        _ => None,
    }
}

fn le(data: &[u8], pos: usize) -> Option<u16> {
    Some(u16::from_le_bytes(data.get(pos..pos + 2)?.try_into().ok()?))
}

// The standard radiotap fields up to dBm signal come before vendor namespaces.
// Skip extended presence words before applying alignment relative to header start.
fn radiotap(input: &[u8]) -> Option<(Radio, &[u8])> {
    if *input.first()? != 0 {
        return None;
    }
    let len = usize::from(le(input, 2)?);
    let header = input.get(..len)?;
    let mut frame = input.get(len..)?;
    let mut pos = 8usize;
    while *header.get(pos - 1)? & 128 != 0 {
        pos += 4;
        if pos > 256 {
            return None;
        }
    }
    let fields = *header.get(4)?;
    let mut radio = Radio::default();
    for (index, (align, size)) in [(8, 8), (1, 1), (1, 1), (2, 4), (2, 2), (1, 1)]
        .into_iter()
        .enumerate()
    {
        if fields & (1 << index) == 0 {
            continue;
        }
        pos = pos.next_multiple_of(align);
        let value = header.get(pos..pos + size)?;
        match index {
            1 => {
                if value[0] & 0x40 != 0 {
                    return None;
                }
                if value[0] & 0x10 != 0 {
                    frame = frame.get(..frame.len().checked_sub(4)?)?;
                }
            }
            3 => radio.channel = channel(le(value, 0)?),
            5 => radio.rssi = Some(value[0] as i8),
            _ => {}
        }
        pos += size;
    }
    Some((radio, frame))
}

pub(super) fn observed_channel(input: &[u8]) -> Option<u16> {
    radiotap(input)?.0.channel
}

fn rsn(bytes: &[u8]) -> Option<&'static str> {
    if le(bytes, 0)? != 1 {
        return None;
    }
    let pairs = usize::from(le(bytes, 6)?);
    if pairs == 0 {
        return None;
    }
    let pos = 8 + 4 * pairs;
    let count = usize::from(le(bytes, pos)?);
    if count == 0 {
        return None;
    }
    let akms = bytes.get(pos + 2..pos + 2 + count * 4)?;
    let mut sae = false;
    let mut psk = false;
    let mut enterprise = false;
    for akm in akms.as_chunks::<4>().0 {
        match akm {
            [0, 15, 172, 8 | 9] => sae = true,
            [0, 15, 172, 2 | 4 | 6] => psk = true,
            [0, 15, 172, 1 | 3 | 5 | 11 | 12 | 13] => enterprise = true,
            [0, 15, 172, 18] => return Some("OWE"),
            _ => {}
        }
    }
    Some(if sae && psk {
        "WPA2/WPA3 transition"
    } else if sae {
        "WPA3-SAE"
    } else if psk {
        "WPA2-PSK"
    } else if enterprise {
        "RSN enterprise"
    } else {
        "RSN"
    })
}

fn beacon(frame: &[u8], radio: Radio, n: u64) -> Option<AccessPoint> {
    let private = le(frame, 34)? & 0x10 != 0;
    let mut tags = frame.get(36..)?;
    let mut name = None;
    let mut channel = radio.channel;
    let mut method = None;
    let mut wpa = false;
    let mut elements = 0;
    while !tags.is_empty() {
        elements += 1;
        if elements > 512 {
            return None;
        }
        let id = tags[0];
        let end = 2 + usize::from(*tags.get(1)?);
        let value = tags.get(2..end)?;
        match id {
            0 if value.len() <= 32 => {
                if name.is_some() {
                    return None;
                }
                name = Some(if value.iter().all(|&b| b == 0) {
                    Vec::new()
                } else {
                    value.to_vec()
                });
            }
            3 if value.len() == 1 => channel = Some(value[0].into()),
            48 => method = Some(rsn(value)?),
            221 if value.starts_with(&[0, 80, 242, 1]) => wpa = true,
            _ => {}
        }
        tags = &tags[end..];
    }
    let security = method.unwrap_or(if wpa {
        "WPA"
    } else if private {
        "Privacy set, no RSN/WPA"
    } else {
        "Open"
    });
    Some(AccessPoint {
        name: name?,
        channel,
        rssi: radio.rssi,
        security,
        first: n,
    })
}

impl Stats {
    pub(super) fn wifi(&mut self, link: u16, time: Option<i64>, data: &[u8]) -> bool {
        let (radio, frame) = if link == 127 {
            self.mark("Radiotap");
            let Some(pair) = radiotap(data) else {
                return false;
            };
            pair
        } else {
            (Radio::default(), data)
        };
        self.mark("802.11");
        if frame.len() < 2 || frame[0] & 3 != 0 {
            return false;
        }
        if !matches!(frame[0], 0x80 | 0x50 | 0xc0) {
            return true;
        }
        if frame.len() < 24 {
            return false;
        }
        let Ok(id) = <Mac>::try_from(&frame[16..22]) else {
            return false;
        };
        if frame[0] == 0xc0 {
            if frame.len() < 26 {
                return false;
            }
            self.mark("Deauthentication");
            if let Some(sec) = time {
                if !record(&mut self.radio.deauth, (id, sec), self.n, frame.len()) {
                    self.limited = true;
                } else if let Some(c) = self.radio.deauth.get(&(id, sec))
                    && c.packets == 20
                {
                    self.finding(
                        super::EvidenceField::WifiControl,
                        Some(c.first),
                        "Possible Wi-Fi deauthentication flood",
                        "Medium",
                        format!("BSSID {} · 20 frames in Unix second {sec} · first #{} · threshold #{}",
                            mac(id), c.first, self.n),
                        "Check AP restart logs, retransmissions and client roaming. Verify protected management frames are enabled.",
                    );
                }
            }
            return true;
        }
        self.mark(if frame[0] == 0x80 {
            "Beacon"
        } else {
            "Probe response"
        });
        let Some(ap) = beacon(frame, radio, self.n) else {
            return false;
        };
        if self.radio.access.len() >= MAX_KEYS && !self.radio.access.contains_key(&id) {
            self.limited = true;
            return true;
        }
        if let Some(known) = self.radio.access.get(&id)
            && (!known.name.is_empty() || ap.name.is_empty())
        {
            return true;
        }
        let open = ap.security == "Open";
        if open && !self.radio.access.contains_key(&id) {
            self.finding(
                super::EvidenceField::WifiPrivacy,
                None,
                "Open Wi-Fi advertised",
                "Low",
                format!(
                    "Packet #{} · BSSID {} · privacy flag clear, no RSN/WPA",
                    self.n,
                    mac(id)
                ),
                "Confirm guest-network policy. Consider OWE or WPA3 and isolate guest devices.",
            );
        }
        if !ap.name.is_empty() {
            if let Some(&(other, was_open, first)) = self.radio.ssids.get(&ap.name) {
                if other != id && was_open != open && self.radio.warned.insert(id) {
                    self.finding(
                        super::EvidenceField::WifiPrivacy,
                        Some(first),
                        "Possible rogue AP / evil twin — verify inventory",
                        "Medium",
                        format!("Packets #{first} and #{} · BSSIDs {} and {} · same advertised SSID with different privacy settings",
                            self.n, mac(other), mac(id)),
                        "Compare both BSSIDs with the approved AP list. Mixed guest networks and migrations can also explain this difference.",
                    );
                }
            } else {
                self.radio.ssids.insert(ap.name.clone(), (id, open, self.n));
            }
        }
        self.radio.access.insert(id, ap);
        true
    }
}
