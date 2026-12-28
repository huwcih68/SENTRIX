//! Take a consistent snapshot of existing workspaces before a schema upgrade.
use anyhow::{Context, Result, ensure};
use sqlx::{Connection, SqliteConnection, SqlitePool, sqlite::SqliteConnectOptions};
use std::path::Path;

static MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!("../../migrations");

pub(crate) async fn migrate(pool: &SqlitePool, dir: &Path, workspace: &str) -> Result<()> {
    let tracked: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='_sqlx_migrations')",
    )
    .fetch_one(pool)
    .await?;
    let mut upgrade = false;
    if tracked {
        let applied: Vec<i64> =
            sqlx::query_scalar("SELECT version FROM _sqlx_migrations WHERE success")
                .fetch_all(pool)
                .await?;
        if !applied.is_empty() && MIGRATOR.iter().any(|m| !applied.contains(&m.version)) {
            snapshot(pool, dir, workspace, *applied.iter().max().unwrap())
                .await
                .context("Could not verify pre-upgrade workspace backup. Migration stopped")?;
            upgrade = true;
        }
    }
    MIGRATOR.run(pool).await?;
    if upgrade {
        verify(&mut *pool.acquire().await?).await?;
    }
    Ok(())
}

async fn verify(conn: &mut SqliteConnection) -> Result<()> {
    let result: String = sqlx::query_scalar("PRAGMA integrity_check")
        .fetch_one(&mut *conn)
        .await?;
    ensure!(result == "ok", "Workspace integrity check failed");
    ensure!(
        sqlx::query("PRAGMA foreign_key_check")
            .fetch_optional(conn)
            .await?
            .is_none(),
        "Workspace foreign key check failed"
    );
    Ok(())
}

async fn snapshot(pool: &SqlitePool, dir: &Path, workspace: &str, version: i64) -> Result<()> {
    // VACUUM INTO includes committed WAL pages. Never copy a live main file alone.
    let tmp = tempfile::Builder::new()
        .prefix(".upgrade-")
        .tempfile_in(dir)?;
    sqlx::query("VACUUM INTO ?")
        .bind(
            tmp.path()
                .to_str()
                .context("Backup path is not valid UTF-8")?,
        )
        .execute(pool)
        .await?;
    let mut copy = SqliteConnection::connect_with(
        &SqliteConnectOptions::new()
            .filename(tmp.path())
            .read_only(true),
    )
    .await?;
    let verified = verify(&mut copy).await;
    copy.close().await?;
    verified?;
    let dest = dir.join(format!("{workspace}.v{version}.{}.sqlite.bak", crate::id()));
    tokio::task::spawn_blocking(move || -> Result<()> {
        tmp.as_file().sync_all()?;
        tmp.persist_noclobber(dest)?;
        Ok(())
    })
    .await??;
    Ok(())
}
