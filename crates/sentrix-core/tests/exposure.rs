use anyhow::{Context, Result};
use sentrix_core::{
    Store,
    exposure::{Snapshot, compare, document},
    id,
    ingest::inspect_indexed,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, fs, path::PathBuf, sync::atomic::AtomicBool};
static STOP: AtomicBool = AtomicBool::new(false);
fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../test_example")
}
fn fixture(name: &str) -> Result<Snapshot> {
    let (_, _, s) = inspect_indexed(
        &root().join(name),
        &STOP,
        &Default::default(),
        |_, _, _, _, _| {},
    )?;
    s.context("No exposure data")
}
#[test]
fn manifest_ground_truth() -> Result<()> {
    let manifest: Value = serde_json::from_slice(&fs::read(root().join("manifest.json"))?)?;
    for item in manifest["files"].as_array().unwrap() {
        let path = item["file"].as_str().unwrap();
        let bytes = fs::read(root().join(path))?;
        assert_eq!(
            item["sha256"],
            format!("{:x}", Sha256::digest(&bytes)),
            "{path}"
        );
        assert_eq!(item["size"], bytes.len(), "{path}");
        let expected = &item["expected"];
        if expected["valid_json"] == true {
            serde_json::from_slice::<Value>(&bytes)?;
            continue;
        }
        let mut protocols = BTreeMap::new();
        let result = inspect_indexed(
            &root().join(path),
            &STOP,
            &Default::default(),
            |_, link, _, _, b| {
                let h = sentrix_network::frame::decode(link, b, None);
                let p = if matches!(link, 105 | 127) {
                    "802.11"
                } else {
                    h.protocol
                };
                *protocols.entry(p).or_insert(0usize) += 1;
            },
        );
        if expected["reject"] == true {
            assert!(result.is_err(), "Accepted {path}");
            continue;
        }
        let (r, _, s) = result.with_context(|| path.to_owned())?;
        let s = s.with_context(|| format!("Missing snapshot for {path}"))?;
        let ports = s
            .assets
            .values()
            .flat_map(|a| a.ports.values())
            .collect::<Vec<_>>();
        let actual = json!({"assets":s.assets.len(),"packets":s.packets,"flows":s.flows.len(),"services":ports.iter().filter(|p|!p.service.is_empty()).count(),"ports":ports.len(),"protocols":protocols,"findings":r.findings.len()});
        for (key, val) in expected.as_object().unwrap() {
            if key != "interfaces" {
                assert_eq!(&actual[key], val, "{path}/{key}")
            }
        }
        println!("{path} {actual}");
    }
    Ok(())
}
#[test]
fn missing_is_not_closed() -> Result<()> {
    let changes: Value =
        serde_json::from_slice(&fs::read(root().join("comparison/expected_changes.json"))?)?;
    for item in changes.as_array().unwrap() {
        let get = |i: usize| fixture(&format!("comparison/{}.xml", item[i].as_str().unwrap()));
        let rows = compare(&get(0)?, &get(1)?);
        assert!(rows.iter().any(|d| d.field == item[2]
            && d.before == item[3]
            && d.after == item[4]
            && d.change == "Modified"));
        if item[1] == "snapshot_02" {
            assert!(
                rows.iter()
                    .any(|d| d.field == "Asset" && d.change == "Insufficient Data")
            );
            assert!(!rows.iter().any(|d| d.after == "Closed"));
        }
    }
    Ok(())
}
#[test]
fn distinct_evidence_classes() -> Result<()> {
    let capture = fixture("pcap/normal_traffic.pcap")?;
    assert!(
        capture
            .assets
            .values()
            .flat_map(|a| a.ports.values())
            .all(|p| p.state == "Observed" && p.packet > 0)
    );
    assert!(
        capture
            .flows
            .values()
            .any(|f| f.field == "Record type" && f.packet == 4)
    );
    let xml = fixture("rustscan/single_host.xml")?;
    assert_eq!(xml.assets["10.42.0.1"].ports["TCP/443"].service, "");
    let report = fixture("nmap/services.xml")?;
    assert_eq!(report.assets["10.42.0.1"].ports["TCP/443"].version, "1.0");
    let d = compare(&capture, &report);
    assert!(
        !d.iter()
            .any(|d| d.field == "State" && d.change == "Modified")
    );
    Ok(())
}
#[test]
fn parser_guards_and_content_detection() -> Result<()> {
    for data in [
        r#"<!DOCTYPE nmaprun SYSTEM "file:///private"><nmaprun/>"#,
        "<nmaprun/><nmaprun/>",
        "<nmaprun><host/></nmaprun>",
        "<nmaprun></nmaprun>tail",
        "ip,port,protocol\n10.0.0.1,65536,tcp",
    ] {
        assert!(document(data.as_bytes(), "xml", &STOP).is_err(), "{data}")
    }
    let csv = fixture("csv/assets.csv")?;
    assert_eq!(csv.assets["10.42.0.1"].notes, "Thiết bị, \"mẫu\"");
    let data = fs::read(root().join("rustscan/multiple_hosts.xml"))?;
    assert!(document(&data, "bin", &AtomicBool::new(true)).is_err());
    assert_eq!(document(&data, "bin", &STOP)?.unwrap().assets.len(), 3);
    Ok(())
}
#[tokio::test]
async fn snapshot_atomic_dedup_reopen_delete() -> Result<()> {
    let tmp = tempfile::tempdir_in(root())?;
    let space = id();
    let db = Store::open(tmp.path(), &space).await?;
    let (r, text, s) = inspect_indexed(
        &root().join("nmap/services.xml"),
        &STOP,
        &Default::default(),
        |_, _, _, _, _| {},
    )?;
    assert!(
        db.save_indexed(&r, &text, &AtomicBool::new(true), s.as_ref(), None)
            .await
            .is_err()
    );
    assert!(db.records().await?.is_empty());
    db.save_indexed(&r, &text, &STOP, s.as_ref(), None).await?;
    let mut duplicate = r.clone();
    duplicate.id = id();
    assert!(
        db.save_indexed(&duplicate, &text, &STOP, s.as_ref(), None)
            .await
            .is_err()
    );
    db.close().await;
    let db = Store::open(tmp.path(), &space).await?;
    assert_eq!(db.records().await?.len(), 1);
    assert_eq!(db.snapshot(&r.id).await?.unwrap().assets.len(), 2);
    let second = Store::open(tmp.path(), &id()).await?;
    assert!(second.snapshot_ids().await?.is_empty());
    second.close().await;
    db.remove(&r.id).await?;
    assert!(db.snapshot_ids().await?.is_empty());
    db.close().await;
    Ok(())
}

