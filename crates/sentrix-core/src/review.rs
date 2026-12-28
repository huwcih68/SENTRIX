//! Offline review tasks operate on an immutable set of workspace record IDs.
//! No path, model output or task text is interpreted as a command.
use crate::{Record, Store, id, now};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::Row;
use std::{
    sync::Arc,
    time::{Duration, Instant},
};
use tokio::sync::Semaphore;

static CAPACITY: std::sync::LazyLock<Arc<Semaphore>> =
    std::sync::LazyLock::new(|| Arc::new(Semaphore::new(3)));
#[derive(Clone, Serialize, Deserialize)]
pub struct Spec {
    pub name: String,
    pub description: String,
    pub agents: Vec<String>,
    pub scope: String,
    pub terms: String,
    pub documents: Vec<String>,
    pub parent: Option<String>,
}
impl Store {
    pub async fn review_recover(&self) -> Result<()> {
        sqlx::query("UPDATE review_tasks SET state='Failed',run='' WHERE state IN ('Running','Paused','Queued')").execute(&self.0).await?;
        Ok(())
    }
    pub async fn review_create(&self, mut spec: Spec) -> Result<String> {
        spec.name = spec.name.trim().to_owned();
        ensure!(
            !spec.name.is_empty()
                && spec.name.chars().count() <= 80
                && !spec.name.chars().any(char::is_control)
                && spec.description.len() <= 4096
                && spec.terms.len() <= 512,
            "Invalid task"
        );
        ensure!(
            !spec.agents.is_empty() && spec.agents.len() <= 12,
            "Choose 1–12 reviewers"
        );
        let docs = self.records().await?;
        if spec.parent.is_none() {
            spec.documents = docs
                .iter()
                .filter(|r| spec.scope == "All" || r.category == spec.scope || r.id == spec.scope)
                .map(|r| r.id.clone())
                .collect();
        } else {
            spec.documents.retain(|k| docs.iter().any(|r| r.id == *k));
        }
        ensure!(!spec.documents.is_empty(), "No evidence in scope");
        let k = id();
        sqlx::query("INSERT INTO review_tasks(id,spec,created,state) VALUES(?,?,?,'Queued')")
            .bind(&k)
            .bind(serde_json::to_string(&spec)?)
            .bind(now())
            .execute(&self.0)
            .await?;
        self.review_start(&k).await?;
        Ok(k)
    }
    pub async fn review_spec(&self, k: &str) -> Result<Spec> {
        let raw: String = sqlx::query_scalar("SELECT spec FROM review_tasks WHERE id=?")
            .bind(k)
            .fetch_one(&self.0)
            .await?;
        Ok(serde_json::from_str(&raw)?)
    }
    pub async fn review_list(&self) -> Result<Vec<Value>> {
        let rows=sqlx::query("SELECT id,spec,created,state,started,elapsed,done,matches,findings FROM review_tasks ORDER BY created DESC LIMIT 300").fetch_all(&self.0).await?;
        rows.into_iter().map(|r|{
            let spec:Spec=serde_json::from_str(r.get("spec"))?;
            Ok(json!({"id":r.get::<String,_>("id"),"name":spec.name,"description":spec.description,"agents":spec.agents,"scope":spec.scope,"terms":spec.terms,"parent":spec.parent,"created":r.get::<String,_>("created"),"started":r.get::<Option<String>,_>("started"),"state":r.get::<String,_>("state"),"elapsed":r.get::<i64,_>("elapsed"),"done":r.get::<i64,_>("done"),"total":spec.documents.len(),"hits":r.get::<i64,_>("matches"),"findings":r.get::<i64,_>("findings"),"tokens":0,"cost":0}))
        }).collect()
    }
    pub async fn review_details(&self, k: &str) -> Result<Value> {
        let summary = self
            .review_list()
            .await?
            .into_iter()
            .find(|v| v["id"] == k)
            .context("Task not found")?;
        let items: Vec<String> =
            sqlx::query_scalar("SELECT result FROM review_items WHERE task=? ORDER BY rowid")
                .bind(k)
                .fetch_all(&self.0)
                .await?;
        let entries: Vec<Value> = items
            .iter()
            .map(|s| serde_json::from_str(s))
            .collect::<Result<_, _>>()?;
        let log:Vec<String>=sqlx::query_scalar("SELECT substr(ts,1,19)||' UTC · '||message FROM review_log WHERE task=? ORDER BY id DESC LIMIT 200").bind(k).fetch_all(&self.0).await?;
        Ok(json!({"task":summary,"evidence":entries,"log":log}))
    }
    async fn review_event(&self, k: &str, msg: &str) -> Result<()> {
        sqlx::query("INSERT INTO review_log(task,ts,message) VALUES(?,?,?)")
            .bind(k)
            .bind(now())
            .bind(msg)
            .execute(&self.0)
            .await?;
        Ok(())
    }
    pub async fn review_action(&self, k: &str, action: &str, name: &str) -> Result<()> {
        let sql = match action {
            "pause" => {
                "UPDATE review_tasks SET state='Paused' WHERE id=? AND state IN ('Running','Queued')"
            }
            "resume" => "UPDATE review_tasks SET state='Running' WHERE id=? AND state='Paused'",
            "cancel" => {
                "UPDATE review_tasks SET state='Cancelled',run='' WHERE id=? AND state IN ('Running','Paused','Queued')"
            }
            "archive" => {
                "UPDATE review_tasks SET state='Archived' WHERE id=? AND state IN ('Cancelled','Completed','Failed')"
            }
            "delete" => {
                "DELETE FROM review_tasks WHERE id=? AND state IN ('Cancelled','Completed','Failed','Archived')"
            }
            "duplicate" => {
                let mut spec = self.review_spec(k).await?;
                spec.parent = Some(k.into());
                spec.name = format!("{} · copy", spec.name.chars().take(70).collect::<String>());
                self.review_create(spec).await?;
                return Ok(());
            }
            "rename" => {
                ensure!(
                    !name.trim().is_empty()
                        && name.chars().count() <= 80
                        && !name.chars().any(char::is_control),
                    "Invalid name"
                );
                sqlx::query("UPDATE review_tasks SET spec=json_set(spec,'$.name',?) WHERE id=?")
                    .bind(name.trim())
                    .bind(k)
                    .execute(&self.0)
                    .await?;
                return self.review_event(k, "rename").await;
            }
            "retry" => return self.review_start(k).await,
            _ => anyhow::bail!("Invalid task action"),
        };
        ensure!(
            sqlx::query(sql)
                .bind(k)
                .execute(&self.0)
                .await?
                .rows_affected()
                == 1,
            "Task already changed"
        );
        if action != "delete" {
            self.review_event(k, action).await?
        }
        self.log(&format!("Review {k} · {action}")).await
    }
    async fn review_start(&self, k: &str) -> Result<()> {
        let mut tx = self.0.begin().await?;
        let run = id();
        ensure!(sqlx::query("UPDATE review_tasks SET run=?,state='Queued',started=NULL,elapsed=0,done=0,matches=0,findings=0 WHERE id=? AND (state IN ('Failed','Cancelled','Completed','Archived') OR (state='Queued' AND run=''))").bind(&run).bind(k).execute(&mut *tx).await?.rows_affected()==1,"Already active");
        sqlx::query("DELETE FROM review_items WHERE task=?")
            .bind(k)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        let db = self.clone();
        let key = k.to_owned();
        tokio::spawn(async move {
            if db.review_work(&key, &run).await.is_err()
                && let Ok(r) =
                    sqlx::query("UPDATE review_tasks SET state='Failed' WHERE id=? AND run=?")
                        .bind(&key)
                        .bind(&run)
                        .execute(&db.0)
                        .await
                && r.rows_affected() == 1
            {
                let _ = db
                    .review_event(&key, "Review failed · missing or unreadable evidence")
                    .await;
            }
        });
        Ok(())
    }
    async fn review_work(&self, k: &str, run: &str) -> Result<()> {
        let mut permit = None;
        let spec = self.review_spec(k).await?;
        self.review_event(k, "Queued · local index review").await?;
        let mut start = None;
        let mut paused = Duration::ZERO;
        for (i, doc) in spec.documents.iter().enumerate() {
            loop {
                let state: Option<String> =
                    sqlx::query_scalar("SELECT state FROM review_tasks WHERE id=? AND run=?")
                        .bind(k)
                        .bind(run)
                        .fetch_optional(&self.0)
                        .await?;
                match state.as_deref() {
                    Some("Paused") => {
                        permit = None;
                        let t = Instant::now();
                        tokio::time::sleep(Duration::from_millis(180)).await;
                        if start.is_some() {
                            paused += t.elapsed()
                        }
                    }
                    Some("Running" | "Queued") if permit.is_none() => {
                        permit = Some(CAPACITY.clone().acquire_owned().await?);
                    }
                    Some("Running" | "Queued") => break,
                    _ => return Ok(()),
                }
            }
            if start.is_none() {
                sqlx::query("UPDATE review_tasks SET started=?,state=CASE WHEN state='Queued' THEN 'Running' ELSE state END WHERE id=? AND run=?").bind(now()).bind(k).bind(run).execute(&self.0).await?;
                start = Some(Instant::now());
            }
            let raw: String = sqlx::query_scalar("SELECT payload FROM records WHERE id=?")
                .bind(doc)
                .fetch_one(&self.0)
                .await?;
            let r: Record = serde_json::from_str(&raw)?;
            let needle = spec.terms.trim().to_owned();
            let hits = if needle.is_empty() {
                0
            } else {
                let parts: Vec<String> =
                    sqlx::query_scalar("SELECT body FROM chunks WHERE doc=? ORDER BY rowid")
                        .bind(doc)
                        .fetch_all(&self.0)
                        .await?;
                tokio::task::spawn_blocking(move || {
                    parts
                        .concat()
                        .to_lowercase()
                        .matches(&needle.to_lowercase())
                        .count() as i64
                })
                .await?
            };
            let results: Vec<_> = r
                .findings
                .iter()
                .filter(|f| !f.evidence.trim().is_empty())
                .map(|f| &f.id)
                .collect();
            let entry =
                json!({"id":doc,"name":r.name,"sha256":r.sha256,"hits":hits,"findings":results});
            let elapsed = start
                .context("Clock")?
                .elapsed()
                .saturating_sub(paused)
                .as_millis() as i64;
            let mut tx = self.0.begin().await?;
            let changed=sqlx::query("UPDATE review_tasks SET done=?,elapsed=?,matches=matches+?,findings=findings+? WHERE id=? AND run=?").bind((i+1) as i64).bind(elapsed).bind(hits).bind(results.len() as i64).bind(k).bind(run).execute(&mut *tx).await?;
            if changed.rows_affected() == 0 {
                return Ok(());
            }
            sqlx::query("INSERT INTO review_items VALUES(?,?,?,?)")
                .bind(k)
                .bind(doc)
                .bind(hits)
                .bind(entry.to_string())
                .execute(&mut *tx)
                .await?;
            tx.commit().await?;
            self.review_event(
                k,
                &format!(
                    "{} · {} findings · {hits} matches",
                    doc.chars().take(8).collect::<String>(),
                    results.len()
                ),
            )
            .await?;
        }
        if sqlx::query("UPDATE review_tasks SET state='Completed' WHERE id=? AND run=?")
            .bind(k)
            .bind(run)
            .execute(&self.0)
            .await?
            .rows_affected()
            == 1
        {
            self.review_event(k, "Completed").await?;
            self.log(&format!("Review {k} · Completed")).await?;
        }
        Ok(())
    }
}
