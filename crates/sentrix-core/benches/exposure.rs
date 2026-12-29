use anyhow::{Context, Result};
use sentrix_core::{Store, id, ingest::inspect_indexed};
use std::{hint::black_box, path::PathBuf, sync::atomic::AtomicBool, time::Instant};

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../test_example");
    let dir = tempfile::tempdir_in(&root)?;
    let stop = AtomicBool::new(false);
    for (preset, count) in [
        ("small", 1000),
        ("medium", 10000),
        ("large", 100000),
        ("stress", 1000000),
    ] {
        let dir_in = if preset == "small" {
            root.clone()
        } else {
            root.join("performance/runs").join(preset)
        };
        let path = dir_in.join("pcap/normal_traffic.pcap");
        if !path.exists() {
            continue;
        }
        let db = Store::open(dir.path(), &id()).await?;
        let t = Instant::now();
        let (record, text, s) =
            inspect_indexed(&path, &stop, &Default::default(), |_, _, _, _, _| {})?;
        let parse = t.elapsed();
        let s = s.context("missing snapshot")?;
        assert_eq!(s.packets, count);
        assert_eq!(s.assets.len() as u64, count / 100);
        assert_eq!(s.flows.len() as u64, count / 10);
        let db_start = Instant::now();
        db.save_indexed(&record, &text, &stop, Some(&s), Some(&path))
            .await?;
        let write = db_start.elapsed();
        let all = t.elapsed();
        let mut rows = s.flows.values().collect::<Vec<_>>();
        let filter_start = Instant::now();
        for _ in 0..100 {
            black_box(rows.iter().filter(|f| f.application == "TLS").count());
        }
        let filter = filter_start.elapsed().as_secs_f64() * 10000.;
        let sort_start = Instant::now();
        rows.sort_by_key(|f| (f.dport, f.sport));
        black_box(&rows);
        println!(
            "EXPOSURE {preset} packets={count} parse_ms={:.3} pps={:.0} MiB_s={:.2} write_ms={:.3} total_ms={:.3} filter_us={filter:.2} sort_us={:.2}",
            parse.as_secs_f64() * 1000.,
            count as f64 / parse.as_secs_f64(),
            record.bytes as f64 / 1048576. / parse.as_secs_f64(),
            write.as_secs_f64() * 1000.,
            all.as_secs_f64() * 1000.,
            sort_start.elapsed().as_secs_f64() * 1e6
        );
        db.close().await;
    }
    Ok(())
}
