//! Time real local imports without printing file paths, contents or findings.
use anyhow::{Context, Result, ensure};
use sentrix_analysis::analyze;
use std::{fs::File, io::Read, path::PathBuf, sync::atomic::AtomicBool, time::Instant};

fn main() -> Result<()> {
    let flag = AtomicBool::new(false);
    let mut seen = 0;
    for path in std::env::args_os().skip(1).map(PathBuf::from) {
        seen += 1;
        let name = path
            .file_name()
            .and_then(|v| v.to_str())
            .context("Invalid file name")?;
        ensure!(
            path.symlink_metadata()?.is_file(),
            "Expected a regular file"
        );
        let mut data = Vec::new();
        File::open(&path)?
            .take(32 * 1024 * 1024 + 1)
            .read_to_end(&mut data)?;
        let start = Instant::now();
        let outcome = analyze(name, &data, &flag)?;
        let duration = start.elapsed();
        println!(
            "{seen}\t{}\t{}\t{}\t{} ms\t{}",
            data.len(),
            outcome.text.len(),
            outcome.findings.len(),
            duration.as_millis(),
            outcome.details.first().map_or("", String::as_str)
        );
    }
    ensure!(seen > 0, "Pass one or more files to measure.");
    Ok(())
}