#[tokio::test]
async fn backfill_checks_digest_and_preserves_record() -> Result<()> {
    let dir = tempfile::tempdir_in(root())?;
    let db = Store::open(dir.path(), &id()).await?;
    let (r, text, s) = inspect_indexed(
        &root().join("nmap/services.xml"),
        &STOP,
        &Default::default(),
        |_, _, _, _, _| {},
    )?;
    db.save(&r, &text, &STOP).await?;
    let mut other = r.clone();
    other.sha256 = "unrelated".into();
    let s = s.unwrap();
    assert!(!db.attach_snapshot(&other, &s, None).await?);
    assert!(db.attach_snapshot(&r, &s, None).await?);
    assert!(!db.attach_snapshot(&r, &s, None).await?);
    assert_eq!(db.records().await?[0].id, r.id);
    db.close().await;
    Ok(())
}
#[test]
fn omitted_scope_and_confirmed_removal() -> Result<()> {
    let a = fixture("comparison/snapshot_02.xml")?;
    let b = fixture("comparison/snapshot_03.xml")?;
    assert!(
        compare(&a, &b)
            .iter()
            .any(|c| c.change == "Removed" && c.field == "Reported exposure")
    );
    let mut a = fixture("comparison/baseline.xml")?;
    a.limited = true;
    let b = fixture("comparison/snapshot_01.xml")?;
    assert!(!compare(&a, &b).iter().any(|c| c.change == "Added"));
    Ok(())
}
#[test]
fn file_size_and_mislabeled_capture() -> Result<()> {
    let dir = tempfile::tempdir_in(root())?;
    let path = dir.path().join("capture wrong.csv");
    fs::copy(root().join("pcap/dns_queries.pcap"), &path)?;
    let (_, _, s) = inspect_indexed(&path, &STOP, &Default::default(), |_, _, _, _, _| {})?;
    assert_eq!(s.unwrap().packets, 40);
    fs::File::create(&path)?.set_len((32 << 20) + 1)?;
    assert!(inspect_indexed(&path, &STOP, &Default::default(), |_, _, _, _, _| {}).is_err());
    Ok(())
}

#[test]
fn groups_and_eve_timezones() -> Result<()> {
    let data=br#"{"timestamp":"2026-01-01T07:00:00.000000+0700","event_type":"flow","src_ip":"10.0.0.1","dest_ip":"10.0.0.2","src_port":22,"dest_port":50000,"proto":"TCP"}"#;
    let s = document(data, "json", &STOP)?.unwrap();
    assert_eq!(s.assets["10.0.0.1"].first, "2026-01-01T00:00:00Z");
    let mut a = fixture("comparison/snapshot_02.xml")?;
    a.combine(fixture("comparison/snapshot_03.xml")?);
    assert!(a.limited);
    assert_eq!(a.assets["10.42.0.1"].ports["TCP/443"].state, "Unknown");
    Ok(())
}
