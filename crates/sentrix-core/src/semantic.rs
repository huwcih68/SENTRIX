//! Explicit local indexing. No background fetches, model downloads, or provider
//! fallback. The UI is responsible for obtaining consent before either operation.
//! Each committed batch is resumable; changing the model replaces that batch.
//!
//! Only the fixed numeric loopback endpoint receives data. Index requests carry
//! the selected model and up to eight complete text chunks at a time. Searches
//! send the query only when the selected workspace already has a matching index.
//! Use a trusted Ollama instance with cloud features disabled. A local process
//! or a renamed model could forward data despite the endpoint restriction.
//!
//! Up to 4,096 chunks are indexed per workspace, at most 4,096 f32 components
//! per vector. This caps raw embedding storage at 64 MiB, excluding SQLite
//! overhead. The query scans blocks of 64 normalized vectors, fuses the top 20
//! positive cosine matches with up to 20 lexical matches, and returns at most
//! 20 source citations. Chunks added later require another explicit index run.
//! The 300-second index deadline preserves completed batches. On model errors
//! callers should surface the error and offer the independent offline search.
//!
//! [Embedding API](https://docs.ollama.com/api/embed) and
//! [Ollama cloud settings](https://docs.ollama.com/cloud).
use crate::{InputError, Store};
use anyhow::{Result, anyhow, ensure};
use reqwest::{Client, redirect::Policy};
use serde::Deserialize;
use serde_json::json;
use std::{
    collections::BTreeMap,
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};
use tokio::time::{sleep, timeout};

const PORT: u16 = 11434;
const MAX_ROWS: i64 = 4096;
const BATCH: i64 = 8;

fn check_model(model: &str) -> Result<()> {
    let lower = model.to_ascii_lowercase();
    ensure!(
        (1..=128).contains(&model.len())
            && !lower.contains("cloud")
            && !lower.contains("..")
            && model.split(':').count() <= 2
            && model.split(':').all(|segment| segment
                .starts_with(|c: char| c.is_ascii_alphanumeric())
                && segment
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))),
        "Use a local Ollama model name, optionally followed by a tag"
    );
    Ok(())
}

async fn bounded<T>(
    cancel: &AtomicBool,
    seconds: u64,
    job: impl Future<Output = Result<T>>,
) -> Result<T> {
    let stop = async {
        while !cancel.load(Ordering::Relaxed) {
            sleep(Duration::from_millis(40)).await;
        }
    };
    tokio::select! {
        biased;
        _=stop=>Err(InputError::Cancelled.into()),
        r=timeout(Duration::from_secs(seconds),job)=>r.map_err(|_|anyhow!("Local embedding deadline exceeded"))?
    }
}

struct Local {
    client: Client,
    port: u16,
}

#[derive(Deserialize)]
struct Reply {
    embeddings: Vec<Vec<f32>>,
}

impl Local {
    fn new() -> Result<Self> {
        let client = Client::builder()
            .no_proxy()
            .redirect(Policy::none())
            .connect_timeout(Duration::from_secs(2))
            .timeout(Duration::from_secs(45))
            .build()?;
        Ok(Self { client, port: PORT })
    }

