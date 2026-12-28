use anyhow::Result;
use sentrix_core::{Record, Store, id, now, review::Spec};
use std::sync::atomic::AtomicBool;
use std::time::Duration;

#[tokio::test]
async fn recover_committed_prefix_once_and_refuse_missing_evidence() -> Result<()> {
    use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
    let dir = tempfile::tempdir()?;
    let workspace = id();
    let db = Store::open(dir.path(), &workspace).await?;
    let mut docs = Vec::new();
    for name in ["first", "second"] {
        let rec = Record {
            id: id(),
            name: name.into(),
            category: "Threat".into(),
            summary: String::new(),
            created: now(),
            bytes: 5,
            sha256: format!("digest-{name}"),
            findings: vec![],
            details: vec![],
            elapsed_ms: 0,
        };
        db.save(&rec, "alert", &AtomicBool::new(false)).await?;
        docs.push(rec.id);
    }
    drop(db);
    // Simulate the last durable transaction of an interrupted process.
    let pool = SqlitePoolOptions::new()
        .connect_with(
            SqliteConnectOptions::new().filename(dir.path().join(format!("{workspace}.sqlite"))),
        )
        .await?;
    let spec = Spec {
        name: "Retained".into(),
        description: String::new(),
        agents: vec!["Evidence".into()],
        terms: "alert".into(),
        scope: "All".into(),
        documents: docs.clone(),
        parent: None,
    };
    let start = now();
    for key in ["keep", "missing"] {
        sqlx::query(
            "INSERT INTO review_tasks(id,spec,created,state,run,started,elapsed,done,matches)
                     VALUES (?,?,?,'Running','old',?,234,1,1)",
        )
        .bind(key)
        .bind(serde_json::to_string(&spec)?)
        .bind(&start)
        .bind(&start)
        .execute(&pool)
        .await?;
        let item = serde_json::json!({"id":docs[0],"sha256":"digest-first","hits":1,"findings":[],"name":"retained name"});
        sqlx::query("INSERT INTO review_items VALUES(?,?,1,?)")
            .bind(key)
            .bind(&docs[0])
            .bind(item.to_string())
            .execute(&pool)
            .await?;
    }
    pool.close().await;
    let db = Store::open(dir.path(), &workspace).await?;
    db.review_recover().await?;
    db.review_recover().await?;
    let paused = db.review_details("keep").await?;
    assert_eq!(paused["task"]["state"], "Paused");
    assert_eq!(paused["log"].as_array().unwrap().len(), 1);
    let (a, b) = tokio::join!(
        db.review_action("keep", "resume", ""),
        db.review_action("keep", "resume", "")
    );
    assert_ne!(a.is_ok(), b.is_ok());
    for _ in 0..200 {
        if db.review_details("keep").await?["task"]["state"] == "Completed" {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let detail = db.review_details("keep").await?;
    assert_eq!(detail["task"]["state"], "Completed");
    assert_eq!(detail["task"]["hits"], 2);
    assert_eq!(detail["task"]["started"], start);
    assert!(detail["task"]["elapsed"].as_i64().unwrap() >= 234);
    assert_eq!(detail["evidence"][0]["name"], "retained name");
    assert_eq!(detail["evidence"][1]["id"], docs[1]);
    db.remove(&docs[0]).await?;
    assert!(db.review_action("missing", "resume", "").await.is_err());
    assert_eq!(
        db.review_details("missing").await?["task"]["state"],
        "Paused"
    );
    Ok(())
}

#[tokio::test]
async fn review_controls_scoping_and_unicode() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let db = Store::open(dir.path(), &id()).await?;
    let other = Store::open(dir.path(), &id()).await?;
    let cancel = AtomicBool::new(false);
    for i in 0..50 {
        let rec = Record {
            id: id(),
            name: format!("log-{i}"),
            category: "Threat".into(),
            summary: String::new(),
            created: now(),
            bytes: 32,
            sha256: "fixture".into(),
            findings: vec![],
            details: vec![],
            elapsed_ms: 0,
        };
        db.save(&rec, "Việt Nam 🛡\nAlert ID 42\nOK", &cancel)
            .await?;
        if i == 0 {
            let (s, a, b) = db.line_context(&rec.id, 2).await?;
            let data = s.encode_utf16().collect::<Vec<_>>();
            assert!(String::from_utf16(&data[a as usize..b as usize])?.ends_with("Alert ID 42"))
        }
    }
    let spec = Spec {
        name: "Test".into(),
        description: "".into(),
        agents: vec!["Review".into()],
        scope: "Threat".into(),
        terms: "ALERT".into(),
        documents: vec![],
        parent: None,
    };
    let k = db.review_create(spec.clone()).await?;
    db.review_action(&k, "pause", "").await?;
    let j = db.review_create(spec).await?;
    db.review_action(&j, "cancel", "").await?;
    assert!(other.review_list().await?.is_empty());
    assert_eq!(db.review_details(&k).await?["task"]["state"], "Paused");
    db.review_action(&k, "rename", "Điều tra").await?;
    db.review_action(&k, "resume", "").await?;
    db.review_action(&j, "retry", "").await?;
    for _ in 0..200 {
        if db
            .review_list()
            .await?
            .iter()
            .all(|v| v["state"] == "Completed")
        {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let result = db.review_details(&k).await?;
    assert_eq!(result["task"]["name"], "Điều tra");
    assert_eq!(result["task"]["hits"], 50);
    assert_eq!(result["evidence"].as_array().unwrap().len(), 50);
    assert_eq!(db.review_details(&j).await?["task"]["state"], "Completed");
    db.review_action(&k, "archive", "").await?;
    db.review_action(&k, "delete", "").await?;
    assert_eq!(db.review_list().await?.len(), 1);
    assert_eq!(db.records().await?.len(), 50);
    Ok(())
}
