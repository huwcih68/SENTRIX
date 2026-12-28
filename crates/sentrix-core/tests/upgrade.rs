//! Open a populated pre-Qt workspace at migration 2 and verify retained data.
use anyhow::Result;
use sentrix_core::{Record, Store, id, now};
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};

#[tokio::test]
async fn pre_qt_workspace_retains_documents_chat_and_settings() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let workspace = id();
    let file = dir.path().join(format!("{workspace}.sqlite"));
    let pool = SqlitePoolOptions::new()
        .connect_with(
            SqliteConnectOptions::new()
                .filename(file)
                .create_if_missing(true),
        )
        .await?;
    sqlx::migrate!("../../migrations").run_to(2, &pool).await?;
    let doc = Record {
        id: id(),
        name: "Nhật ký cũ".into(),
        category: "Threat".into(),
        summary: "Retained".into(),
        created: now(),
        bytes: 32,
        sha256: "fixture-digest".into(),
        findings: vec![],
        details: vec![],
        elapsed_ms: 0,
    };
    sqlx::query("INSERT INTO records VALUES (?,?,?)")
        .bind(&doc.id)
        .bind(serde_json::to_string(&doc)?)
        .bind(&doc.created)
        .execute(&pool)
        .await?;
    sqlx::query("INSERT INTO chunks VALUES (?,0,'Nguồn kiểm thử')")
        .bind(&doc.id)
        .execute(&pool)
        .await?;
    sqlx::query("INSERT INTO preferences VALUES ('offline','true')")
        .execute(&pool)
        .await?;
    sqlx::query("INSERT INTO chats VALUES ('test','Điều tra',1,?)")
        .bind(now())
        .execute(&pool)
        .await?;
    sqlx::query(
        "INSERT INTO messages(chat,role,body) VALUES ('test','user','Nội dung trước nâng cấp')",
    )
    .execute(&pool)
    .await?;
    pool.close().await;
    for _ in 0..2 {
        let db = Store::open(dir.path(), &workspace).await?;
        assert!(db.review_list().await?.is_empty());
        assert_eq!(db.pref("offline").await?.as_deref(), Some("true"));
        assert_eq!(
            db.chats().await?[0],
            ("test".into(), "Điều tra".into(), true)
        );
        assert_eq!(
            db.messages("test").await?[0].content,
            "Nội dung trước nâng cấp"
        );
        assert_eq!(db.records().await?[0].sha256, doc.sha256);
        assert_eq!(db.read(&doc.id).await?, "Nguồn kiểm thử");
    }
    let backups = std::fs::read_dir(dir.path())?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|ext| ext == "bak"))
        .collect::<Vec<_>>();
    assert_eq!(backups.len(), 1);
    let copy = SqlitePoolOptions::new()
        .connect_with(
            SqliteConnectOptions::new()
                .filename(&backups[0])
                .read_only(true),
        )
        .await?;
    let version: i64 = sqlx::query_scalar("SELECT max(version) FROM _sqlx_migrations")
        .fetch_one(&copy)
        .await?;
    assert_eq!(version, 2);
    let text: String = sqlx::query_scalar("SELECT body FROM messages WHERE chat='test'")
        .fetch_one(&copy)
        .await?;
    assert_eq!(text, "Nội dung trước nâng cấp");
    copy.close().await;
    let recovered = id();
    std::fs::copy(&backups[0], dir.path().join(format!("{recovered}.sqlite")))?;
    let restored = Store::open(dir.path(), &recovered).await?;
    assert_eq!(restored.read(&doc.id).await?, "Nguồn kiểm thử");
    assert_eq!(restored.messages("test").await?[0].content, text);
    Ok(())
}

#[tokio::test]
async fn invalid_foreign_key_blocks_upgrade_without_resetting_data() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let workspace = id();
    let file = dir.path().join(format!("{workspace}.sqlite"));
    let pool = SqlitePoolOptions::new()
        .connect_with(
            SqliteConnectOptions::new()
                .filename(&file)
                .create_if_missing(true)
                .foreign_keys(false),
        )
        .await?;
    sqlx::migrate!("../../migrations").run_to(3, &pool).await?;
    sqlx::query("INSERT INTO messages(chat,role,body) VALUES ('dangling','user','preserve')")
        .execute(&pool)
        .await?;
    assert!(Store::open(dir.path(), &workspace).await.is_err());
    let version: i64 = sqlx::query_scalar("SELECT max(version) FROM _sqlx_migrations")
        .fetch_one(&pool)
        .await?;
    assert_eq!(version, 3);
    let text: String = sqlx::query_scalar("SELECT body FROM messages")
        .fetch_one(&pool)
        .await?;
    assert_eq!(text, "preserve");
    pool.close().await;
    Ok(())
}

#[tokio::test]
async fn pre_upgrade_backup_keeps_committed_wal_pages_and_older_task_detail() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let workspace = id();
    let file = dir.path().join(format!("{workspace}.sqlite"));
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(
            SqliteConnectOptions::new()
                .filename(&file)
                .create_if_missing(true)
                .journal_mode(sqlx::sqlite::SqliteJournalMode::Wal),
        )
        .await?;
    sqlx::migrate!("../../migrations").run_to(3, &pool).await?;
    sqlx::query("PRAGMA wal_autocheckpoint=0")
        .execute(&pool)
        .await?;
    sqlx::query("PRAGMA wal_checkpoint(TRUNCATE)")
        .execute(&pool)
        .await?;
    sqlx::query(
        "WITH RECURSIVE seq(n) AS (SELECT 1 UNION ALL SELECT n+1 FROM seq WHERE n<301)
         INSERT INTO review_tasks(id,spec,created,state)
         SELECT 'task-'||n, json_object('name','task-'||n,'description','','agents',json_array('Review'),
         'scope','All','terms','','documents',json_array(),'parent',NULL),printf('%03d',n),'Completed' FROM seq",
    ).execute(&pool).await?;
    assert!(file.with_extension("sqlite-wal").metadata()?.len() > 0);
    let upgraded = Store::open(dir.path(), &workspace).await?;
    assert_eq!(upgraded.review_list().await?.len(), 300);
    assert_eq!(
        upgraded.review_details("task-1").await?["task"]["name"],
        "task-1"
    );
    let snapshot = std::fs::read_dir(dir.path())?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .find(|p| p.extension().is_some_and(|ext| ext == "bak"))
        .unwrap();
    let copy = SqlitePoolOptions::new()
        .connect_with(
            SqliteConnectOptions::new()
                .filename(snapshot)
                .read_only(true),
        )
        .await?;
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM review_tasks")
        .fetch_one(&copy)
        .await?;
    assert_eq!(count, 301);
    copy.close().await;
    pool.close().await;
    Ok(())
}
