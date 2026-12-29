use crate::{InputError, Record, STATES, id, now};
use anyhow::{Result, ensure};
use sentrix_llm::Message;
use sqlx::{
    SqlitePool,
    sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions},
};
use std::{
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
};
#[derive(Clone)]
pub struct Store(pub(crate) SqlitePool);

fn terms(s: &str) -> impl Iterator<Item = String> + '_ {
    s.split(|c: char| !c.is_alphanumeric())
        .filter(|t| !t.is_empty())
        .take(512)
        .map(|s| s.chars().take(64).collect::<String>().to_lowercase())
}
// Compact signed-free bag of words. This is a lexical vector, not a learned embedding.
fn vector(s: &str) -> Vec<u8> {
    let mut v = vec![0u8; 256];
    for t in terms(s) {
        let i = t.bytes().fold(2166136261u32, |h, b| {
            (h ^ u32::from(b)).wrapping_mul(16777619)
        }) as usize
            % 256;
        v[i] = v[i].saturating_add(1);
    }
    v
}
fn cosine(a: &[u8], b: &[u8]) -> f64 {
    let dot = |x: &[u8], y: &[u8]| {
        x.iter()
            .zip(y)
            .map(|(&i, &j)| f64::from(i) * f64::from(j))
            .sum::<f64>()
    };
    dot(a, b) / (dot(a, a) * dot(b, b)).sqrt().max(1.0)
}
impl Store {
    pub async fn open(dir: &Path, workspace: &str) -> Result<Self> {
        let parsed = uuid::Uuid::parse_str(workspace)?;
        ensure!(parsed.to_string() == workspace, "Invalid workspace");
        tokio::fs::create_dir_all(dir).await?;
        let path = dir.join(format!("{workspace}.sqlite"));
        if let Ok(m) = tokio::fs::symlink_metadata(&path).await {
            ensure!(m.is_file(), InputError::Path)
        }
        let pool = SqlitePoolOptions::new()
            .max_connections(3)
            .connect_with(
                SqliteConnectOptions::new()
                    .filename(path)
                    .create_if_missing(true)
                    .journal_mode(SqliteJournalMode::Wal)
                    .foreign_keys(true),
            )
            .await?;
        crate::backup::migrate(&pool, dir, workspace).await?;
        Ok(Self(pool))
    }
    /// Wait for all SQLite connections to release Windows file handles.
    pub async fn close(self) {
        self.0.close().await;
    }
    pub async fn pref(&self, k: &str) -> Result<Option<String>> {
        Ok(sqlx::query_scalar("SELECT v FROM preferences WHERE k=?")
            .bind(k)
            .fetch_optional(&self.0)
            .await?)
    }
    /// Publish the selected profile and offline flag in one SQLite statement.
    pub async fn save_provider(&self, p: &sentrix_llm::Provider, offline: bool) -> Result<()> {
        p.validate()?;
        let value = serde_json::to_string(p)?;
        sqlx::query(
            "INSERT OR REPLACE INTO preferences(k,v) VALUES (?,?),('provider',?),('offline',?)",
        )
        .bind(format!("provider:{}", p.route()))
        .bind(&value)
        .bind(&value)
        .bind(offline.to_string())
        .execute(&self.0)
        .await?;
        Ok(())
    }

    pub async fn provider_routes(&self) -> Result<Vec<String>> {
        Ok(sqlx::query_scalar(
            "SELECT substr(k,10) FROM preferences WHERE k GLOB 'provider:*' ORDER BY k LIMIT 64",
        )
        .fetch_all(&self.0)
        .await?)
    }

