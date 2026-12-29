use super::*;
use quick_xml::{Reader, events::Event};
use regex::Regex;
use std::sync::LazyLock;
fn check(cancel: &AtomicBool, n: usize) -> Result<()> {
    ensure!(
        !cancel.load(Ordering::Relaxed),
        crate::InputError::Cancelled
    );
    ensure!(n <= 100_000, "Exposure index exceeds 100,000 observations");
    Ok(())
}
fn xml(text: &str, cancel: &AtomicBool) -> Result<Snapshot> {
    let mut reader = Reader::from_str(text);
    reader.config_mut().expand_empty_elements = true;
    let mut stack = vec![];
    let mut snapshot = Snapshot::default();
    let mut asset = Asset::default();
    let mut ips = vec![];
    let mut port = Port::default();
    let mut count = 0;
    let mut start = String::new();
    let mut closed = false;
    loop {
        check(cancel, count)?;
        match reader.read_event()? {
            Event::DocType(v) => ensure!(
                v.as_ref() == "nmaprun",
                "External or embedded DTD not accepted"
            ),
            Event::Start(e) => {
                ensure!(
                    !closed && stack.len() < 64,
                    "Invalid report depth or multiple roots"
                );
                let tag = e.name().as_ref().to_owned();
                let mut attrs = BTreeMap::new();
                for a in e.attributes() {
                    let a = a?;
                    ensure!(a.value.len() <= 65536, "XML attribute too large");
                    attrs.insert(
                        a.key.as_ref().to_owned(),
                        a.normalized_value(quick_xml::XmlVersion::Implicit1_0)?
                            .into_owned(),
                    );
                }
                let get = |k: &str| attrs.get(k).cloned().unwrap_or_default();
                let parent = stack.last().map(String::as_str).unwrap_or_default();
                match (parent, tag.as_str()) {
                    ("", "nmaprun") => {
                        snapshot.format = match get("scanner").as_str() {
                            "rustscan" => "RustScan XML",
                            "nmap" | "" => "Nmap XML",
                            _ => bail!("Unsupported XML producer"),
                        }
                        .into();
                        start = timestamp(&get("start"))?;
                    }
                    ("", _) => bail!("Expected nmaprun"),
                    ("nmaprun", "scaninfo") => {
                        snapshot.scope += &format!("{} {} ", get("protocol"), get("services"));
                    }
                    ("nmaprun", "host") => {
                        count += 1;
                        asset = Asset::default();
                        ips.clear();
                        asset.first = timestamp(&get("starttime"))?;
                        if asset.first.is_empty() {
                            asset.first = start.clone()
                        }
                        asset.last = timestamp(&get("endtime"))?;
                        if asset.last.is_empty() {
                            asset.last = asset.first.clone()
                        }
                        ensure!(asset.last >= asset.first, "Reversed host timestamps");
                    }
                    ("host", "address") => match get("addrtype").as_str() {
                        "mac" => {
                            asset.mac = get("addr");
                            asset.vendor = get("vendor")
                        }
                        "ipv4" | "ipv6" | "" => {
                            ips.push(get("addr").parse::<IpAddr>()?.to_string())
                        }
                        _ => (),
                    },
                    ("hostnames", "hostname") if asset.hostname.is_empty() => {
                        asset.hostname = get("name")
                    }
                    ("os", "osmatch") if get("accuracy") == "100" => asset.os = get("name"),
                    ("ports", "port") => {
                        count += 1;
                        port = Port {
                            port: get("portid").parse()?,
                            protocol: get("protocol").to_uppercase(),
                            basis: "Report".into(),
                            first: asset.first.clone(),
                            last: asset.last.clone(),
                            ..Default::default()
                        };
                        port.validate()?;
                    }
                    ("port", "state") => port.state = state(&get("state"))?,
                    ("port", "service") => {
                        port.service = get("name");
                        port.version = get("version");
                        port.encryption = get("tunnel");
                        port.product = get("product");
                        port.basis = match get("method").as_str() {
                            "table" => "Port hint",
                            "probed" => "Reported probe",
                            _ => "Report",
                        }
                        .into();
                    }
                    ("runstats", "finished") if get("exit") != "success" => snapshot.limited = true,
                    (_, "host" | "port" | "nmaprun") => bail!("Invalid report nesting"),
                    _ => (),
                }
                stack.push(tag);
            }
            Event::End(_) => match stack.pop().context("Unmatched closing tag")?.as_str() {
                "port" => {
                    ensure!(!port.state.is_empty(), "Port missing state");
                    asset.ports.insert(port.key(), std::mem::take(&mut port));
                }
                "host" => {
                    ensure!(!ips.is_empty(), "Host missing IP");
                    ensure!(ips.len() <= 16, "Too many addresses");
                    for ip in ips.drain(..) {
                        snapshot.assets.insert(ip, asset.clone());
                    }
                }
                "nmaprun" => closed = true,
                _ => (),
            },
            Event::Text(t) if stack.is_empty() => {
                ensure!(t.as_ref().trim().is_empty(), "Unexpected text outside root")
            }
            Event::Eof => break,
            _ => (),
        }
    }
    ensure!(closed && stack.is_empty(), "Incomplete XML report");
    Ok(snapshot)
}
fn row(s: &mut Snapshot, v: &Value, n: u64) -> Result<()> {
    let get = |keys: &[&str]| {
        keys.iter()
            .find_map(|k| match &v[k] {
                Value::String(t) if t != "-" => Some(t.trim().to_owned()),
                Value::Number(t) => Some(t.to_string()),
                _ => None,
            })
            .unwrap_or_default()
    };
    let src = get(&["src_ip", "id.orig_h", "src"]);
    let dst = get(&["dest_ip", "id.resp_h", "dst"]);
    let mut ip = get(&["ip", "ip_address", "address"]);
    let time = timestamp(&get(&["timestamp", "time", "ts"]))?;
    let proto = get(&["protocol", "proto"]).to_ascii_uppercase();
    let number = get(&["port", "dest_port", "id.resp_p", "dport"]);
    let service = get(&["service", "app_proto"]);
    if !src.is_empty() || !dst.is_empty() {
        let src = src.parse::<IpAddr>()?.to_string();
        let dst = dst.parse::<IpAddr>()?.to_string();
        for addr in [&src, &dst] {
            let a = s.assets.entry(addr.clone()).or_default();
            a.line = n;
            bounds(&mut a.first, &mut a.last, &time);
        }
        ip = dst.clone();
        let sp = get(&["src_port", "id.orig_p", "sport"]);
        if !sp.is_empty() && !number.is_empty() {
            let sport = sp.parse()?;
            let dport = number.parse()?;
            let packets = get(&["packets"]);
            let packets = if packets.is_empty() {
                0
            } else {
                packets.parse()?
            };
            s.flows.insert(
                format!("{proto} [{src}]:{sport} → [{dst}]:{dport}"),
                Flow {
                    src,
                    dst,
                    sport,
                    dport,
                    protocol: proto.clone(),
                    application: service.clone(),
                    packets,
                    ..Default::default()
                },
            );
        }
    } else if ip.is_empty() && v.get("event_type").is_some() {
        return Ok(());
    }
    let ip = ip
        .parse::<IpAddr>()
        .context("Missing or invalid IP address")?
        .to_string();
    let a = s.assets.entry(ip).or_default();
    a.line = n;
    bounds(&mut a.first, &mut a.last, &time);
    let mut hostname = get(&["hostname", "hostnames"]);
    if let Some(name) = v["hostnames"].get(0).and_then(Value::as_str) {
        hostname = name.into()
    }
    for (target, value) in [
        (&mut a.hostname, hostname),
        (&mut a.mac, get(&["mac"])),
        (&mut a.vendor, get(&["vendor"])),
        (&mut a.os, get(&["os", "operating_system"])),
        (&mut a.device, get(&["device_type"])),
        (&mut a.segment, get(&["segment", "network_segment"])),
        (&mut a.tags, get(&["tags"])),
        (&mut a.notes, get(&["notes"])),
    ] {
        if !value.is_empty() {
            *target = value
        }
    }
    if !number.is_empty() {
        let mut p = Port {
            port: number.parse()?,
            protocol: proto,
            state: state(&get(&["state"]))?,
            service,
            product: get(&["product"]),
            version: get(&["version"]),
            encryption: get(&["encryption"]),
            first: time.clone(),
            last: time,
            line: n,
            basis: "Report".into(),
            ..Default::default()
        };
        p.validate()?;
        if !src.is_empty() {
            p.state = "Observed".into();
            p.basis = "Log".into()
        }
        a.ports.insert(p.key(), p);
    }
    Ok(())
}
static ADDRESS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b(?:\d{1,3}\.){3}\d{1,3}\b").unwrap());
pub fn document(data: &[u8], suffix: &str, cancel: &AtomicBool) -> Result<Option<Snapshot>> {
    let Ok(text) = std::str::from_utf8(data) else {
        return Ok(None);
    };
    let text = text.trim_start_matches('\u{feff}').trim();
    if text.starts_with('<') && text.contains("<nmaprun") {
        return xml(text, cancel).map(Some);
    }
    let mut s = Snapshot::default();
    let first = text.lines().next().unwrap_or_default();
    if (text.starts_with('{') || text.starts_with('['))
        && (matches!(suffix, "json" | "jsonl" | "ndjson" | "eve")
            || text.contains("\"ip\"")
            || text.contains("\"src_ip\""))
    {
        s.format = "JSON".into();
        let mut count = 0;
        for v in serde_json::Deserializer::from_str(text).into_iter::<Value>() {
            let v = v.context("Malformed JSON")?;
            let list = v
                .as_array()
                .or_else(|| v.get("assets").and_then(Value::as_array))
                .map(Vec::as_slice)
                .unwrap_or_else(|| std::slice::from_ref(&v));
            for item in list {
                count += 1;
                check(cancel, count)?;
                if [
                    "ip",
                    "address",
                    "ip_address",
                    "src_ip",
                    "dest_ip",
                    "id.orig_h",
                    "src",
                ]
                .iter()
                .any(|k| item.get(k).is_some())
                {
                    if item.get("event_type").is_some() {
                        s.format = "Suricata EVE".into()
                    }
                    row(&mut s, item, count as u64)?;
                }
            }
        }
    } else if first.starts_with("#separator")
        || first.starts_with("#fields\t")
        || first.split([',', '\t']).any(|k| {
            matches!(
                k.trim_matches('"').trim(),
                "ip" | "ip_address" | "src_ip" | "address" | "id.orig_h"
            )
        })
    {
        let zeek = first.starts_with('#');
        let body = if zeek {
            text.split_once("#fields\t")
                .context("Missing Zeek fields")?
                .1
        } else {
            text
        };
        let tab = body.lines().next().is_some_and(|v| v.contains('\t'));
        s.format = if zeek {
            "Zeek"
        } else if tab {
            "TSV"
        } else {
            "CSV"
        }
        .into();
        let mut r = csv::ReaderBuilder::new()
            .delimiter(if tab { b'\t' } else { b',' })
            .comment(Some(b'#'))
            .trim(csv::Trim::All)
            .from_reader(body.as_bytes());
        let cols = r.headers()?.clone();
        ensure!(cols.len() <= 128, "Too many columns");
        for (i, rec) in r.records().enumerate() {
            check(cancel, i)?;
            let rec = rec.context("Inconsistent columns")?;
            let v = Value::Object(
                cols.iter()
                    .zip(rec.iter())
                    .map(|(k, v)| (k.into(), json!(v)))
                    .collect(),
            );
            row(&mut s, &v, i as u64 + 2)?;
        }
    } else if first.starts_with("Open ") && first[5..].parse::<std::net::SocketAddr>().is_ok() {
        s.format = "RustScan text".into();
        for (i, line) in text.lines().enumerate() {
            check(cancel, i)?;
            let addr = line
                .strip_prefix("Open ")
                .context("Invalid endpoint")?
                .parse::<std::net::SocketAddr>()?;
            row(
                &mut s,
                &json!({"ip":addr.ip(),"port":addr.port(),"protocol":"TCP","state":"open"}),
                i as u64 + 1,
            )?;
        }
    } else if first.parse::<IpAddr>().is_ok() {
        s.format = "IP list".into();
        for (i, line) in text.lines().enumerate() {
            check(cancel, i)?;
            row(&mut s, &json!({"ip":line}), i as u64 + 1)?;
        }
    } else if suffix == "log"
        || first.starts_with("<") && first.contains('>')
        || first.contains(" SRC=")
    {
        s.format = "Log".into();
        for (i, line) in text.lines().enumerate() {
            check(cancel, s.assets.len())?;
            if line.contains(" SRC=") && line.contains(" DST=") {
                let mut v = json!({});
                for pair in line.split_whitespace() {
                    if let Some((k, val)) = pair.split_once('=') {
                        v[k.to_ascii_lowercase()] = json!(val);
                    }
                }
                row(&mut s, &v, i as u64 + 1)?;
            } else {
                for ip in ADDRESS
                    .find_iter(line)
                    .filter_map(|m| m.as_str().parse::<IpAddr>().ok())
                {
                    let a = s.assets.entry(ip.to_string()).or_default();
                    a.line = i as u64 + 1;
                }
            }
        }
    } else if matches!(suffix, "json" | "pcap" | "pcapng" | "cap") {
        bail!("Invalid document signature")
    }
    Ok((!s.assets.is_empty()).then_some(s))
}
