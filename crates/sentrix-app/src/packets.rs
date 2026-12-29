//! A table snapshot is shared by Arc. The UI only reads visible cells.
//! The original file is reopened on demand and each selected frame is verified.
use super::*;
use sentrix_network::frame::{Header, decode, mac};
use sentrix_network::{EvidenceField, FrameLink};
use sha2::{Digest, Sha256};
use std::{
    cmp::Ordering as Cmp,
    collections::{BTreeMap, HashMap},
    io::{Read, Seek, SeekFrom},
    net::IpAddr,
};
use tokio::task::spawn_blocking;
#[derive(Default)]
pub struct Frame {
    pub h: Header,
    pub no: u32,
    pub len: u32,
    cap: u32,
    pos: u64,
    ts: Option<i128>,
    link: u16,
    digest: [u8; 32],
}
impl Frame {
    fn status(&self) -> &'static str {
        if self.cap < self.len {
            "Truncated"
        } else if self.h.protocol == "Unknown" {
            "Undecoded"
        } else if self.h.protocol == "HTTP" {
            "Cleartext"
        } else {
            "Decoded"
        }
    }
    fn compare(&self, b: &Self, col: usize) -> Cmp {
        let (x, y) = (&self.h, &b.h);
        match col {
            1 => self.ts.cmp(&b.ts),
            2 => x.src.cmp(&y.src),
            3 => x.dst.cmp(&y.dst),
            4 => x.protocol.cmp(y.protocol),
            5 => self.len.cmp(&b.len),
            6 => x.sport.cmp(&y.sport),
            7 => x.dport.cmp(&y.dport),
            8 => x.ttl.cmp(&y.ttl),
            9 => x.flags.cmp(&y.flags),
            10 => x.info().cmp(&y.info()),
            11 => self.status().cmp(b.status()),
            _ => self.no.cmp(&b.no),
        }
    }
}
#[derive(Default)]
pub struct Capture {
    path: PathBuf,
    pub id: String,
    frames: Vec<Frame>,
}
pub struct Indexed {
    pub record: Record,
    pub text: String,
    pub capture: Option<Capture>,
    pub snapshot: Option<sentrix_core::exposure::Snapshot>,
    pub path: PathBuf,
}
pub fn index(
    path: PathBuf,
    stop: &AtomicBool,
    rules: &sentrix_analysis::RuleSet,
) -> Result<(Record, String, Option<Capture>)> {
    let v = index_full(path, stop, rules)?;
    Ok((v.record, v.text, v.capture))
}
pub fn index_full(
    path: PathBuf,
    stop: &AtomicBool,
    rules: &sentrix_analysis::RuleSet,
) -> Result<Indexed> {
    let mut frames = vec![];
    let (r, text, snapshot) =
        ingest::inspect_decoded(&path, stop, rules, |pos, link, ts, len, b, h| {
            frames.push(Frame {
                no: frames.len() as u32 + 1,
                h,
                pos,
                link,
                ts,
                len,
                cap: b.len() as u32,
                digest: Sha256::digest(b).into(),
            });
        })?;
    let capture = matches!(r.category.as_str(), "Network" | "Wireless").then(|| Capture {
        path: path.clone(),
        id: r.id.clone(),
        frames,
    });
    Ok(Indexed {
        record: r,
        text,
        capture,
        snapshot,
        path,
    })
}
#[derive(Default, Clone)]
pub struct Table {
    capture: Arc<Capture>,
    order: Arc<Vec<usize>>,
    mode: u8,
    trace: Option<EvidenceField>,
}
thread_local! {static CURRENT:std::cell::RefCell<Table>=Default::default();}
pub fn publish(table: Table) {
    // The GUI may own the last reference when closing a large capture.
    let old = CURRENT.replace(table);
    if old.capture.frames.len() >= 100_000 && Arc::strong_count(&old.capture) == 1 {
        std::thread::spawn(move || drop(old));
    }
}
pub fn cell(row: i32, col: i32) -> String {
    CURRENT.with_borrow(|t| t.cell(row as usize, col))
}
fn fmt_time(ts: Option<i128>) -> String {
    ts.and_then(|v| time::OffsetDateTime::from_unix_timestamp_nanos(v).ok())
        .map(|t| {
            format!(
                "{} {:02}:{:02}:{:02}.{:06}",
                t.date(),
                t.hour(),
                t.minute(),
                t.second(),
                t.microsecond()
            )
        })
        .unwrap_or_default()
}
impl Table {
    fn get(&self, row: usize) -> Option<&Frame> {
        self.capture.frames.get(*self.order.get(row)?)
    }
    fn cell(&self, row: usize, col: i32) -> String {
        let Some(f) = self.get(row) else {
            return String::new();
        };
        let h = &f.h;
        match col {
            0 => f.no.to_string(),
            1 if self.mode == 1 => fmt_time(f.ts),
            1 => {
                let i = if self.mode == 2 {
                    (f.no as usize).saturating_sub(2)
                } else {
                    0
                };
                let zero = self.capture.frames[i].ts;
                f.ts.zip(zero)
                    .map(|(a, b)| format!("{:.6}", (a - b) as f64 / 1e9))
                    .unwrap_or_default()
            }
            2 => h
                .src
                .map(|s| s.to_string())
                .or_else(|| h.mac.map(|m| mac(&m)))
                .unwrap_or_default(),
            3 => h
                .dst
                .map(|s| s.to_string())
                .or_else(|| h.dest_mac.map(|m| mac(&m)))
                .unwrap_or_default(),
            4 => h.protocol.into(),
            5 => f.len.to_string(),
            6 | 7 if !h.transport.is_empty() => {
                if col == 6 { h.sport } else { h.dport }.to_string()
            }
            8 => h.ttl.map(|v| v.to_string()).unwrap_or_default(),
            9 => h.flags_text(),
            10 => h.info(),
            11 => f.status().into(),
            _ => String::new(),
        }
    }
    fn row(&self, row: usize) -> String {
        (0..12)
            .map(|c| self.cell(row, c))
            .collect::<Vec<_>>()
            .join("\t")
    }
}
#[derive(Deserialize, Default)]
#[serde(default)]
struct Query {
    expr: String,
    sort: Vec<(usize, bool)>,
    mode: u8,
    follow: u32,
    bookmarks: Vec<u32>,
    marked: bool,
}
fn query(cap: Arc<Capture>, q: Query, cancel: &AtomicBool) -> Result<Table> {
    let filter = filter::parse(&q.expr).map_err(anyhow::Error::msg)?;
    ensure!(q.sort.len() <= 12, "Sort limit");
    let mut order = Vec::with_capacity(cap.frames.len());
    let bookmarks: std::collections::HashSet<_> = q.bookmarks.into_iter().collect();
    for (i, f) in cap.frames.iter().enumerate() {
        if i % 8192 == 0 {
            ensure!(!cancel.load(Ordering::Relaxed), "Cancelled")
        }
        if (!q.marked || bookmarks.contains(&f.no)) && filter.test(f) {
            order.push(i);
        }
    }
    if !q.sort.is_empty() {
        order.sort_unstable_by(|&a, &b| {
            for &(c, desc) in &q.sort {
                let cmp = cap.frames[a].compare(&cap.frames[b], c);
                if !cmp.is_eq() {
                    return if desc { cmp.reverse() } else { cmp };
                }
            }
            a.cmp(&b)
        });
    }
    ensure!(!cancel.load(Ordering::Relaxed), "Cancelled");
    Ok(Table {
        capture: cap,
        order: Arc::new(order),
        mode: q.mode,
        trace: None,
    })
}

