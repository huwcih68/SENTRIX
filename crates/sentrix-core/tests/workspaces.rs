//! Each case gets an independent, randomly named directory under the repo.
use anyhow::Result;
use sentrix_core::{
    InputError, Store, id,
    ingest::{inspect, load_rules},
};
use sha2::{Digest, Sha256};
use std::{fs, path::Path, sync::atomic::AtomicBool, time::Instant};
use tempfile::TempDir;

static RUN: AtomicBool = AtomicBool::new(false);
static CANCELLED: AtomicBool = AtomicBool::new(true);

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn semantic_requires_local_model_and_preserves_offline_search() -> Result<()> {
    let dir = scratch()?;
    let db = Store::open(dir.path(), &id()).await?;
    for model in [
        "",
        "remote-cloud",
        "tag:ClOuD",
        "../local",
        "https://remote.test",
        "a:tag:other",
    ] {
        assert!(db.embed_local(model, &RUN).await.is_err());
        assert!(db.hybrid_search("query", model, &RUN).await.is_err());
    }
    assert_eq!(db.embed_local("embeddinggemma", &RUN).await?, 0);
    let path = dir.path().join("source.md");
    fs::write(&path, "Chứng cứ")?;
    let (record, text) = inspect(&path, &RUN, &Default::default())?;
    db.save(&record, &text, &RUN).await?;
    assert!(db.embed_local("embeddinggemma", &CANCELLED).await.is_err());
    assert!(
        db.hybrid_search("search", "embeddinggemma", &CANCELLED)
            .await
            .is_err()
    );
    assert_eq!(
        db.hybrid_search("chứng", "embeddinggemma", &RUN).await?,
        db.search("chứng").await?
    );
    Ok(())
}

struct Scratch(TempDir);

impl Scratch {
    fn path(&self) -> &Path {
        self.0.path()
    }
}

