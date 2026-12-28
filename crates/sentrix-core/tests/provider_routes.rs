use anyhow::Result;
use sentrix_core::{Store, id};
use sentrix_llm::Provider;

#[tokio::test]
async fn profiles_survive_restart_and_stay_in_their_workspace() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let space = id();
    let db = Store::open(dir.path(), &space).await?;
    let mut p = Provider {
        model: "first".into(),
        ..Provider::default()
    };
    db.save_provider(&p, true).await?;
    p.slot = 1;
    p.model = "second".into();
    db.save_provider(&p, false).await?;
    p.slot = 8;
    assert!(db.save_provider(&p, true).await.is_err());
    drop(db);
    let db = Store::open(dir.path(), &space).await?;
    assert_eq!(db.provider_routes().await?, ["Ollama", "Ollama #2"]);
    assert_eq!(db.pref("offline").await?.as_deref(), Some("false"));
    for (key, model) in [
        ("provider", "second"),
        ("provider:Ollama", "first"),
        ("provider:Ollama #2", "second"),
    ] {
        let p: Provider = serde_json::from_str(&db.pref(key).await?.unwrap())?;
        assert_eq!(p.model, model);
    }
    let other = Store::open(dir.path(), &id()).await?;
    assert!(other.provider_routes().await?.is_empty());
    Ok(())
}