/// Legacy records used a fixed English evidence prefix instead of structured links.
/// Keep the fallback confined to that format, never infer offsets from display text.
pub fn frame_link(f: &sentrix_core::Finding) -> Option<FrameLink> {
    if let Some(link) = f.frame {
        return Some(link);
    }
    let field = match f.title.as_str() {
        "Authorization header in cleartext HTTP" => EvidenceField::HttpAuthorization,
        "Cleartext HTTP observed" => EvidenceField::HttpStart,
        "ARP address mapping changed" => EvidenceField::ArpSender,
        "Open Wi-Fi advertised" | "Possible rogue AP / evil twin — verify inventory" => {
            EvidenceField::WifiPrivacy
        }
        "Possible Wi-Fi deauthentication flood" => EvidenceField::WifiControl,
        _ => EvidenceField::Unknown,
    };
    let prefix = f.evidence.split(" · ").next()?;
    let (number, previous) = if field == EvidenceField::WifiControl {
        let (_, tail) = f.evidence.rsplit_once(" · first #")?;
        let (first, last) = tail.split_once(" · threshold #")?;
        (last.parse().ok()?, Some(first.parse().ok()?))
    } else if let Some(pair) = prefix.strip_prefix("Packets #") {
        let (first, last) = pair.split_once(" and #")?;
        (last.parse().ok()?, Some(first.parse().ok()?))
    } else {
        let value = prefix
            .strip_prefix("Packet #")
            .or_else(|| prefix.strip_prefix("Frame #"))?;
        (value.parse().ok()?, None)
    };
    Some(FrameLink {
        number,
        previous,
        field,
    })
}