    async fn vectors(&self, model: &str, input: &[&str]) -> Result<Vec<Vec<f32>>> {
        ensure!(
            !input.is_empty()
                && input.len() <= BATCH as usize
                && input.iter().all(|s| s.len() <= 8192),
            "Embedding input exceeds limit"
        );
        let mut response = self
            .client
            .post(format!("http://127.0.0.1:{}/api/embed", self.port))
            .json(&json!({"model":model,"input":input,"truncate":false}))
            .send()
            .await
            .map_err(|_| anyhow!("Local Ollama unavailable or timed out"))?;
        ensure!(
            response.status().is_success(),
            "Local Ollama HTTP {}",
            response.status().as_u16()
        );
        let mut data = Vec::new();
        while let Some(chunk) = response
            .chunk()
            .await
            .map_err(|_| anyhow!("Incomplete embedding response"))?
        {
            ensure!(
                data.len() + chunk.len() <= 1_048_576,
                "Embedding response too large"
            );
            data.extend_from_slice(&chunk);
        }
        let Reply { mut embeddings } =
            serde_json::from_slice(&data).map_err(|_| anyhow!("Invalid embedding JSON"))?;
        ensure!(embeddings.len() == input.len(), "Wrong number of vectors");
        let dimensions = embeddings[0].len();
        ensure!(
            (1..=4096).contains(&dimensions),
            "Unsupported vector dimensions"
        );
        for v in &mut embeddings {
            let norm = v.iter().map(|&x| f64::from(x).powi(2)).sum::<f64>().sqrt();
            ensure!(
                v.len() == dimensions && norm.is_finite() && norm > 0.0,
                "Invalid embedding vector"
            );
            for x in v {
                *x = (f64::from(*x) / norm) as f32;
            }
        }
        Ok(embeddings)
    }
}

impl Store {
    /// Return the number of newly embedded chunks after explicit operator approval.
    pub async fn embed_local(&self, model: &str, cancel: &AtomicBool) -> Result<usize> {
        check_model(model)?;
        bounded(cancel, 300, self.index_local(&Local::new()?, model, cancel)).await
    }

    async fn index_local(&self, local: &Local, model: &str, cancel: &AtomicBool) -> Result<usize> {
        let total: i64 = sqlx::query_scalar("SELECT count(*) FROM vectors")
            .fetch_one(&self.0)
            .await?;
        ensure!(
            total <= MAX_ROWS,
            "Local index limited to 4096 chunks. Use a smaller workspace"
        );
        let mut indexed = 0;
        let mut after = 0i64;
        while indexed < MAX_ROWS {
            ensure!(!cancel.load(Ordering::Relaxed), InputError::Cancelled);
            let rows: Vec<(i64, String, String)> = sqlx::query_as(
                "SELECT c.rowid,c.doc,c.body FROM chunks c
                 LEFT JOIN semantic_vectors s ON s.row_id=c.rowid
                 WHERE c.rowid>? AND (s.model IS NULL OR s.model<>?) ORDER BY c.rowid LIMIT ?",
            )
            .bind(after)
            .bind(model)
            .bind(BATCH.min(MAX_ROWS - indexed))
            .fetch_all(&self.0)
            .await?;
            if rows.is_empty() {
                break;
            }
            let input = rows.iter().map(|r| r.2.as_str()).collect::<Vec<_>>();
            let computed = local.vectors(model, &input).await?;
            let mut tx = self.0.begin().await?;
            let previous: Option<i64> =
                sqlx::query_scalar("SELECT dimensions FROM semantic_vectors WHERE model=? LIMIT 1")
                    .bind(model)
                    .fetch_optional(&mut *tx)
                    .await?;
            ensure!(
                previous.is_none_or(|n| n == computed[0].len() as i64),
                "Model dimensions changed"
            );
            for ((row, doc, body), vector) in rows.into_iter().zip(computed) {
                ensure!(!cancel.load(Ordering::Relaxed), InputError::Cancelled);
                let blob: Vec<_> = vector.iter().flat_map(|x| x.to_le_bytes()).collect();
                // Recheck ownership and bytes after HTTP, since FTS can reuse row IDs.
                let result = sqlx::query(
                    "INSERT OR REPLACE INTO semantic_vectors(row_id,model,dimensions,embedding)
                    SELECT rowid,?,?,? FROM chunks WHERE rowid=? AND doc=? AND body=?",
                )
                .bind(model)
                .bind(vector.len() as i64)
                .bind(blob)
                .bind(row)
                .bind(doc)
                .bind(body)
                .execute(&mut *tx)
                .await?;
                ensure!(
                    result.rows_affected() == 1,
                    "Source changed during indexing"
                );
                after = row;
                indexed += 1;
            }
            tx.commit().await?;
        }
        self.log(&format!("Local embeddings updated · {indexed} chunks"))
            .await?;
        Ok(indexed as usize)
    }