// SQLite closes its worker handles asynchronously. Windows cannot unlink a DB
// with a live handle. Wait for the handles to close before TempDir cleans up.
#[cfg(windows)]
impl Drop for Scratch {
    fn drop(&mut self) {
        use std::os::windows::fs::OpenOptionsExt;
        for _ in 0..100 {
            if let Ok(mut files) = fs::read_dir(self.path())
                && !files.any(|entry| {
                    entry.is_ok_and(|e| {
                        fs::OpenOptions::new()
                            .read(true)
                            .share_mode(0)
                            .open(e.path())
                            .is_err()
                    })
                })
            {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    }
}

fn scratch() -> Result<Scratch> {
    let target = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target");
    fs::create_dir_all(&target)?;
    Ok(Scratch(
        tempfile::Builder::new()
            .prefix(".sentrix-check-")
            .tempdir_in(target)?,
    ))
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn migrations_workspace_isolation_reopen_and_search() -> Result<()> {
    let dir = scratch()?;
    let key = id();
    let a = Store::open(dir.path(), &key).await?;
    let b = Store::open(dir.path(), &id()).await?;
    let original = format!(
        "{}điều tra xác thực\napi_key=hidden-sentinel\n",
        "a".repeat(2048)
    );
    let path = dir.path().join("Tài liệu.md");
    fs::write(&path, &original)?;
    let (record, text) = inspect(&path, &RUN, &Default::default())?;
    assert_eq!(fs::read_to_string(&path)?, original);
    assert_eq!(record.bytes, original.len() as u64);
    assert_eq!(
        record.sha256,
        format!("{:x}", Sha256::digest(original.as_bytes()))
    );
    assert!(!text.contains("hidden-sentinel"));
    a.save(&record, &text, &RUN).await?;
    a.set("theme", "dark").await?;
    assert_eq!(a.search("xác thực").await?[0].0, format!("{}#2", record.id));
    assert!(a.search("hidden-sentinel").await?.is_empty());
    assert!(a.search("\" * ()").await?.is_empty());
    assert!(!a.events().await?.join("").contains("hidden-sentinel"));
    assert!(b.records().await?.is_empty());
    assert!(b.search("xác thực").await?.is_empty());
    assert!(b.pref("theme").await?.is_none());
    assert!(b.events().await?.is_empty());
    drop(a);
    let reopened = Store::open(dir.path(), &key).await?;
    assert_eq!(reopened.pref("theme").await?.as_deref(), Some("dark"));
    assert_eq!(reopened.read(&record.id).await?, text);
    assert_eq!(reopened.records().await?[0].sha256, record.sha256);
    reopened.remove(&record.id).await?;
    assert!(reopened.search("xác thực").await?.is_empty());
    assert!(reopened.read(&record.id).await?.is_empty());
    assert!(reopened.records().await?.is_empty());
    Ok(())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cancellation_rolls_back_and_errors_leave_store_usable() -> Result<()> {
    let dir = scratch()?;
    let db = Store::open(dir.path(), &id()).await?;
    let path = dir.path().join("sshd_config");
    fs::write(&path, "# Test only\nPasswordAuthentication yes\n")?;
    let (r, text) = inspect(&path, &RUN, &Default::default())?;
    assert_eq!(r.category, "Audit");
    let f = &r.findings[0];
    assert!(f.evidence.contains('2'));
    assert_eq!(f.status, "Open");
    assert!(db.save(&r, &text, &CANCELLED).await.is_err());
    assert!(db.events().await?.is_empty());
    assert!(db.records().await?.is_empty());
    db.save(&r, &text, &RUN).await?;
    assert!(db.save(&r, "should not replace", &RUN).await.is_err());
    assert_eq!(db.read(&r.id).await?, text);
    assert!(db.status(&r.id, &f.id, "Unknown").await.is_err());
    assert!(db.status(&r.id, &id(), "Confirmed").await.is_err());
    db.status(&r.id, &f.id, "Investigating").await?;
    db.log(&format!("Finding {}1 → Confirmed", f.id)).await?;
    db.log(&format!("Finding {} → Unknown", f.id)).await?;
    let history = db.finding_history(&f.id).await?;
    assert_eq!(history.len(), 1);
    assert_eq!(history[0].1, "Investigating");
    assert!(db.finding_history("%").await?.is_empty());
    assert_eq!(db.records().await?[0].findings[0].status, "Investigating");
    assert!(
        db.events()
            .await?
            .iter()
            .any(|e| e.contains("Investigating"))
    );
    // Treat FTS operators and SQL punctuation as data, not expressions.
    db.search("\" OR 1=1; DROP TABLE records; --").await?;
    db.remove("' OR 1=1 --").await?;
    assert_eq!(db.records().await?.len(), 1);
    Ok(())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn chat_history_foreign_keys_pin_delete_and_usage() -> Result<()> {
    let dir = scratch()?;
    let a = Store::open(dir.path(), &id()).await?;
    let b = Store::open(dir.path(), &id()).await?;
    let first = a.new_chat("Sự cố").await?;
    let second = a.new_chat("Other").await?;
    assert!(b.push(&first, "user", "unrelated", 5).await.is_err());
    a.push(&first, "user", "Yêu cầu", 0).await?;
    a.push(&first, "assistant", "Phản hồi", 19).await?;
    a.push(&second, "assistant", "Other", 7).await?;
    assert!(a.edit_chat(&first, "unknown", "").await.is_err());
    a.edit_chat(&first, "pin", "").await?;
    a.edit_chat(&first, "rename", "Truy vấn ' OR 1=1").await?;
    assert_eq!(
        a.chats().await?[0],
        (first.clone(), "Truy vấn ' OR 1=1".into(), true)
    );
    let history = a.messages(&first).await?;
    assert_eq!(history.len(), 2);
    assert_eq!(history[0].role, "user");
    assert_eq!(history[1].content, "Phản hồi");
    assert_eq!(a.usage().await?, 26);
    assert_eq!(b.usage().await?, 0);
    a.edit_chat(&first, "delete", "").await?;
    assert!(a.messages(&first).await?.is_empty());
    assert_eq!(a.usage().await?, 7);
    assert_eq!(a.chats().await?[0].0, second);
    Ok(())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn rule_validation_and_workspace_specific_detection() -> Result<()> {
    let dir = scratch()?;
    let db = Store::open(dir.path(), &id()).await?;
    let clean = Store::open(dir.path(), &id()).await?;
    for (kind, body) in [
        ("IOC", "bad value"),
        ("unknown", "invalid"),
        ("Sigma", "!unsafe"),
        ("CVE", "missing-version"),
    ] {
        assert!(db.add_rule(kind, body).await.is_err());
    }
    assert!(db.rules().await?.is_empty());
    db.add_rule("IOC", "192.0.2.1").await?;
    let path = dir.path().join("notes.txt");
    fs::write(&path, "192.0.2.10\n192.0.2.1\n")?;
    let (record, _) = inspect(&path, &RUN, &load_rules(&db.rules().await?)?)?;
    assert_eq!(record.findings.len(), 1);
    assert!(record.findings[0].evidence.contains('2'));
    assert!(
        inspect(&path, &RUN, &load_rules(&clean.rules().await?)?)?
            .0
            .findings
            .is_empty()
    );
    db.remove_rule(0).await?;
    assert!(db.rules().await?.is_empty());
    Ok(())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn rejects_noncanonical_paths_oversize_and_malformed_capture() -> Result<()> {
    let dir = scratch()?;
    for key in [
        "../escape",
        "..",
        ":memory:",
        "file:test?mode=memory",
        "00000000000000000000000000000000",
    ] {
        assert!(Store::open(dir.path(), key).await.is_err());
    }
    assert!(fs::read_dir(dir.path())?.next().is_none());
    let rules = Default::default();
    assert!(inspect(dir.path(), &RUN, &rules).is_err());
    let path = dir.path().join("invalid.pcapng");
    fs::write(&path, b"not a capture")?;
    assert!(inspect(&path, &RUN, &rules).is_err());
    let large = dir.path().join("large.log");
    fs::File::create(&large)?.set_len((32 << 20) + 1)?;
    let error = inspect(&large, &RUN, &rules).unwrap_err();
    assert!(matches!(
        error.downcast_ref::<InputError>(),
        Some(InputError::Limit)
    ));
    fs::write(&large, "Cancelled input")?;
    assert!(inspect(&large, &CANCELLED, &rules).is_err());
    assert_eq!(fs::read_to_string(&large)?, "Cancelled input");
    Ok(())
}

#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn rejects_symlinks_for_evidence_and_databases() -> Result<()> {
    use std::os::unix::fs::symlink;
    let dir = scratch()?;
    let source = dir.path().join("source.txt");
    fs::write(&source, "do not modify")?;
    let key = id();
    let link = dir.path().join(format!("{key}.sqlite"));
    symlink(&source, &link)?;
    assert!(Store::open(dir.path(), &key).await.is_err());
    assert!(inspect(&link, &RUN, &Default::default()).is_err());
    assert_eq!(fs::read_to_string(source)?, "do not modify");
    Ok(())
}

// Construct a little-endian Ethernet PCAP containing one repeated IPv4/UDP
// observation, with public documentation-only addresses. Never sent on a NIC.
fn capture(path: &Path, packets: u32) -> Result<Vec<u8>> {
    let mut pcap = vec![
        0xd4, 0xc3, 0xb2, 0xa1, 2, 0, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0xff, 0xff, 0, 0, 1, 0, 0, 0,
    ];
    let packet = [
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 8, 0, 0x45, 0, 0, 28, 0, 1, 0, 0, 64, 17, 0, 0, 192,
        0, 2, 1, 198, 51, 100, 2, 0x12, 0x34, 0x15, 0x23, 0, 8, 0, 0,
    ];
    for n in 0..packets {
        for field in [1_700_000_000 + n / 1000, (n % 1000) * 1000, 42, 42] {
            pcap.extend(field.to_le_bytes());
        }
        pcap.extend(packet);
    }
    fs::write(path, &pcap)?;
    Ok(pcap)
}

#[test]
fn capture_reader_uses_the_exact_hashed_bytes() -> Result<()> {
    let dir = scratch()?;
    let path = dir.path().join("evidence.PCAP");
    let bytes = capture(&path, 2)?;
    let (record, text) = inspect(&path, &RUN, &Default::default())?;
    assert_eq!(record.category, "Network");
    assert_eq!(record.bytes, bytes.len() as u64);
    assert_eq!(record.sha256, format!("{:x}", Sha256::digest(&bytes)));
    assert!(text.contains("192.0.2.1") && text.contains("UDP"));
    assert_eq!(fs::read(path)?, bytes);
    Ok(())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "Manual benchmark. Run with --ignored --nocapture on an idle machine"]
async fn benchmark_ingest_and_workspace_search() -> Result<()> {
    let dir = scratch()?;
    let pcap = dir.path().join("benchmark.pcap");
    let bytes = capture(&pcap, 10_000)?.len();
    let input = dir.path().join("benchmark.log");
    fs::write(
        &input,
        "Dec 28 10:00:01 host app: Observed service healthcheck\n".repeat(5_000),
    )?;
    let start = Instant::now();
    let store = Store::open(dir.path(), &id()).await?;
    let migration = start.elapsed();
    let rules = Default::default();
    let start = Instant::now();
    let (record, _) = inspect(&pcap, &RUN, &rules)?;
    assert_eq!(record.bytes, bytes as u64);
    let network = start.elapsed();
    let start = Instant::now();
    let (record, text) = inspect(&input, &RUN, &rules)?;
    let log = start.elapsed();
    let start = Instant::now();
    store.save(&record, &text, &RUN).await?;
    let index = start.elapsed();
    let start = Instant::now();
    for _ in 0..20 {
        let result = store.search("healthcheck").await?;
        assert_eq!(result.len(), 20);
        std::hint::black_box(result);
    }
    let mean = start.elapsed() / 20;
    println!(
        "migration={migration:?} pcap_10000_{bytes}B={network:?} log_5000_{}B={log:?} index={index:?} search_mean_20={mean:?}",
        record.bytes
    );
    Ok(())
}
