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
    Ok(())
}