    /// Fuse lexical and semantic hits by reciprocal rank. A workspace without a
    /// matching index remains searchable without sending the query to Ollama.
    pub async fn hybrid_search(
        &self,
        query: &str,
        model: &str,
        cancel: &AtomicBool,
    ) -> Result<Vec<(String, String)>> {
        check_model(model)?;
        ensure!(query.len() <= 8192, "Search query exceeds limit");
        bounded(
            cancel,
            20,
            self.search_local(&Local::new()?, query, model, cancel),
        )
        .await
    }

    async fn search_local(
        &self,
        local: &Local,
        query: &str,
        model: &str,
        cancel: &AtomicBool,
    ) -> Result<Vec<(String, String)>> {
        let lexical = self.search(query).await?;
        let count: i64 = sqlx::query_scalar("SELECT count(*) FROM semantic_vectors WHERE model=?")
            .bind(model)
            .fetch_one(&self.0)
            .await?;
        if count == 0 || query.trim().is_empty() {
            return Ok(lexical);
        }
        ensure!(count <= MAX_ROWS, "Embedding index exceeds limit");
        let q = &local.vectors(model, &[query]).await?[0];
        let mut semantic = Vec::new();
        let mut after = 0i64;
        while semantic.len() < count as usize {
            ensure!(!cancel.load(Ordering::Relaxed), InputError::Cancelled);
            let rows:Vec<(i64,String,Vec<u8>)>=sqlx::query_as(
                "SELECT s.row_id,c.doc||'#'||c.seq,s.embedding FROM semantic_vectors s
                 JOIN chunks c ON c.rowid=s.row_id WHERE s.model=? AND s.row_id>? ORDER BY s.row_id LIMIT 64")
                 .bind(model).bind(after).fetch_all(&self.0).await?;
            if rows.is_empty() {
                break;
            }
            for (row, citation, bytes) in rows {
                ensure!(
                    bytes.len() == q.len() * 4,
                    "Mismatched embedding dimensions"
                );
                let score: f32 = q
                    .iter()
                    .zip(bytes.as_chunks::<4>().0)
                    .map(|(a, b)| a * f32::from_le_bytes(*b))
                    .sum();
                ensure!(score.is_finite(), "Invalid stored embedding");
                semantic.push((score, row, citation));
                after = row;
            }
        }
        semantic.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut hits = BTreeMap::new();
        let weight = |rank: usize| 1.0 / (61.0 + rank as f64);
        for (rank, (key, body)) in lexical.into_iter().enumerate() {
            hits.insert(key, (weight(rank), body));
        }
        for (rank, (score, row, key)) in semantic.into_iter().take(20).enumerate() {
            if score <= 0.0 {
                break;
            }
            if let Some((total, _)) = hits.get_mut(&key) {
                *total += weight(rank);
                continue;
            }
            let body: Option<String> =
                sqlx::query_scalar("SELECT body FROM chunks WHERE rowid=? AND doc||'#'||seq=?")
                    .bind(row)
                    .bind(&key)
                    .fetch_optional(&self.0)
                    .await?;
            if let Some(text) = body {
                hits.insert(key, (weight(rank), text));
            }
        }
        let mut hits = hits.into_iter().collect::<Vec<_>>();
        hits.sort_by(|(_, a), (_, b)| b.0.total_cmp(&a.0));
        Ok(hits
            .into_iter()
            .take(20)
            .map(|(key, (_, body))| (key, body))
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Record, id, now};
    use serde_json::Value;
    use sqlx::sqlite::SqlitePoolOptions;
    use tokio::{
        io::{AsyncReadExt, AsyncWriteExt},
        net::TcpListener,
    };

    async fn mock(
        replies: &'static [&'static str],
    ) -> Result<(Local, tokio::task::JoinHandle<Result<Vec<Value>>>)> {
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let local = Local {
            port: listener.local_addr()?.port(),
            ..Local::new()?
        };
        let server = tokio::spawn(async move {
            let mut requests = Vec::new();
            for reply in replies {
                let (mut stream, _) = listener.accept().await?;
                let mut request = Vec::new();
                let mut buf = [0; 4096];
                loop {
                    let n = stream.read(&mut buf).await?;
                    ensure!(n > 0 && request.len() < 131072, "invalid request");
                    request.extend_from_slice(&buf[..n]);
                    let Some(end) = request.windows(4).position(|w| w == b"\r\n\r\n") else {
                        continue;
                    };
                    let headers = std::str::from_utf8(&request[..end])?.to_ascii_lowercase();
                    ensure!(
                        headers.starts_with("post /api/embed http/")
                            && !headers.contains("authorization:"),
                        "wrong route"
                    );
                    let len = headers
                        .lines()
                        .find_map(|line| line.strip_prefix("content-length: "))
                        .ok_or_else(|| anyhow!("missing body"))?
                        .parse::<usize>()?;
                    if request.len() >= end + 4 + len {
                        requests.push(serde_json::from_slice(&request[end + 4..end + 4 + len])?);
                        break;
                    }
                }
                let status = if reply.is_empty() {
                    "307 Redirect\r\nLocation: http://127.0.0.1:1/"
                } else {
                    "200 OK"
                };
                let raw = format!(
                    "HTTP/1.1 {status}\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{reply}",
                    reply.len()
                );
                stream.write_all(raw.as_bytes()).await?;
            }
            Ok(requests)
        });
        Ok((local, server))
    }

    #[tokio::test]
    async fn local_index_resumes_finds_synonyms_and_deletes_embeddings() -> Result<()> {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await?;
        sqlx::migrate!("../../migrations").run(&pool).await?;
        let db = Store(pool);
        let flag = AtomicBool::new(false);
        let model = "local-embed:latest";
        let doc = Record {
            id: id(),
            name: "notes.txt".into(),
            sha256: String::new(),
            bytes: 0,
            category: "Knowledge".into(),
            summary: String::new(),
            created: now(),
            details: vec![],
            findings: vec![],
            elapsed_ms: 0,
        };
        db.save(&doc, "đăng nhập", &flag).await?;
        let (local, server) =
            mock(&[r#"{"embeddings":[[3,4]]}"#, r#"{"embeddings":[[6,8]]}"#]).await?;
        assert_eq!(db.index_local(&local, model, &flag).await?, 1);
        assert_eq!(db.index_local(&local, model, &flag).await?, 0);
        assert!(db.search("authentication").await?.is_empty());
        let hits = db
            .search_local(&local, "authentication", model, &flag)
            .await?;
        assert_eq!(hits, [(format!("{}#1", doc.id), "đăng nhập".into())]);
        let requests = server.await??;
        assert_eq!(
            requests[0],
            json!({"model":model,"input":["đăng nhập"],"truncate":false})
        );
        assert_eq!(requests[1]["input"][0], "authentication");
        db.remove(&doc.id).await?;
        let n: i64 = sqlx::query_scalar("SELECT count(*) FROM semantic_vectors")
            .fetch_one(&db.0)
            .await?;
        assert_eq!(n, 0);
        Ok(())
    }

    #[tokio::test]
    async fn rejects_redirect_bad_shape_and_zero_vectors() -> Result<()> {
        let (local, server) = mock(&[
            "",
            r#"{"embeddings":[]}"#,
            r#"{"embeddings":[[0,0]]}"#,
            r#"{"embeddings":[[1],[2,3]]}"#,
        ])
        .await?;
        let err = local
            .vectors("local", &["x"])
            .await
            .unwrap_err()
            .to_string();
        assert!(err.contains("307"));
        assert!(local.vectors("local", &["x"]).await.is_err());
        assert!(local.vectors("local", &["x"]).await.is_err());
        assert!(local.vectors("local", &["x", "y"]).await.is_err());
        assert_eq!(server.await??.len(), 4);
        Ok(())
    }
}
