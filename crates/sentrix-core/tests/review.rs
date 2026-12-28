use anyhow::Result;
use sentrix_core::{Record, Store, id, now, review::Spec};
use std::sync::atomic::AtomicBool;
use std::time::Duration;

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