    pub async fn set(&self, k: &str, v: &str) -> Result<()> {
        sqlx::query("INSERT OR REPLACE INTO preferences VALUES(?,?)")
            .bind(k)
            .bind(v)
            .execute(&self.0)
            .await?;
        Ok(())
    }
    pub async fn log(&self, event: &str) -> Result<()> {
        sqlx::query("INSERT INTO audit(ts,event) VALUES(?,?)")
            .bind(now())
            .bind(event)
            .execute(&self.0)
            .await?;
        Ok(())
    }
    pub async fn events(&self) -> Result<Vec<String>> {
        Ok(sqlx::query_scalar(
            "SELECT substr(ts,1,19)||' UTC   '||event FROM audit ORDER BY id DESC LIMIT 200",
        )
        .fetch_all(&self.0)
        .await?)
    }
    pub async fn save(&self, r: &Record, text: &str, cancel: &AtomicBool) -> Result<()> {
        self.save_indexed(r, text, cancel, None, None).await
    }
    /// Backfill an older record only after the selected file was hashed again.
    pub async fn attach_snapshot(
        &self,
        r: &Record,
        s: &crate::exposure::Snapshot,
        path: Option<&Path>,
    ) -> Result<bool> {
        let result=sqlx::query("INSERT INTO exposure_snapshots(record_id,sha256,source_path,observations) SELECT id,?,?,? FROM records WHERE id=? AND json_extract(payload,'$.sha256')=? ON CONFLICT DO NOTHING")
            .bind(&r.sha256).bind(path.and_then(Path::to_str)).bind(serde_json::to_string(s)?).bind(&r.id).bind(&r.sha256).execute(&self.0).await?;
        Ok(result.rows_affected() == 1)
    }
    pub async fn snapshot_groups(&self) -> Result<Vec<(String, String, String)>> {
        Ok(sqlx::query_as("SELECT record_id,COALESCE(json_extract(observations,'$.session'),''),substr(records.created,1,10) FROM exposure_snapshots JOIN records ON records.id=record_id ORDER BY records.created DESC LIMIT 1000").fetch_all(&self.0).await?)
    }
    pub async fn snapshot_ids(&self) -> Result<Vec<String>> {
        Ok(sqlx::query_scalar("SELECT record_id FROM exposure_snapshots JOIN records ON record_id=records.id ORDER BY records.created DESC LIMIT 1000").fetch_all(&self.0).await?)
    }
    pub async fn source_path(&self, id: &str) -> Result<Option<String>> {
        Ok(sqlx::query_scalar("SELECT source_path FROM exposure_snapshots WHERE record_id=? AND source_path IS NOT NULL").bind(id).fetch_optional(&self.0).await?)
    }
    pub async fn snapshot(&self, id: &str) -> Result<Option<crate::exposure::Snapshot>> {
        let raw: Option<String> =
            sqlx::query_scalar("SELECT observations FROM exposure_snapshots WHERE record_id=?")
                .bind(id)
                .fetch_optional(&self.0)
                .await?;
        Ok(raw.map(|s| serde_json::from_str(&s)).transpose()?)
    }
    pub async fn save_indexed(
        &self,
        r: &Record,
        text: &str,
        cancel: &AtomicBool,
        snapshot: Option<&crate::exposure::Snapshot>,
        path: Option<&Path>,
    ) -> Result<()> {
        let encoded = snapshot.map(serde_json::to_string).transpose()?;
        let mut tx = self.0.begin().await?;
        sqlx::query("INSERT INTO records VALUES(?,?,?)")
            .bind(&r.id)
            .bind(serde_json::to_string(r)?)
            .bind(&r.created)
            .execute(&mut *tx)
            .await?;
        if let Some(encoded) = encoded {
            sqlx::query("INSERT INTO exposure_snapshots(record_id,sha256,source_path,observations) VALUES(?,?,?,?)").bind(&r.id).bind(&r.sha256).bind(path.and_then(Path::to_str)).bind(encoded).execute(&mut *tx).await?;
        }
        let mut chars = text.chars();
        for seq in 1..=8192 {
            ensure!(!cancel.load(Ordering::Relaxed), InputError::Cancelled);
            let chunk: String = chars.by_ref().take(2048).collect();
            if chunk.is_empty() {
                break;
            }
            let row = sqlx::query("INSERT INTO chunks(doc,seq,body) VALUES(?,?,?)")
                .bind(&r.id)
                .bind(seq)
                .bind(&chunk)
                .execute(&mut *tx)
                .await?
                .last_insert_rowid();
            sqlx::query("INSERT INTO vectors VALUES(?,?)")
                .bind(row)
                .bind(vector(&chunk))
                .execute(&mut *tx)
                .await?;
        }
        sqlx::query("INSERT INTO audit(ts,event) VALUES(?,?)")
            .bind(now())
            .bind(format!(
                "{} · {} · {} findings · {} ms",
                r.category,
                r.id,
                r.findings.len(),
                r.elapsed_ms
            ))
            .execute(&mut *tx)
            .await?;
        ensure!(!cancel.load(Ordering::Relaxed), InputError::Cancelled);
        tx.commit().await?;
        Ok(())
    }
    pub async fn remove(&self, id: &str) -> Result<()> {
        let mut tx = self.0.begin().await?;
        for q in [
            "DELETE FROM vectors WHERE row_id IN (SELECT rowid FROM chunks WHERE doc=?)",
            "DELETE FROM chunks WHERE doc=?",
            "DELETE FROM records WHERE id=?",
        ] {
            sqlx::query(q).bind(id).execute(&mut *tx).await?;
        }
        tx.commit().await?;
        self.log("Document removed").await
    }
    pub async fn records(&self) -> Result<Vec<Record>> {
        let rows: Vec<String> =
            sqlx::query_scalar("SELECT payload FROM records ORDER BY created DESC LIMIT 1000")
                .fetch_all(&self.0)
                .await?;
        rows.into_iter()
            .map(|s| Ok(serde_json::from_str(&s)?))
            .collect()
    }
    /// Read the existing audit format without relying on the global 200-event window.
    pub async fn finding_history(&self, finding: &str) -> Result<Vec<(String, String)>> {
        let prefix = format!("Finding {finding} → ");
        let mut query = sqlx::QueryBuilder::new("SELECT ts, event FROM audit WHERE event IN (");
        let mut events = query.separated(", ");
        for state in STATES {
            events.push_bind(format!("{prefix}{state}"));
        }
        query.push(") ORDER BY id DESC LIMIT 50");
        let rows: Vec<(String, String)> = query.build_query_as().fetch_all(&self.0).await?;
        Ok(rows
            .into_iter()
            .filter_map(|(ts, event)| {
                event
                    .strip_prefix(&prefix)
                    .map(|state| (ts, state.to_owned()))
            })
            .collect())
    }
    pub async fn status(&self, doc: &str, finding: &str, status: &str) -> Result<()> {
        ensure!(STATES.contains(&status), "Invalid status");
        let mut tx = self.0.begin().await?;
        let s: String = sqlx::query_scalar("SELECT payload FROM records WHERE id=?")
            .bind(doc)
            .fetch_one(&mut *tx)
            .await?;
        let mut r: Record = serde_json::from_str(&s)?;
        let f = r
            .findings
            .iter_mut()
            .find(|f| f.id == finding)
            .ok_or(anyhow::anyhow!("Unknown finding"))?;
        f.status = status.into();
        sqlx::query("UPDATE records SET payload=? WHERE id=?")
            .bind(serde_json::to_string(&r)?)
            .bind(doc)
            .execute(&mut *tx)
            .await?;
        sqlx::query("INSERT INTO audit(ts,event) VALUES(?,?)")
            .bind(now())
            .bind(format!("Finding {finding} → {status}"))
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok(())
    }
    pub async fn read(&self, doc: &str) -> Result<String> {
        let rows: Vec<String> =
            sqlx::query_scalar("SELECT body FROM chunks WHERE doc=? ORDER BY rowid LIMIT 64")
                .bind(doc)
                .fetch_all(&self.0)
                .await?;
        Ok(rows.join(""))
    }
    pub async fn search(&self, q: &str) -> Result<Vec<(String, String)>> {
        let query = terms(q)
            .take(16)
            .map(|t| format!("\"{t}\""))
            .collect::<Vec<_>>()
            .join(" OR ");
        if query.is_empty() {
            return Ok(vec![]);
        }
        let rows:Vec<(String,String,Vec<u8>)>=sqlx::query_as("SELECT doc||'#'||seq,body,weights FROM chunks JOIN vectors ON chunks.rowid=vectors.row_id WHERE chunks MATCH ? ORDER BY rank LIMIT 64").bind(query).fetch_all(&self.0).await?;
        let v = vector(q);
        let mut ranked = rows
            .into_iter()
            .enumerate()
            .map(|(i, (citation, body, w))| (cosine(&v, &w) + 1.0 / (i + 2) as f64, citation, body))
            .collect::<Vec<_>>();
        ranked.sort_by(|a, b| b.0.total_cmp(&a.0));
        Ok(ranked
            .into_iter()
            .take(20)
            .map(|(_, c, b)| (c, b))
            .collect())
    }
    pub async fn new_chat(&self, title: &str) -> Result<String> {
        let k = id();
        sqlx::query("INSERT INTO chats(id,title,updated) VALUES(?,?,?)")
            .bind(&k)
            .bind(title)
            .bind(now())
            .execute(&self.0)
            .await?;
        Ok(k)
    }
    pub async fn chats(&self) -> Result<Vec<(String, String, bool)>> {
        Ok(sqlx::query_as(
            "SELECT id,title,pinned FROM chats ORDER BY pinned DESC,updated DESC LIMIT 500",
        )
        .fetch_all(&self.0)
        .await?)
    }
    pub async fn edit_chat(&self, k: &str, op: &str, title: &str) -> Result<()> {
        let query = match op {
            "pin" => sqlx::query("UPDATE chats SET pinned=1-pinned WHERE id=?"),
            "rename" => sqlx::query("UPDATE chats SET title=? WHERE id=?").bind(title),
            "delete" => sqlx::query("DELETE FROM chats WHERE id=?"),
            _ => anyhow::bail!("Unknown action"),
        };
        query.bind(k).execute(&self.0).await?;
        Ok(())
    }
    pub async fn push(&self, k: &str, role: &str, body: &str, tokens: u64) -> Result<()> {
        let mut tx = self.0.begin().await?;
        sqlx::query("INSERT INTO messages(chat,role,body,tokens) VALUES(?,?,?,?)")
            .bind(k)
            .bind(role)
            .bind(body)
            .bind(tokens as i64)
            .execute(&mut *tx)
            .await?;
        sqlx::query("UPDATE chats SET updated=? WHERE id=?")
            .bind(now())
            .bind(k)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok(())
    }
    pub async fn messages(&self, k: &str) -> Result<Vec<Message>> {
        let rows: Vec<(String, String)> = sqlx::query_as(
            "SELECT role,body FROM messages WHERE chat=? ORDER BY id DESC LIMIT 100",
        )
        .bind(k)
        .fetch_all(&self.0)
        .await?;
        Ok(rows
            .into_iter()
            .rev()
            .map(|(role, content)| Message { role, content })
            .collect())
    }
    pub async fn usage(&self) -> Result<i64> {
        Ok(
            sqlx::query_scalar("SELECT coalesce(sum(tokens),0) FROM messages")
                .fetch_one(&self.0)
                .await?,
        )
    }
    pub async fn rules(&self) -> Result<Vec<(String, String)>> {
        Ok(sqlx::query_as("SELECT kind,body FROM rules ORDER BY rowid")
            .fetch_all(&self.0)
            .await?)
    }
    pub async fn add_rule(&self, kind: &str, body: &str) -> Result<()> {
        let mut rows = self.rules().await?;
        ensure!(body.len() <= 65536 && rows.len() < 128, "Rule limit");
        rows.push((kind.into(), body.into()));
        crate::ingest::load_rules(&rows)?;
        sqlx::query("INSERT INTO rules VALUES(?,?,?)")
            .bind(id())
            .bind(kind)
            .bind(body)
            .execute(&self.0)
            .await?;
        self.log("Rule added").await
    }
    pub async fn remove_rule(&self, idx: i64) -> Result<()> {
        sqlx::query(
            "DELETE FROM rules WHERE id=(SELECT id FROM rules ORDER BY rowid LIMIT 1 OFFSET ?)",
        )
        .bind(idx)
        .execute(&self.0)
        .await?;
        self.log("Rule removed").await
    }
}

impl Store {
    /// Chunks split Unicode text at arbitrary positions. Rejoin before counting lines.
    pub async fn line_context(&self, doc: &str, line: usize) -> Result<(String, i32, i32)> {
        ensure!(line > 0, "Invalid line");
        let parts: Vec<String> =
            sqlx::query_scalar("SELECT body FROM chunks WHERE doc=? ORDER BY rowid")
                .bind(doc)
                .fetch_all(&self.0)
                .await?;
        let text = parts.concat();
        let mut body = String::new();
        let mut range = None;
        for (i, s) in text
            .lines()
            .enumerate()
            .skip(line.saturating_sub(4))
            .take(7)
        {
            let a = body.encode_utf16().count() as i32;
            body.push_str(&format!("{:>6}   {}\n", i + 1, s));
            if i + 1 == line {
                range = Some((a, body.encode_utf16().count() as i32 - 1))
            }
        }
        let (a, b) = range.ok_or_else(|| anyhow::anyhow!("Line unavailable"))?;
        Ok((body, a, b))
    }
}