impl Table {
    fn evidence(&self, link: FrameLink) -> Result<Self> {
        let mut order = Vec::with_capacity(2);
        for n in link.previous.into_iter().chain([link.number]) {
            ensure!(
                n > 0 && n <= self.capture.frames.len() as u64,
                "Evidence frame outside capture"
            );
            order.push(n as usize - 1);
        }
        ensure!(
            link.previous.is_none_or(|p| p < link.number),
            "Invalid evidence sequence"
        );
        Ok(Self {
            capture: self.capture.clone(),
            order: Arc::new(order),
            mode: self.mode,
            trace: Some(link.field),
        })
    }
}
#[derive(Default)]
struct Host {
    bytes: u64,
    n: u64,
    first: Option<i128>,
    last: Option<i128>,
    protocols: std::collections::BTreeSet<&'static str>,
    mac: Option<[u8; 6]>,
}
fn stats(t: &Table) -> Value {
    let mut protocols = BTreeMap::new();
    let mut hosts = HashMap::<IpAddr, Host>::new();
    let mut edges = HashMap::new();
    let mut domains = HashMap::new();
    let mut channels = BTreeMap::new();
    let mut bytes = 0u64;
    let (mut start, mut end) = (None, None);
    for &i in t.order.iter() {
        let f = &t.capture.frames[i];
        let h = &f.h;
        bytes += f.len as u64;
        *protocols.entry(h.protocol).or_insert(0u64) += 1;
        if let Some(ts) = f.ts {
            start = Some(start.map_or(ts, |s: i128| s.min(ts)));
            end = Some(end.map_or(ts, |e: i128| e.max(ts)));
        }
        if let Some(channel) = h.channel {
            *channels.entry(channel).or_insert(0u64) += 1;
        }
        if let Some(q) = &h.query
            && h.dns_request
            && (domains.len() < 4096 || domains.contains_key(q))
        {
            *domains.entry(q).or_insert(0u64) += 1;
        }
        if let (Some(a), Some(b)) = (h.src, h.dst) {
            for (ip, m) in [(a, h.mac), (b, h.dest_mac)] {
                if hosts.len() >= 8192 && !hosts.contains_key(&ip) {
                    continue;
                }
                let host = hosts.entry(ip).or_default();
                host.n += 1;
                host.bytes += f.len as u64;
                host.mac = host.mac.or(m);
                host.protocols.insert(h.protocol);
                if let Some(ts) = f.ts {
                    host.first = Some(host.first.map_or(ts, |s| s.min(ts)));
                    host.last = Some(host.last.map_or(ts, |s| s.max(ts)))
                }
                if a == b {
                    break;
                }
            }
            let key = (a, b);
            if edges.len() < 16384 || edges.contains_key(&key) {
                let e = edges.entry(key).or_insert((0u64, 0u64));
                e.0 += 1;
                e.1 += f.len as u64;
            }
        }
    }
    let mut nodes: Vec<_> = hosts.into_iter().collect();
    nodes.sort_by_key(|(ip, h)| (std::cmp::Reverse(h.n), *ip));
    nodes.truncate(48);
    let mut links: Vec<_> = edges.into_iter().collect();
    links.sort_by_key(|(k, v)| (std::cmp::Reverse(v.0), *k));
    links.truncate(128);
    let mut dns: Vec<_> = domains.into_iter().collect();
    dns.sort_by_key(|(n, c)| (std::cmp::Reverse(*c), *n));
    dns.truncate(80);
    let mut rate = vec![0u64; 90];
    let mut volume = rate.clone();
    let mut tcp = rate.clone();
    let mut alerts = rate.clone();
    let span = end.unwrap_or(0) - start.unwrap_or(0);
    for &i in t.order.iter() {
        let f = &t.capture.frames[i];
        if let Some(ts) = f.ts {
            let k = ((ts - start.unwrap()) * 90 / (span + 1)) as usize;
            rate[k] += 1;
            volume[k] += f.len as u64;
            tcp[k] += u64::from(f.h.transport == "TCP");
            alerts[k] += u64::from(f.status() != "Decoded");
        }
    }
    json!({"channels":channels,"protocols":protocols,"bytes":bytes,"dns":dns,"links":links,"rate":rate,"volume":volume,"tcp":tcp,"alerts":alerts,"seconds":span as f64/1e9,
        "start":fmt_time(start),"end":fmt_time(end),"nodes":nodes.into_iter().map(|(ip,h)|json!({"ip":ip,"mac":h.mac.map(|m|mac(&m)),"packets":h.n,"bytes":h.bytes,"protocols":h.protocols,"first":fmt_time(h.first),"last":fmt_time(h.last)})).collect::<Vec<_>>()})
}
fn inspect(t: Table, row: usize) -> Result<Value> {
    let f = t.get(row).context("Select a frame")?;
    ensure!(
        t.capture.path.symlink_metadata()?.is_file(),
        "Invalid source"
    );
    let mut file = std::fs::File::open(&t.capture.path)?;
    file.seek(SeekFrom::Start(f.pos))?;
    let mut b = vec![0; f.cap as usize];
    file.read_exact(&mut b)?;
    ensure!(
        Sha256::digest(&b)[..] == f.digest,
        "Capture changed. Reimport the file."
    );
    let mut fields = vec![];
    decode(f.link, &b, Some(&mut fields));
    let http = fields
        .iter()
        .find(|x| x.layer && x.name == "HTTP")
        .map(|x| traffic::http(&b[x.start..x.start + x.len]));
    let mut layers = Vec::<Value>::new();
    for mut field in fields {
        if field.name == "Start line" {
            field.value = traffic::mask(&field.value);
        }
        let value = if field.layer {
            format!("{}   ·   {} B", field.name, field.len)
        } else {
            format!("{}:  {}", field.name, field.value)
        };
        let description = match field.name {
            "Source" | "Sender" => "Origin address in this protocol header",
            "Destination" | "Target" => "Destination address in this protocol header",
            "Time to live" => "Remaining IPv4 hop limit",
            "Sequence number" => "TCP sequence position, as captured",
            "Acknowledgment" => "Next expected TCP sequence number when ACK is set",
            "Checksum" => "Integrity field as captured, not verified",
            "Source port" => "Transport port of the sender",
            "Destination port" => "Transport port of the receiver",
            "Question name" => "Uncompressed DNS question labels",
            "Transaction ID" => "Identifier used to associate a DNS response with a request",
            "Window" => "Advertised TCP receive window before scaling",
            "Start line" => "HTTP request or response start line",
            _ => field.name,
        };
        let mut info = json!({"description":description,"title":value,"start":field.start,"len":field.len,"name":field.name,"value":field.value});
        if field.layer {
            info["fields"] = json!([]);
            layers.push(info)
        } else if let Some(layer) = layers.last_mut() {
            layer["fields"].as_array_mut().unwrap().push(info)
        }
    }
    let mut hex = String::with_capacity(2 * b.len());
    use std::fmt::Write;
    for byte in &b {
        let _ = write!(hex, "{byte:02X}");
    }
    let trace = t.trace.and_then(EvidenceField::name);
    Ok(
        json!({"selection":{"traceField":trace,"http":http,"time":fmt_time(f.ts),"row":row,"no":f.no,"hex":hex,"layers":layers,"summary":t.row(row),"status":f.status(),"transport":f.h.transport,"protocol":f.h.protocol,"src":t.cell(row,2),"dst":t.cell(row,3),"bytes":f.len}}),
    )
}
#[derive(Default)]
pub struct Workspace {
    table: Table,
}
impl Workspace {
    pub fn trace(&mut self, link: FrameLink, ui: &Ui) -> Result<()> {
        let table = self.table.evidence(link)?;
        let cap = &table.capture;
        let data = json!({
            "table": table.order.len(), "frames": cap.frames.len(),
            "filename": cap.path.file_name().unwrap_or_default().to_string_lossy(),
            "stats": stats(&table), "focusRow": table.order.len() - 1,
            "fresh": false, "trace": link
        });
        self.table = table.clone();
        let _ = ui.tx.send(Event::Table(table, data));
        Ok(())
    }
    pub fn document(&self) -> Option<&String> {
        Some(&self.table.capture.id)
    }
    pub fn clear(&mut self, ui: &Ui) {
        self.table = Default::default();
        let _ = ui.tx.send(Event::Table(
            self.table.clone(),
            json!({"table":0,"frames":0,"filename":"","stats":{},"fresh":true}),
        ));
    }
    pub async fn load(&mut self, cap: Capture, ui: &Ui, stop: &Arc<AtomicBool>) -> Result<()> {
        self.change(Arc::new(cap), Query::default(), ui, stop, true)
            .await
    }
    async fn change(
        &mut self,
        cap: Arc<Capture>,
        q: Query,
        ui: &Ui,
        stop: &Arc<AtomicBool>,
        fresh: bool,
    ) -> Result<()> {
        let stop = stop.clone();
        let follow = q.follow;
        let (table,data)=spawn_blocking(move||->Result<_>{
            let t=query(cap,q,&stop)?;
            let summary=stats(&t);
            ensure!(!stop.load(Ordering::Relaxed),"Cancelled");
            let row=if follow>0{t.order.iter().position(|i|*i+1==follow as usize).unwrap_or(0)}else{0};
            let data=json!({"table":t.order.len(),"frames":t.capture.frames.len(),"filename":t.capture.path.file_name().unwrap_or_default().to_string_lossy(),"stats":summary,"focusRow":row,"fresh":fresh});
            Ok((t,data))
        }).await??;
        self.table = table.clone();
        let _ = ui.tx.send(Event::Table(table, data));
        Ok(())
    }
    pub async fn handle(&mut self, c: &Command, ui: &Ui, stop: &Arc<AtomicBool>) -> Result<()> {
        match c.op.as_str() {
            "close-capture" => self.clear(ui),
            "filter-packets" => {
                self.change(
                    self.table.capture.clone(),
                    serde_json::from_str(&c.arg)?,
                    ui,
                    stop,
                    false,
                )
                .await?
            }
            "packet" => {
                let row = c.arg.parse()?;
                let table = self.table.clone();
                let v = spawn_blocking(move || inspect(table, row)).await??;
                let _ = ui.tx.send(Event::Patch(v));
            }
            "packet-export" | "packet-copy" => {
                let table = self.table.clone();
                let ranges: Vec<(usize, usize)> = serde_json::from_str(&c.arg)?;
                let copy = c.op == "packet-copy";
                let cancel = stop.clone();
                let text=spawn_blocking(move||->Result<String>{
                    let mut out=String::new();
                    if !copy {out.push_str("No.\tTime\tSource\tDestination\tProtocol\tLength\tSource port\tDestination port\tTTL\tTCP flags\tInfo\tAnalysis\n");}
                    for (a,b) in ranges{
                        ensure!(a<=b&&b<table.order.len(),"Selection changed");
                        for r in a..=b{
                            ensure!(!cancel.load(Ordering::Relaxed),"Cancelled");
                            ensure!(out.len()<if copy{8<<20}else{256<<20},"Selection too large");
                            out.push_str(&table.row(r));out.push('\n');
                        }
                    }Ok(out)
                }).await??;
                if copy {
                    let _ = ui.tx.send(Event::Patch(json!({"clipboard":text})));
                } else if controller::save_as("packets.tsv".into(), text.into_bytes()).await? {
                    update(ui, |u| u.set_notice("Saved".into()));
                }
            }
            _ => anyhow::bail!("Unknown packet action"),
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[tokio::test]
    async fn evidence_survives_reopen_and_selects_verified_arp_pair() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("arp.pcap");
        let mut file = std::fs::File::create(&path)?;
        for n in [0xa1b2c3d4_u32, 0x00040002, 0, 0, 65535, 1] {
            file.write_all(&n.to_le_bytes())?;
        }
        for mac in [1, 2] {
            for n in [1_u32, 0, 42, 42] {
                file.write_all(&n.to_le_bytes())?;
            }
            file.write_all(&[0; 12])?;
            file.write_all(&[8, 6, 0, 1, 8, 0, 6, 4, 0, 2])?;
            file.write_all(&[mac; 6])?;
            file.write_all(&[192, 0, 2, 1, 0, 0, 0, 0, 0, 0, 192, 0, 2, 2])?;
        }
        drop(file);
        let stop = AtomicBool::new(false);
        let (record, body, cap) = index(path, &stop, &Default::default())?;
        let workspace = id();
        let db = Store::open(dir.path(), &workspace).await?;
        db.save(&record, &body, &stop).await?;
        drop(db);
        let db = Store::open(dir.path(), &workspace).await?;
        let records = db.records().await?;
        let f = &records[0].findings[0];
        let link = f.frame.context("No stored ARP link")?;
        assert_eq!(
            link,
            FrameLink {
                number: 2,
                previous: Some(1),
                field: EvidenceField::ArpSender
            }
        );
        let mut old = serde_json::to_value(f)?;
        old.as_object_mut().unwrap().remove("frame");
        let mut legacy: sentrix_core::Finding = serde_json::from_value(old)?;
        assert_eq!(frame_link(&legacy), Some(link));
        legacy.evidence = "No source #99".into();
        assert!(frame_link(&legacy).is_none());
        let table = Table {
            capture: Arc::new(cap.unwrap()),
            ..Default::default()
        };
        for bad in [0, 1, 3, u64::MAX] {
            assert!(
                table
                    .evidence(FrameLink {
                        number: bad,
                        ..link
                    })
                    .is_err()
            );
        }
        let pair = table.evidence(link)?;
        assert_eq!(*pair.order, [0, 1]);
        for row in 0..2 {
            let data = inspect(pair.clone(), row)?;
            let selected = &data["selection"];
            assert_eq!(selected["no"], row + 1);
            assert_eq!(selected["traceField"], "Sender hardware");
            let field = &selected["layers"][2]["fields"][1];
            assert_eq!(field["name"], selected["traceField"]);
            assert_eq!(field["start"], 22);
            assert_eq!(field["len"], 6);
        }
        Ok(())
    }
    #[test]
    fn index_and_reverify() -> Result<()> {
        let mut file = tempfile::Builder::new().suffix(".pcap").tempfile()?;
        let bytes = "D4C3B2A1020004000000000000000000FFFF00000100000001000000000000002A0000002A00000000112233445566778899AABB08004500001C0001000040110000C0000201C000020204D2003500080000";
        let raw = (0..bytes.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&bytes[i..i + 2], 16).unwrap())
            .collect::<Vec<_>>();
        file.write_all(&raw)?;
        let stop = AtomicBool::new(false);
        let (_, _, cap) = index(file.path().into(), &stop, &Default::default())?;
        let t = query(Arc::new(cap.unwrap()), Query::default(), &stop)?;
        assert_eq!(t.cell(0, 2), "192.0.2.1");
        assert_eq!(t.cell(0, 7), "53");
        let v = inspect(t.clone(), 0)?;
        assert_eq!(v["selection"]["layers"][3]["fields"][1]["start"], 36);
        assert_eq!(v["selection"]["hex"], bytes[80..]);
        file.seek(SeekFrom::Start(40))?;
        file.write_all(&[255])?;
        assert!(inspect(t, 0).is_err());
        Ok(())
    }
    #[test]
    #[ignore = "release benchmark using local synthetic PCAP fixtures"]
    fn bench_packets() -> Result<()> {
        use std::time::Instant;
        use sysinfo::{ProcessesToUpdate, System};
        let pid = sysinfo::get_current_pid().unwrap();
        let mut system = System::new();
        let mut sample = || {
            system.refresh_processes(ProcessesToUpdate::Some(&[pid]), true);
            let p = system.process(pid).unwrap();
            (p.memory() / 1048576, p.accumulated_cpu_time())
        };
        for n in [10000, 100000, 500000, 1000000] {
            let path = PathBuf::from(std::env::var("SENTRIX_BENCH_DIR")?)
                .join(n.to_string())
                .join("session.pcap");
            let stop = AtomicBool::new(false);
            let (_, cpu) = sample();
            let a = Instant::now();
            let (_, _, cap) = index(path, &stop, &Default::default())?;
            let cap = Arc::new(cap.unwrap());
            assert_eq!(cap.frames.len(), n);
            let t = query(cap.clone(), Default::default(), &stop)?;
            let b = Instant::now();
            let summary = stats(&t);
            assert!(summary["bytes"].as_u64().unwrap() > 0);
            let c = Instant::now();
            let filtered = query(
                cap.clone(),
                Query {
                    expr: "tcp && tcp.port == 443".into(),
                    ..Default::default()
                },
                &stop,
            )?;
            assert!(!filtered.order.is_empty());
            let d = Instant::now();
            let sorted = query(
                cap,
                Query {
                    sort: vec![(5, true), (2, false)],
                    ..Default::default()
                },
                &stop,
            )?;
            assert!(sorted.get(0).unwrap().len >= sorted.get(n - 1).unwrap().len);
            let e = Instant::now();
            for r in 0..40 {
                for col in 0..12 {
                    std::hint::black_box(sorted.cell(r, col));
                }
            }
            let draw = e.elapsed();
            let (rss, total_cpu) = sample();
            println!(
                "rows={n} load_ms={} stats_ms={} filter_ms={} sort_ms={} rss_mib={rss} cpu_ms={} viewport_480_cells_us={}",
                (b - a).as_millis(),
                (c - b).as_millis(),
                (d - c).as_millis(),
                (e - d).as_millis(),
                total_cpu - cpu,
                draw.as_micros()
            );
        }
        Ok(())
    }
}
