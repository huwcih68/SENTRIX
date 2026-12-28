//! Offline review tasks operate on an immutable set of workspace record IDs.
//! No path, model output or task text is interpreted as a command.
use crate::{Record, Store, id, now};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::Row;
use std::{sync::Arc, time::Instant};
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
        // Invalidate stale workers but preserve the last committed document.
        // Recovery never restarts a job without an explicit user action.
        let mut tx = self.0.begin().await?;
        let keys: Vec<String> = sqlx::query_scalar(
            "UPDATE review_tasks SET state='Paused',run='' WHERE state IN ('Running','Queued')
             OR (state='Paused' AND run<>'') RETURNING id",
        )
        .fetch_all(&mut *tx)
        .await?;
        for k in keys {
            Self::checkpoint_event(
                &mut tx,
                &k,
                "Interrupted · resume from last committed document",
            )
            .await?;
        }
        tx.commit().await?;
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
        self.review_start(&k, false).await?;
        Ok(k)
    }
    pub async fn review_spec(&self, k: &str) -> Result<Spec> {
        let raw: String = sqlx::query_scalar("SELECT spec FROM review_tasks WHERE id=?")
            .bind(k)
            .fetch_one(&self.0)
            .await?;
        Ok(serde_json::from_str(&raw)?)
    }
    fn review_summary(r: sqlx::sqlite::SqliteRow) -> Result<Value> {
        let spec: Spec = serde_json::from_str(r.get("spec"))?;
        Ok(
            json!({"id":r.get::<String,_>("id"),"name":spec.name,"description":spec.description,"agents":spec.agents,"scope":spec.scope,"terms":spec.terms,"parent":spec.parent,"created":r.get::<String,_>("created"),"started":r.get::<Option<String>,_>("started"),"state":r.get::<String,_>("state"),"elapsed":r.get::<i64,_>("elapsed"),"done":r.get::<i64,_>("done"),"total":spec.documents.len(),"hits":r.get::<i64,_>("matches"),"findings":r.get::<i64,_>("findings"),"tokens":0,"cost":0}),
        )
    }
    pub async fn review_list(&self) -> Result<Vec<Value>> {
        let rows=sqlx::query("SELECT id,spec,created,state,started,elapsed,done,matches,findings FROM review_tasks ORDER BY created DESC LIMIT 300").fetch_all(&self.0).await?;
        rows.into_iter().map(Self::review_summary).collect()
    }
    pub async fn review_details(&self, k: &str) -> Result<Value> {
        // Read the summary, items and log from the same SQLite snapshot.
        let mut tx = self.0.begin().await?;
        let row = sqlx::query("SELECT id,spec,created,state,started,elapsed,done,matches,findings FROM review_tasks WHERE id=?")
            .bind(k).fetch_one(&mut *tx).await?;
        let summary = Self::review_summary(row)?;
        let items: Vec<String> =
            sqlx::query_scalar("SELECT result FROM review_items WHERE task=? ORDER BY rowid")
                .bind(k)
                .fetch_all(&mut *tx)
                .await?;
        let entries: Vec<Value> = items
            .iter()
            .map(|s| serde_json::from_str(s))
            .collect::<Result<_, _>>()?;
        let log:Vec<String>=sqlx::query_scalar("SELECT substr(ts,1,19)||' UTC · '||message FROM review_log WHERE task=? ORDER BY id DESC LIMIT 200").bind(k).fetch_all(&mut *tx).await?;
        tx.commit().await?;
        Ok(json!({"task":summary,"evidence":entries,"log":log}))
    }
    async fn checkpoint_event(conn: &mut sqlx::SqliteConnection, k: &str, msg: &str) -> Result<()> {
        sqlx::query("INSERT INTO review_log(task,ts,message) VALUES(?,?,?)")
            .bind(k)
            .bind(now())
            .bind(msg)
            .execute(conn)
            .await?;
        Ok(())
    }
    pub async fn review_action(&self, k: &str, action: &str, name: &str) -> Result<()> {
        let sql = match action {
            "pause" => {
                "UPDATE review_tasks SET state='Paused',run='' WHERE id=? AND state IN ('Running','Queued')"
            }
            "resume" => return self.review_start(k, true).await,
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
                let mut tx = self.0.begin().await?;
                sqlx::query("UPDATE review_tasks SET spec=json_set(spec,'$.name',?) WHERE id=?")
                    .bind(name.trim())
                    .bind(k)
                    .execute(&mut *tx)
                    .await?;
                Self::checkpoint_event(&mut tx, k, "rename").await?;
                tx.commit().await?;
                return Ok(());
            }
            "retry" => return self.review_start(k, false).await,
            _ => anyhow::bail!("Invalid task action"),
        };
        let mut tx = self.0.begin().await?;
        ensure!(
            sqlx::query(sql)
                .bind(k)
                .execute(&mut *tx)
                .await?
                .rows_affected()
                == 1,
            "Task already changed"
        );
        if action != "delete" {
            Self::checkpoint_event(&mut tx, k, action).await?
        }
        sqlx::query("INSERT INTO audit(ts,event) VALUES(?,?)")
            .bind(now())
            .bind(format!("Review {k} · {action}"))
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok(())
    }
    async fn review_start(&self, k: &str, resume: bool) -> Result<()> {
        let mut tx = self.0.begin().await?;
        let run = id();
        let (done, elapsed) = if resume {
            let (raw,done,elapsed,hits,findings): (String,i64,i64,i64,i64) = sqlx::query_as(
                "UPDATE review_tasks SET run=?,state='Queued' WHERE id=? AND state='Paused' AND run=''
                 RETURNING spec,done,elapsed,matches,findings"
            ).bind(&run).bind(k).fetch_optional(&mut *tx).await?.context("Task is not paused")?;
            let spec: Spec = serde_json::from_str(&raw)?;
            let count = usize::try_from(done)?;
            // Each item and its counters were committed together. A deleted
            // source must not be silently skipped after a crash.
            let rows: Vec<(String, i64, i64, bool)> = sqlx::query_as(
                "SELECT i.doc,i.hits,json_array_length(i.result,'$.findings'),
                    json_extract(i.result,'$.sha256')=json_extract(r.payload,'$.sha256')
                 FROM review_items i JOIN records r ON i.doc=r.id
                 WHERE i.task=? ORDER BY i.rowid",
            )
            .bind(k)
            .fetch_all(&mut *tx)
            .await?;
            ensure!(
                elapsed >= 0
                    && count <= spec.documents.len()
                    && rows.len() == count
                    && rows
                        .iter()
                        .zip(&spec.documents)
                        .all(|(r, doc)| &r.0 == doc && r.3)
                    && rows.iter().map(|r| i128::from(r.1)).sum::<i128>() == i128::from(hits)
                    && rows.iter().map(|r| i128::from(r.2)).sum::<i128>() == i128::from(findings),
                "Checkpoint no longer matches evidence. Cancel or duplicate the task"
            );
            Self::checkpoint_event(&mut tx, k, &format!("Resume · {done} documents retained"))
                .await?;
            (count, elapsed)
        } else {
            ensure!(sqlx::query("UPDATE review_tasks SET run=?,state='Queued',started=NULL,elapsed=0,done=0,matches=0,findings=0 WHERE id=? AND (state IN ('Failed','Cancelled','Completed','Archived') OR (state='Queued' AND run=''))").bind(&run).bind(k).execute(&mut *tx).await?.rows_affected()==1,"Already active");
            sqlx::query("DELETE FROM review_items WHERE task=?")
                .bind(k)
                .execute(&mut *tx)
                .await?;
            Self::checkpoint_event(&mut tx, k, "Queued · local index review").await?;
            (0, 0)
        };
        tx.commit().await?;
        let db = self.clone();
        let key = k.to_owned();
        tokio::spawn(async move {
            if db.review_work(&key, &run, done, elapsed).await.is_err() {
                let _ = db.review_finish(&key, &run, false).await;
            }
        });
        Ok(())
    }
    async fn review_finish(&self, k: &str, run: &str, success: bool) -> Result<()> {
        let state = if success { "Completed" } else { "Failed" };
        let mut tx = self.0.begin().await?;
        let changed = sqlx::query("UPDATE review_tasks SET state=?,run='' WHERE id=? AND run=? AND state IN ('Queued','Running')")
            .bind(state).bind(k).bind(run).execute(&mut *tx).await?;
        if changed.rows_affected() == 1 {
            Self::checkpoint_event(
                &mut tx,
                k,
                if success {
                    "Completed"
                } else {
                    "Review failed · check evidence and workspace"
                },
            )
            .await?;
            sqlx::query("INSERT INTO audit(ts,event) VALUES(?,?)")
                .bind(now())
                .bind(format!("Review {k} · {state}"))
                .execute(&mut *tx)
                .await?;
        }
        tx.commit().await?;
        Ok(())
    }
    async fn review_work(&self, k: &str, run: &str, done: usize, prior_ms: i64) -> Result<()> {
        let _permit = CAPACITY.clone().acquire_owned().await?;
        let changed = sqlx::query("UPDATE review_tasks SET started=coalesce(started,?),state='Running' WHERE id=? AND run=? AND state='Queued'")
            .bind(now()).bind(k).bind(run).execute(&self.0).await?;
        if changed.rows_affected() == 0 {
            return Ok(());
        }
        let spec = self.review_spec(k).await?;
        let start = Instant::now();
        for (i, doc) in spec.documents.iter().enumerate().skip(done) {
            let active: bool = sqlx::query_scalar(
                "SELECT EXISTS(SELECT 1 FROM review_tasks WHERE id=? AND run=? AND state='Running')"
            ).bind(k).bind(run).fetch_one(&self.0).await?;
            if !active {
                return Ok(());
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
            let elapsed = prior_ms.saturating_add(start.elapsed().as_millis() as i64);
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
            Self::checkpoint_event(
                &mut tx,
                k,
                &format!(
                    "{} · {} findings · {hits} matches",
                    doc.chars().take(8).collect::<String>(),
                    results.len()
                ),
            )
            .await?;
            tx.commit().await?;
        }
        self.review_finish(k, run, true).await
    }
}
