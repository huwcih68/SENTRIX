//! Native desktop exposure queries. Only a page of observations crosses the Qt bridge.
use super::*;
use sentrix_core::exposure::{Snapshot, compare};
use sentrix_network::{EvidenceField, FrameLink};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

pub fn examples() -> Option<PathBuf> {
    let p = std::env::current_dir().ok()?.join("test_example");
    (p.join("manifest.json").is_file() && p.join("pcap/normal_traffic.pcap").is_file()).then_some(p)
}
pub fn sample_hashes() -> BTreeSet<String> {
    let Some(path) = examples().map(|p| p.join("manifest.json")) else {
        return BTreeSet::new();
    };
    if !path.metadata().is_ok_and(|m| m.len() < 2_000_000) {
        return BTreeSet::new();
    }
    let data = std::fs::read(path).unwrap_or_default();
    let parsed = serde_json::from_slice::<Value>(&data).unwrap_or_default();
    parsed["files"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|v| v["sha256"].as_str().map(str::to_owned))
        .collect()
}
pub fn sample_path(path: &Path) -> bool {
    path.canonicalize()
        .unwrap_or_else(|_| path.to_owned())
        .components()
        .any(|part| part.as_os_str().eq_ignore_ascii_case("test_example"))
}
#[derive(Deserialize, Default)]
#[serde(default)]
pub struct Query {
    tab: u8,
    a: String,
    b: String,
    search: String,
    sort: Vec<(String, bool)>,
    offset: usize,
    group: String,
}
fn val<'a>(v: &'a Value, key: &str) -> &'a str {
    v[key].as_str().unwrap_or_default()
}
fn allowed(cfg: &Value, ip: &str, service: &str) -> &'static str {
    let mut list = val(&cfg[ip], "allowed");
    if list.is_empty() {
        list = val(cfg, "allowed")
    }
    if list.is_empty() || service.is_empty() {
        "Unreviewed"
    } else if list
        .split(',')
        .any(|v| v.trim().eq_ignore_ascii_case(service))
    {
        "Allowed"
    } else {
        "Review policy"
    }
}
fn display(v: &Value) -> String {
    v.as_str()
        .map(str::to_owned)
        .unwrap_or_else(|| v.to_string())
}
fn compare_cell(a: &Value, b: &Value) -> std::cmp::Ordering {
    match (a.as_u64(), b.as_u64()) {
        (Some(x), Some(y)) => x.cmp(&y),
        _ => a.as_str().cmp(&b.as_str()),
    }
}
fn columns(tab: u8) -> &'static str {
    match tab {
        1 => {
            "IP|Hostname|Ports|Services|Status|MAC|Vendor|OS|Device|Segment|First|Last|Tags|Notes|Source|Confidence"
        }
        2 | 3 => {
            "IP|Hostname|Port|Protocol|State|Service|Basis|Product|Version|Encryption|First|Last|Source|Confidence|Review|Packet"
        }
        5 => "From|To|Protocol|Application|Packets|Packet|Metadata|Source",
        6 => "Change|IP|Endpoint|Field|Before|After",
        7 => "Finding|Severity|Status|Source|Packet|Evidence",
        8 => "Source|Format|SHA256|Imported|Bytes",
        9 => "Source|Summary|Findings|Imported",
        10 => "Imported|Source|Format|Duration|Bytes|SHA256",
        _ => "Source|Format|Assets|Ports|Flows|Packets|Findings|Coverage",
    }
}
fn add_rows(rows: &mut Vec<Value>, tab: u8, r: &Record, s: &Snapshot, cfg: &Value) {
    let common = json!({"id":r.id,"Source":r.name,"Format":s.format,"Imported":r.created,"SHA256":r.sha256,"Bytes":r.bytes,"Duration":format!("{} ms",r.elapsed_ms),"Summary":r.summary,"Findings":r.findings.len(),"Assets":s.assets.len(),"Flows":s.flows.len(),"Packets":s.packets,"Ports":s.assets.values().map(|a|a.ports.len()).sum::<usize>(),"Coverage":if s.limited{"Partial"}else if s.scope.is_empty(){"Observations"}else{&s.scope}});
    match tab {
        1..=4 => {
            for (ip, a) in &s.assets {
                let tags = val(&cfg[ip], "tags");
                let notes = val(&cfg[ip], "notes");
                let mut ports = vec![];
                let mut services = BTreeSet::new();
                let mut review = false;
                for (key, p) in &a.ports {
                    let status = if p.state == "Closed" || p.basis == "Port hint" {
                        "Unreviewed"
                    } else {
                        allowed(cfg, ip, &p.service)
                    };
                    review |= status == "Review policy";
                    ports.push(key.as_str());
                    if !p.service.is_empty() {
                        services.insert(p.service.to_lowercase());
                    }
                    if tab == 2 || tab == 4 || (tab == 3 && !p.service.is_empty()) {
                        rows.push(json!({"id":r.id,"IP":ip,"Hostname":a.hostname,"Port":p.port,"Protocol":p.protocol,"State":p.state,"Service":p.service,"Basis":p.basis,"Product":p.product,"Version":p.version,"Encryption":p.encryption,"First":p.first,"Last":p.last,"Source":r.name,"Confidence":match p.basis.as_str(){"Port hint"=>"Low","Protocol + endpoint"=>"Protocol observed",_=>"Source only"},"Review":status,"Packet":p.packet,"field":p.field,"Line":p.line,"Segment":a.segment}));
                    }
                }
                if tab == 4 && a.ports.is_empty() {
                    rows.push(json!({"id":r.id,"IP":ip,"Hostname":a.hostname,"Source":r.name,"Segment":a.segment}));
                }
                if tab == 1 {
                    let p = a.ports.values().find(|p| p.packet > 0);
                    rows.push(json!({"id":r.id,"Asset ID":ip,"IP":ip,"IPv4":if ip.contains(':'){""}else{ip},"IPv6":if ip.contains(':'){ip}else{""},"Hostname":a.hostname,"Ports":ports.join(", "),"Services":services.into_iter().collect::<Vec<_>>().join(", "),"Status":if review{"Review policy"}else{"Unknown"},"MAC":a.mac,"Vendor":a.vendor,"OS":a.os,"Device":a.device,"Segment":a.segment,"First":a.first,"Last":a.last,"Tags":if tags.is_empty(){&a.tags}else{tags},"Notes":if notes.is_empty(){&a.notes}else{notes},"Source":r.name,"Confidence":"Source only","Line":a.line,"Packet":p.map_or(0,|p|p.packet),"field":p.map(|p|&p.field)}));
                }
            }
        }
        5 => {
            for f in s.flows.values() {
                rows.push(json!({"id":r.id,"IP":f.dst,"From":format!("[{}]:{}",f.src,f.sport),"To":format!("[{}]:{}",f.dst,f.dport),"Protocol":f.protocol,"Application":f.application,"Metadata":f.metadata,"Packets":f.packets,"Packet":f.packet,"field":f.field,"Source":r.name}));
            }
        }
        7 => {
            for f in &r.findings {
                rows.push(json!({"id":r.id,"findingId":f.id,"Finding":f.title,"Status":f.status,"Severity":f.severity,"Evidence":f.evidence,"Source":r.name,"Packet":f.frame.map_or(0,|v|v.number),"field":f.frame.and_then(|v|v.field.name())}));
            }
        }
        _ => rows.push(common),
    }
}
fn merge_assets(rows: Vec<Value>) -> Vec<Value> {
    let mut index = BTreeMap::<String, Value>::new();
    for row in rows {
        let item = index.entry(val(&row, "IP").into()).or_insert_with(|| {
            let mut v = row.clone();
            v["Timeline"] = json!([]);
            v
        });
        item["Timeline"].as_array_mut().unwrap().push(
            json!({"source":row["Source"],"first":row["First"],"last":row["Last"],"id":row["id"]}),
        );
        for col in [
            "Hostname", "MAC", "Vendor", "OS", "Device", "Segment", "Tags", "Notes", "First",
            "Last",
        ] {
            let x = val(&row, col);
            let y = val(item, col);
            if !x.is_empty() && (y.is_empty() || col == "First" && x < y || col == "Last" && x > y)
            {
                item[col] = row[col].clone()
            }
        }
        if row["Status"] == "Review policy" {
            item["Status"] = row["Status"].clone()
        }
        if item["Packet"] == 0 && row["Packet"].as_u64().unwrap_or_default() > 0 {
            item["Packet"] = row["Packet"].clone();
            item["field"] = row["field"].clone();
            item["capture"] = row["id"].clone();
        }
        for col in ["Ports", "Services"] {
            let all = val(item, col)
                .split(", ")
                .chain(val(&row, col).split(", "))
                .filter(|v| !v.is_empty())
                .collect::<BTreeSet<_>>();
            item[col] = json!(all.into_iter().collect::<Vec<_>>().join(", "));
        }
    }
    for item in index.values_mut() {
        if let Some(t) = item["Timeline"].as_array_mut() {
            t.sort_by(|a, b| val(a, "first").cmp(val(b, "first")));
        }
    }
    index.into_values().collect()
}
impl Controller {
    async fn exposure_prefs(&self) -> Result<Value> {
        Ok(serde_json::from_str(
            &self
                .db
                .pref("exposure")
                .await?
                .unwrap_or_else(|| "{}".into()),
        )?)
    }
    async fn scope_snapshot(&self, ids: &[String]) -> Result<Snapshot> {
        let mut combined: Option<Snapshot> = None;
        for id in ids.iter().rev() {
            let s = self.db.snapshot(id).await?.context("Missing snapshot")?;
            if let Some(old) = combined.as_mut() {
                old.combine(s)
            } else {
                combined = Some(s)
            }
        }
        combined.context("Select a source or an import group")
    }
    pub async fn exposure_view(&self, q: &Query, export: bool) -> Result<()> {
        let cfg = self.exposure_prefs().await?;
        let ids = self.db.snapshot_ids().await?;
        let sources: Vec<_> = self
            .records
            .iter()
            .filter(|r| ids.contains(&r.id))
            .collect();
        let choices: Vec<_> = sources
            .iter()
            .map(|r| json!({"id":r.id,"name":r.name,"date":r.created}))
            .collect();
        let mut rows = vec![];
        let mut graph_flows = vec![];
        let mut graph_findings = vec![];
        let mut groups = BTreeMap::<String, Vec<String>>::new();
        if q.tab == 6 {
            for (id, session, date) in self.db.snapshot_groups().await? {
                if !session.is_empty() {
                    groups
                        .entry(format!("Session · {session}"))
                        .or_default()
                        .push(id.clone());
                }
                groups.entry(format!("UTC · {date}")).or_default().push(id);
            }
            if !q.a.is_empty() && !q.b.is_empty() {
                let scope = |key: &String| {
                    groups
                        .get(key)
                        .cloned()
                        .unwrap_or_else(|| vec![key.clone()])
                };
                let before = scope(&q.a);
                let after = scope(&q.b);
                let left = self.scope_snapshot(&before).await?;
                let right = self.scope_snapshot(&after).await?;
                for d in compare(&left, &right) {
                    rows.push(json!({"id":after[0],"baseline":q.a,"snapshot":q.b,"BeforeSources":before,"AfterSources":after,"IP":d.ip,"Endpoint":d.endpoint,"Field":d.field,"Before":d.before,"After":d.after,"Change":d.change}));
                }
            }
        } else {
            for r in sources {
                if !q.b.is_empty() && q.b != r.id {
                    continue;
                }
                if let Some(s) = self.db.snapshot(&r.id).await? {
                    add_rows(&mut rows, q.tab, r, &s, &cfg);
                    if q.tab == 4 {
                        for f in s.flows.values().take(12) {
                            graph_flows.push(json!({"id":r.id,"IP":f.dst,"From":f.src,"Port":f.dport,"Protocol":f.protocol,"Packet":f.packet,"field":f.field,"Source":r.name}));
                        }
                        add_rows(&mut graph_findings, 7, r, &s, &cfg);
                    }
                }
            }
        }
        if q.tab == 1 {
            rows = merge_assets(rows)
        }
        let search = q.search.to_lowercase();
        if !search.is_empty() {
            rows.retain(|row| {
                search.split_whitespace().all(|term| {
                    if let Some((key, value)) = term.split_once('=') {
                        row.as_object().unwrap().iter().any(|(k, v)| {
                            k.eq_ignore_ascii_case(key) && display(v).eq_ignore_ascii_case(value)
                        })
                    } else {
                        row.to_string().to_lowercase().contains(term)
                    }
                })
            })
        }
        if !q.sort.is_empty() || !q.group.is_empty() {
            rows.sort_by(|a, b| {
                let mut order = compare_cell(&a[&q.group], &b[&q.group]);
                for (key, desc) in q.sort.iter().take(8) {
                    order = order.then_with(|| {
                        let cmp = compare_cell(&a[key], &b[key]);
                        if *desc { cmp.reverse() } else { cmp }
                    });
                }
                order
            })
        }
        let total = rows.len();
        if export {
            let data = serde_json::to_vec_pretty(
                &json!({"workspace":self.config_name(),"synthetic":self.is_synthetic(),"sources":choices,"baseline":q.a,"snapshot":q.b,"rows":rows}),
            )?;
            if cfg!(debug_assertions)
                && std::env::var_os("SENTRIX_EXPOSURE_QA").is_some()
                && self.is_synthetic()
                && self.records.iter().all(|r| ids.contains(&r.id))
                && let Some(base) = examples()
            {
                let path = base
                    .join("generated_reports")
                    .join(format!("exposure-{}.json", id()));
                tokio::fs::write(path, data).await?;
            } else if !controller::save_as("SENTRIX-exposure.json".into(), data).await? {
                return Ok(());
            }
            self.notice("Report saved");
            return Ok(());
        }
        let rows = rows
            .into_iter()
            .skip(q.offset)
            .take(200)
            .collect::<Vec<_>>();
        let response = json!({"groups":groups,"tab":q.tab,"rows":rows,"columns":columns(q.tab).split('|').collect::<Vec<_>>(),"total":total,"choices":choices,"prefs":cfg,"flows":graph_flows.into_iter().take(32).collect::<Vec<_>>(),"findings":graph_findings.into_iter().take(32).collect::<Vec<_>>()});
        update(&self.ui, |p| {
            p.set_for_page(15);
            p.set_exposure(response)
        });
        Ok(())
    }
    pub async fn exposure_command(&mut self, c: &Command) -> Result<()> {
        let arg = &c.arg;
        match c.op.as_str() {
            "preview" => {
                let mut files = vec![];
                if arg == "folder" {
                    if let Some(dir) = rfd::AsyncFileDialog::new().pick_folder().await {
                        for entry in std::fs::read_dir(dir.path())?.take(501) {
                            let entry = entry?;
                            if entry.file_type()?.is_file() {
                                files.push(entry.path())
                            }
                        }
                    }
                } else if arg == "files" {
                    if let Some(v) = rfd::AsyncFileDialog::new().pick_files().await {
                        files = v.iter().map(|f| f.path().to_owned()).collect()
                    }
                } else {
                    files = serde_json::from_str(arg)?
                }
                ensure!(files.len() <= 500, "Maximum 500 files per preview");
                self.staged.clear();
                let mut preview = vec![];
                let indexed = self.db.snapshot_ids().await?;
                let mut seen: BTreeSet<_> = self
                    .records
                    .iter()
                    .filter(|r| indexed.contains(&r.id))
                    .map(|r| r.sha256.clone())
                    .collect();
                let known = sample_hashes();
                let count = files.len();
                for (idx, path) in files.into_iter().enumerate() {
                    update(&self.ui, |p| p.set_progress(idx as f64 / count as f64));
                    if self.cancel.load(Ordering::Relaxed) {
                        return Ok(());
                    }
                    let stop = self.cancel.clone();
                    let file = path.clone();
                    let result = tokio::task::spawn_blocking(move || {
                        ingest::inspect(&file, &stop, &Default::default())
                    })
                    .await?;
                    let name = path
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .to_string();
                    let status = match result {
                        Ok((r,_)) if self.is_synthetic()!=sample_path(&path)||(!self.is_synthetic()&&known.contains(&r.sha256))=>{
                            "Error · Keep samples in TEST DATA and real evidence in a separate workspace".into()
                        },
                        Ok((r, _)) if !seen.insert(r.sha256.clone()) => {
                            "Duplicate".into()
                        }
                        Ok((r, _)) => {
                            self.staged.push(path);
                            r.summary
                        }
                        Err(e) => format!("Error · {e}"),
                    };
                    preview.push(json!({"name":name,"status":status}));
                }
                update(&self.ui, |p| p.set_preview(json!(preview)));
                return Ok(());
            }
            "commit-preview" => {
                let files = std::mem::take(&mut self.staged);
                update(&self.ui, |p| p.set_preview(json!([])));
                self.import(files, c.vi).await?;
                return self.exposure_view(&Default::default(), false).await;
            }
            "trace-exposure" => {
                let row: Value = serde_json::from_str(arg)?;
                let r = self
                    .records
                    .iter()
                    .find(|r| row["id"] == r.id)
                    .context("Missing source")?
                    .clone();
                let number = row["Packet"].as_u64().context("No packet")?;
                let field = match val(&row, "field") {
                    "Record type" => EvidenceField::TlsType,
                    "Transaction ID" => EvidenceField::DnsId,
                    "Start line" => EvidenceField::HttpStart,
                    "Source port" => EvidenceField::SourcePort,
                    "Destination port" => EvidenceField::DestinationPort,
                    _ => EvidenceField::Unknown,
                };
                if self.ensure_capture(&r).await? {
                    self.packets.trace(
                        FrameLink {
                            number,
                            field,
                            previous: None,
                        },
                        &self.ui,
                    )?
                }
                return Ok(());
            }
            "exposure-prefs" => {
                let v: Value = serde_json::from_str(arg)?;
                let mut cfg = self.exposure_prefs().await?;
                let ip = val(&v, "ip");
                ensure!(arg.len() < 8192, "Preference too large");
                if let Some(baseline) = v["baseline"].as_str() {
                    ensure!(
                        self.db
                            .snapshot_ids()
                            .await?
                            .iter()
                            .any(|id| id == baseline),
                        "Unknown baseline"
                    );
                    cfg["baseline"] = json!(baseline);
                }
                if !ip.is_empty() {
                    ip.parse::<std::net::IpAddr>()?;
                    cfg[ip] = json!({"tags":v["tags"],"notes":v["notes"],"allowed":v["allowed"]})
                }
                if v["workspace"].is_string() {
                    cfg["allowed"] = v["workspace"].clone();
                }
                self.db.set("exposure", &cfg.to_string()).await?;
                self.notice("Saved");
                return Ok(());
            }
            "svg" => {
                ensure!(arg.len() < 2_000_000, "SVG too large");
                controller::save_as("SENTRIX-network.svg".into(), arg.as_bytes().to_vec()).await?;
                return Ok(());
            }
            _ => (),
        }
        self.exposure_view(&serde_json::from_str(arg)?, c.op == "exposure-export")
            .await
    }
}

#[test]
fn policy_override_requires_evidence() {
    let cfg = json!({"allowed":"dns, http","10.42.0.1":{"allowed":"tls"}});
    assert_eq!(allowed(&cfg, "10.42.0.1", "HTTP"), "Review policy");
    assert_eq!(allowed(&cfg, "10.42.0.2", "HTTP"), "Allowed");
    assert_eq!(allowed(&cfg, "10.42.0.1", ""), "Unreviewed");
    assert_eq!(allowed(&json!({}), "10.42.0.1", "http"), "Unreviewed");
}
