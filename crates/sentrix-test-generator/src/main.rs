//! Offline fixtures, no capture adapter, sockets or external processes.
#![forbid(unsafe_code)]
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    io::Read,
    net::Ipv4Addr,
    path::{Path, PathBuf},
};
mod wire;
struct Config {
    hosts: usize,
    packets: usize,
    flows: usize,
    seed: u64,
    start: u64,
    end: u64,
    mix: Vec<String>,
}
fn digest(path: &Path) -> Result<String> {
    let mut f = fs::File::open(path)?;
    let mut bytes = [0; 65536];
    let mut hash = Sha256::new();
    loop {
        let n = f.read(&mut bytes)?;
        if n == 0 {
            break;
        }
        hash.update(&bytes[..n]);
    }
    Ok(format!("{:x}", hash.finalize()))
}
fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    ensure!(
        args.next().as_deref() == Some("generate"),
        "generate --preset small|medium|large|stress"
    );
    let mut opts = BTreeMap::new();
    while let Some(k) = args.next() {
        let v = args.next().context("Missing option value")?;
        if k == "--config" {
            for (name, val) in fs::read_to_string(v)?.parse::<toml::Table>()? {
                opts.insert(
                    format!("--{name}"),
                    val.as_str()
                        .map(str::to_owned)
                        .unwrap_or_else(|| val.to_string()),
                );
            }
        } else {
            opts.insert(k, v);
        }
    }
    let mut get = |k: &str, default: &str| opts.remove(k).unwrap_or_else(|| default.into());
    let preset = get("--preset", "small");
    let (h, p, f) = match preset.as_str() {
        "small" => ("10", "1000", "100"),
        "medium" => ("100", "10000", "1000"),
        "large" => ("1000", "100000", "10000"),
        "stress" => ("10000", "1000000", "100000"),
        _ => bail!("Unknown preset"),
    };
    let c = Config {
        hosts: get("--hosts", h).parse()?,
        packets: get("--packets", p).parse()?,
        flows: get("--flows", f).parse()?,
        seed: get("--seed", "42").parse()?,
        start: get("--start", "1767225600").parse()?,
        end: get("--end", "1767229200").parse()?,
        mix: get("--protocols", "DNS,HTTP,TLS,UDP,TCP")
            .split(',')
            .map(|s| s.trim().to_uppercase())
            .collect(),
    };
    ensure!(
        c.flows >= 2
            && c.flows <= 200000
            && c.flows.is_multiple_of(2)
            && c.packets >= 5 * c.flows
            && c.packets <= 2_000_000
            && c.packets.is_multiple_of(c.flows)
            && (2..=10000).contains(&c.hosts)
            && c.hosts <= c.flows / 2 + 1
            && c.flows / 2 / c.hosts < 25000,
        "Use even flows, >=5 packets/flow (integer) and 2..min(10000, flows/2 + 1) hosts"
    );
    ensure!(
        c.start < c.end
            && c.end <= u32::MAX as u64
            && c.mix
                .iter()
                .all(|p| matches!(p.as_str(), "TCP" | "UDP" | "HTTP" | "TLS" | "DNS")),
        "Invalid timestamps or protocols"
    );
    let small = preset == "small" && c.packets <= 1000 && c.hosts <= 10 && c.seed == 42;
    let dest = get("--output", if small { "." } else { &preset });
    let format = get("--format", "all");
    ensure!(
        matches!(format.as_str(), "all" | "pcap" | "pcapng" | "reports"),
        "Unknown format"
    );
    ensure!(opts.is_empty(), "Unknown options: {:?}", opts.keys());
    let base = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .unwrap()
        .join("test_example");
    fs::create_dir_all(&base)?;
    ensure!(!base.symlink_metadata()?.is_symlink(), "Linked test root");
    let base = base.canonicalize()?;
    let mut root = if small && dest == "." && format == "all" {
        base.clone()
    } else {
        base.join("performance/runs")
    };
    for part in Path::new(&dest).components() {
        match part {
            std::path::Component::Normal(n) => root.push(n),
            std::path::Component::CurDir => (),
            _ => bail!("Use a relative output directory"),
        }
    }
    for path in root.ancestors().take_while(|p| *p != base) {
        if let Ok(m) = path.symlink_metadata() {
            ensure!(!m.is_symlink(), "Linked output")
        }
    }
    fs::create_dir_all(&root)?;
    ensure!(root.canonicalize()?.starts_with(&base), "Invalid output");
    let disks = sysinfo::Disks::new_with_refreshed_list();
    let normal = base
        .to_string_lossy()
        .trim_start_matches(r"\\?\")
        .to_string();
    let disk = disks
        .list()
        .iter()
        .filter(|d| Path::new(&normal).starts_with(d.mount_point()))
        .max_by_key(|d| d.mount_point().as_os_str().len())
        .context("Cannot check free disk space")?;
    ensure!(
        disk.available_space() > c.packets as u64 * 1200 + 64 * 1024 * 1024,
        "Insufficient disk space"
    );
    let mut suite = Suite {
        root,
        files: vec![],
        seed: c.seed,
    };
    for dir in [
        "pcap",
        "pcapng",
        "wireless",
        "rustscan",
        "nmap",
        "json",
        "csv",
        "logs",
        "comparison",
        "invalid",
        "expected",
        "performance",
        "generated_reports",
        "screenshots",
    ] {
        let path = suite.root.join(dir);
        fs::create_dir_all(&path)?;
        ensure!(!path.symlink_metadata()?.is_symlink(), "Linked directory");
    }
    let mut counts = json!({});
    let mut protocols = json!({});
    for (dir, ext, items) in [
        (
            "pcap",
            "pcap",
            "normal_traffic:Mixed tcp_traffic:TCP udp_traffic:UDP dns_queries:DNS http_traffic:HTTP tls_traffic:TLS arp_traffic:ARP icmp_traffic:ICMP ipv6_traffic:IPv6 mixed_protocols:Mixed",
        ),
        (
            "pcapng",
            "pcapng",
            "normal_traffic:Mixed multiple_interfaces:Dual network_session:HTTP ipv4_ipv6:Both mixed_protocols:Mixed",
        ),
        (
            "wireless",
            "pcapng",
            "wifi_metadata:Radio channel_activity:Radio",
        ),
        ("wireless", "pcap", "wifi_beacon:WiFi radiotap_sample:Radio"),
    ] {
        if format != "all" && format != ext {
            continue;
        }
        for pair in items.split_whitespace() {
            let (name, kind) = pair.split_once(':').unwrap();
            let rel = format!("{dir}/{name}.{ext}");
            let path = suite.safe(&rel)?;
            let result = wire::capture(&path, kind, &c)?;
            counts[&rel] = result["packets"].clone();
            protocols[&rel] = result["protocols"].clone();
            suite.add(
                &rel,
                result,
                "Packet list, protocol fields and flow statistics",
            )?;
        }
    }
    suite.json("expected/packet_counts.json", counts)?;
    suite.json("expected/protocol_statistics.json", protocols)?;
    if format == "all" || format == "reports" {
        suite.reports(&c)?;
    }
    let manifest = json!({"synthetic":true,"version":env!("CARGO_PKG_VERSION"),"seed":c.seed,"preset":preset,"hosts":c.hosts,"packets":c.packets,"flows":c.flows,"start":c.start,"end":c.end,"protocols":c.mix,"files":suite.files});
    fs::write(
        suite.safe("manifest.json")?,
        serde_json::to_vec_pretty(&manifest)?,
    )?;
    println!(
        "{} files · {} hosts · {} packets · {} directional flows · {}",
        suite.files.len(),
        c.hosts,
        c.packets,
        c.flows,
        suite.root.display()
    );
    Ok(())
}
struct Suite {
    root: PathBuf,
    files: Vec<Value>,
    seed: u64,
}
impl Suite {
    fn safe(&self, name: &str) -> Result<PathBuf> {
        let path = self.root.join(name);
        if let Ok(m) = path.symlink_metadata() {
            ensure!(m.is_file(), "Refusing a link or special file");
        }
        Ok(path)
    }
    fn add(&mut self, name: &str, expected: Value, purpose: &str) -> Result<()> {
        let path = self.safe(name)?;
        self.files.push(json!({"file":name,"type":path.extension().unwrap().to_string_lossy(),"description":name.split('/').next().unwrap().to_owned()+" · "+path.file_stem().unwrap().to_string_lossy().as_ref(),"size":path.metadata()?.len(),"sha256":digest(&path)?,"seed":self.seed,"generator_version":env!("CARGO_PKG_VERSION"),"expected":expected,"purpose":purpose,"synthetic":true}));
        Ok(())
    }
    fn put(
        &mut self,
        name: &str,
        data: impl AsRef<[u8]>,
        expected: Value,
        purpose: &str,
    ) -> Result<()> {
        fs::write(self.safe(name)?, data)?;
        self.add(name, expected, purpose)
    }
    fn json(&mut self, name: &str, v: Value) -> Result<()> {
        self.put(
            name,
            serde_json::to_vec_pretty(&v)?,
            json!({"valid_json":true}),
            "Independent reference data",
        )
    }
    fn reports(&mut self, c: &Config) -> Result<()> {
        let mut assets = vec![];
        let mut csv = String::from("ip,hostname,notes\n");
        for i in 0..c.hosts {
            let ip = Ipv4Addr::from(wire::ip(i)).to_string();
            let hostname = format!("node-{i}.test");
            assets.push(json!({"ip":ip,"hostname":hostname}));
            csv += &format!("{ip},{hostname},\"Thiết bị, \"\"mẫu\"\"\"\n");
        }
        self.put(
            "json/assets.json",
            serde_json::to_vec_pretty(&assets)?,
            json!({"assets":c.hosts}),
            "Inventory",
        )?;
        self.json("expected/asset_inventory.json", json!(assets))?;
        self.put(
            "csv/assets.csv",
            csv,
            json!({"assets":c.hosts}),
            "Unicode and quotes",
        )?;
        for (file, s, expected) in [
            (
                "json/services.json",
                r#"[{"ip":"10.42.0.1","protocol":"tcp","port":443,"service":"https","encryption":"TLS"}]"#,
                json!({"assets":1,"services":1}),
            ),
            (
                "json/network_flows.json",
                r#"[{"src_ip":"10.42.0.1","src_port":40000,"dest_ip":"10.42.0.2","dest_port":443,"proto":"TCP","packets":5}]"#,
                json!({"assets":2,"flows":1}),
            ),
            (
                "json/findings.json",
                r#"[{"ip":"10.42.0.1","finding":"Review approved services"}]"#,
                json!({"assets":1,"findings":1}),
            ),
            (
                "json/eve.json",
                r#"{"timestamp":"2026-01-01T00:00:00Z","event_type":"alert","src_ip":"10.42.0.1","dest_ip":"10.42.0.2","dest_port":443,"src_port":40000,"proto":"TCP","app_proto":"tls","alert":{"signature":"Synthetic policy review","severity":3}}
{"event_type":"dns","src_ip":"10.42.0.1","dest_ip":"10.42.0.2","dest_port":53,"proto":"UDP","app_proto":"dns"}"#,
                json!({"assets":2,"services":2}),
            ),
            (
                "csv/ports.csv",
                "ip,port,protocol,state\n10.42.0.1,443,tcp,open\n10.42.0.1,53,udp,open|filtered\n",
                json!({"ports":2}),
            ),
            (
                "csv/services.csv",
                "ip,port,protocol,service\n10.42.0.1,443,tcp,https\n",
                json!({"services":1}),
            ),
            (
                "csv/network_flows.csv",
                "src_ip,dest_ip,src_port,dest_port,proto,packets\n10.42.0.1,10.42.0.2,40000,443,TCP,5\n",
                json!({"flows":1}),
            ),
            (
                "csv/devices.tsv",
                "ip\thostname\n10.42.0.1\tnode-0.test\n",
                json!({"assets":1}),
            ),
            (
                "logs/conn.log",
                "#separator \\x09\n#fields\tts\tid.orig_h\tid.orig_p\tid.resp_h\tid.resp_p\tproto\tservice\n1767225600.1\t10.42.0.1\t40000\t10.42.0.2\t443\ttcp\tssl\n",
                json!({"flows":1}),
            ),
            (
                "rustscan/sample_report.txt",
                "Open 10.42.0.1:443\n",
                json!({"ports":1}),
            ),
            (
                "logs/danh sách thiết bị.txt",
                "10.42.0.1\n2001:db8::2\n",
                json!({"assets":2}),
            ),
            (
                "logs/syslog.log",
                "Jan  1 00:00:01 node-0 system: peer=10.42.0.1 online",
                json!({"assets":1}),
            ),
            (
                "logs/authentication.log",
                "Jan  1 00:00:02 node-0 sshd: Accepted publickey for lab from 10.42.0.1 port 40000 ssh2",
                json!({"assets":1}),
            ),
            (
                "logs/firewall.log",
                "Jan  1 00:00:03 fw ACCEPT SRC=10.42.0.1 DST=10.42.0.2 PROTO=TCP SPT=40000 DPT=443",
                json!({"assets":2}),
            ),
            (
                "logs/nginx_access.log",
                "10.42.0.1 - - [01/Jan/2026:00:00:01 +0000] \"GET / HTTP/1.1\" 200 2",
                json!({"assets":1}),
            ),
            (
                "logs/dns.log",
                "Jan  1 00:00:05 dns query example.test from 10.42.0.1",
                json!({"assets":1}),
            ),
            (
                "logs/application.log",
                "2026-01-01T00:00:00Z INFO node=10.42.0.1 ready",
                json!({"assets":1}),
            ),
        ] {
            self.put(file, s, expected, "Passive import and provenance")?;
        }
        for (name, n) in [
            ("rustscan/single_host", 1),
            ("rustscan/multiple_hosts", 3),
            ("rustscan/empty_result", 0),
            ("nmap/single_host", 1),
            ("nmap/multiple_hosts", 3),
            ("nmap/services", 2),
            ("nmap/ipv6_hosts", 2),
            ("nmap/empty_result", 0),
            ("comparison/baseline", 2),
            ("comparison/snapshot_01", 3),
            ("comparison/snapshot_02", 1),
            ("comparison/snapshot_03", 1),
        ] {
            let rust = name.starts_with("rustscan");
            let scanner = if rust { "rustscan" } else { "nmap" };
            let stage = if name.starts_with("comparison/snapshot") {
                name.chars().last().unwrap().to_digit(10).unwrap()
            } else {
                0
            };
            let ts = c.start + stage as u64 * 86400 + u64::from(name == "nmap/services") * 60;
            let mut xml = format!(
                "<?xml version=\"1.0\"?>\n<nmaprun scanner=\"{scanner}\" start=\"{ts}\">\n<scaninfo protocol=\"tcp\" services=\"443\"/>\n"
            );
            for i in 0..n {
                let (addr, ty) = if name.contains("ipv6") {
                    (format!("2001:db8::{}", i + 1), "ipv6")
                } else {
                    (Ipv4Addr::from(wire::ip(i)).to_string(), "ipv4")
                };
                let host = if stage >= 2 {
                    "edge".to_string()
                } else {
                    format!("node-{i}")
                };
                let state = if stage == 3 { "closed" } else { "open" };
                let ver = if stage > 0 && i == 0 { "2.0" } else { "1.0" };
                let svc = if rust || stage == 3 {
                    String::new()
                } else {
                    format!(
                        r#"<service name="http" product="Example" version="{ver}" method="probed" tunnel="ssl"/>"#
                    )
                };
                xml += &format!(
                    r#"<host starttime="{ts}" endtime="{ts}"><status state="up"/><address addr="{addr}" addrtype="{ty}"/><hostnames><hostname name="{host}.test"/></hostnames><ports><port protocol="tcp" portid="443"><state state="{state}"/>{svc}</port></ports></host>
"#
                );
            }
            xml += &format!(
                r#"<runstats><finished time="{ts}" exit="success"/><hosts up="{n}" down="0" total="{n}"/></runstats></nmaprun>"#
            );
            self.put(
                &format!("{name}.xml"),
                xml,
                json!({"assets":n,"ports":n,"services":if rust||stage==3{0}else{n}}),
                "Report and snapshot comparison",
            )?;
        }
        self.json("expected/service_inventory.json",json!({"file":"nmap/services.xml","service":"http","product":"Example","version":"1.0","encryption":"ssl","port":443,"endpoints":2}))?;
        let changes = json!([
            ["baseline", "snapshot_01", "Version", "1.0", "2.0"],
            [
                "snapshot_01",
                "snapshot_02",
                "Hostname",
                "node-0.test",
                "edge.test"
            ],
            ["snapshot_02", "snapshot_03", "State", "Open", "Closed"]
        ]);
        self.json("comparison/expected_changes.json", changes.clone())?;
        self.json("expected/comparison_results.json", changes)?;
        let mut invalid = json!({});
        for (name, data) in [
            ("empty.pcap", &b""[..]),
            ("truncated.pcap", b"\xd4\xc3\xb2\xa1\x02\x00"),
            ("invalid.pcapng", b"\x0a\x0d\x0d\x0a\x03\0\0\0"),
            ("malformed.xml", b"<nmaprun><host>"),
            ("malformed.json", b"{\"ip\":"),
            ("malformed.csv", b"ip,port,protocol\n10.42.0.1,443\n"),
            ("unsupported.bin", b"\0\xff\x01"),
            (
                "timestamp.json",
                br#"{"ip":"10.42.0.1","timestamp":"invalid"}"#,
            ),
            ("missing.csv", b"ip,hostname\n,node\n"),
            ("protocol.csv", b"ip,protocol,port\n10.42.0.1,other,44\n"),
        ] {
            invalid[name] = json!("reject");
            self.put(
                &format!("invalid/{name}"),
                data,
                json!({"reject":true}),
                "Atomic rejection",
            )?;
        }
        self.put(
            "invalid/duplicate.csv",
            "ip,hostname\n10.42.0.1,lab\n10.42.0.1,lab\n",
            json!({"assets":1}),
            "Deduplication",
        )?;
        self.put(
            "invalid/wrong extension.bin",
            "ip,hostname\n10.42.0.1,lab\n",
            json!({"assets":1}),
            "Content detection",
        )?;
        self.json("expected/validation_results.json", invalid)?;
        Ok(())
    }
}
