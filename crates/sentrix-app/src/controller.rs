use super::*;
use crate::view::{Item, chat_body};
use std::io::Write;
use tokio::task::spawn_blocking;
struct Pending {
    agent: String,
    user_text: String,
    provider: Provider,
    question: String,
    role: usize,
    snippets: Vec<(String, String)>,
    history: Vec<Message>,
    chat: String,
}
pub struct Controller {
    path: PathBuf,
    pub staged: Vec<PathBuf>,
    config: Config,
    pub db: Store,
    pub packets: packets::Workspace,
    pub ui: Ui,
    pub cancel: Arc<AtomicBool>,
    pub pause: Arc<AtomicBool>,
    pub semantic: Option<String>,
    pub records: Vec<Record>,
    pub results: Vec<(String, String)>,
    pub doc: String,
    pub finding: String,
    pub chat: String,
    pub provider: Provider,
    offline: bool,
    pending: Option<Pending>,
    visited: std::collections::HashSet<String>,
}
pub(crate) async fn save_as(name: String, bytes: Vec<u8>) -> Result<bool> {
    let Some(file) = rfd::AsyncFileDialog::new()
        .set_file_name(name)
        .save_file()
        .await
    else {
        return Ok(false);
    };
    let path = file.path().to_owned();
    spawn_blocking(move || -> Result<()> {
        let mut out = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
            .context("Choose a new file name")?;
        out.write_all(&bytes)?;
        out.sync_all()?;
        Ok(())
    })
    .await??;
    Ok(true)
}
fn valid_name(name: &str) -> Result<String> {
    let name = name.trim();
    ensure!(
        !name.is_empty() && name.chars().count() <= 40 && !name.chars().any(char::is_control),
        "Use 1–40 characters"
    );
    Ok(name.into())
}
impl Controller {
    pub async fn load(path: PathBuf, ui: Ui, cancel: Arc<AtomicBool>) -> Result<Self> {
        let config = match tokio::fs::read_to_string(path.join("settings.toml")).await {
            Ok(text) => toml::from_str::<Config>(&text)?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Config::default(),
            Err(e) => return Err(e.into()),
        };
        let db = Store::open(&path, &config.active).await?;

        let mut s = Self {
            path,
            staged: vec![],
            config,
            db,
            packets: Default::default(),
            ui,
            cancel,
            pause: Arc::new(AtomicBool::new(false)),
            semantic: None,
            records: vec![],
            results: vec![],
            doc: String::new(),
            finding: String::new(),
            chat: String::new(),
            provider: Provider::default(),
            offline: true,
            pending: None,
            visited: Default::default(),
        };
        s.activate().await?;
        Ok(s)
    }
    async fn persist(&self) -> Result<()> {
        let text = toml::to_string_pretty(&self.config)?;
        let dir = self.path.clone();
        spawn_blocking(move || -> Result<()> {
            let mut t = tempfile::NamedTempFile::new_in(&dir)?;
            t.write_all(text.as_bytes())?;
            t.as_file().sync_all()?;
            t.persist(dir.join("settings.toml"))?;
            Ok(())
        })
        .await?
    }
    async fn agent_history(&self) -> Result<Vec<Value>> {
        Ok(self
            .db
            .pref("agent_runs")
            .await?
            .map(|v| serde_json::from_str(&v))
            .transpose()?
            .unwrap_or_default())
    }
    async fn activate(&mut self) -> Result<()> {
        // Never interrupt a review when switching back during this process.
        if !self.visited.contains(&self.config.active) {
            self.db.review_recover().await?;
            self.visited.insert(self.config.active.clone());
        }
        self.staged.clear();
        self.packets.clear(&self.ui);
        self.doc.clear();
        self.finding.clear();
        self.results.clear();
        self.pending = None;
        self.records = self.db.records().await?;
        self.provider = self
            .db
            .pref("provider")
            .await?
            .map(|v| serde_json::from_str(&v))
            .transpose()?
            .unwrap_or_default();
        self.provider.validate()?;
        self.offline = self.db.pref("offline").await?.as_deref() != Some("false");
        self.chat = self
            .db
            .chats()
            .await?
            .first()
            .map(|t| t.0.clone())
            .unwrap_or_default();
        let memory = self.db.pref("memory").await?.unwrap_or_default();
        let journal = self.agent_history().await?;
        let cfg = self.config.clone();
        let space = cfg
            .spaces
            .iter()
            .find(|s| s.id == cfg.active)
            .context("Workspace")?
            .name
            .clone();
        let p = self.provider.clone();
        let offline = self.offline;
        self.persist().await?;
        update(&self.ui, move |u| {
            u.set_agent_runs(journal);
            u.set_usage(String::new());
            u.set_related(vec![]);
            u.set_vi(cfg.vi);
            u.set_light(cfg.light);
            u.set_slim(cfg.slim);
            u.set_motion(cfg.motion);
            u.set_panel(cfg.panel);
            u.set_bottom(cfg.bottom);
            u.set_workspace(space);
            u.set_exposure(json!({}));
            u.set_preview(json!([]));
            u.set_progress(0.);
            u.set_example(exposure::examples().is_some());
            u.set_synthetic(cfg.spaces.iter().any(|v| v.id == cfg.active && v.synthetic));
            u.set_workspace_count(cfg.spaces.len() as i32);
            u.set_spaces(model(
                cfg.spaces
                    .into_iter()
                    .map(|s| {
                        Item(
                            s.name,
                            s.id.clone(),
                            if s.id == cfg.active {
                                "Active".into()
                            } else {
                                String::new()
                            },
                            s.id,
                        )
                        .row()
                    })
                    .collect(),
            ));
            u.set_offline(offline);
            show_provider(u, &p);
            u.set_model(format!("{}  ·  {}", p.route(), p.model));
            u.set_memory(memory);
            u.set_query("".into());
            u.set_question("".into());
            u.set_draft("".into());
            u.set_rag(false);
            u.set_conversation("".into());
            u.set_detail("".into());
            u.set_detail_title("".into());
            u.set_log("".into());
            u.set_rows(model(vec![]));
            u.set_threads(model(vec![]));
            u.set_dialog(0);
            u.set_page(0);
            u.set_offset(0);
            u.set_filter("All".into());
            u.set_notice("".into());
            u.set_activity(if cfg.vi { "Đang chờ" } else { "Idle" }.into());
        });
        self.sync_profiles().await?;
        self.refresh_tasks("").await?;
        self.semantic = None;
        update(&self.ui, |u| {
            u.set_semantic(false);
            u.set_embedding("".into());
            u.set_prompt("".into());
            u.set_custom_model("".into());
            u.set_profile_id("".into());
            u.set_flow("".into());
        });
        self.render_chat().await?;
        self.render(0, "All", "", 0).await
    }
    pub fn finding_links(r: &Record) -> Vec<Value> {
        r.findings
            .iter()
            .flat_map(|f| {
                packets::frame_link(f).into_iter().flat_map(move |link| {
                    link.previous
                        .into_iter()
                        .chain([link.number])
                        .map(move |n| json!({"no":n,"title":f.title,"id":f.id}))
                })
            })
            .collect()
    }
    async fn rules(&self) -> Result<()> {
        let rules = self.db.rules().await?;
        let mut text = String::from(
            "IOC · IP / domain / hash\nCVE · pkg:ecosystem/package@version CVE-YYYY-NNNN\nSigma · YAML selection\nYARA · ASCII literal\n\n",
        );
        for (k, v) in rules {
            text.push_str(&format!(
                "{k}   {}\n",
                v.lines()
                    .next()
                    .unwrap_or_default()
                    .chars()
                    .take(100)
                    .collect::<String>()
            ));
        }
        self.modal(8, "Rules".into(), text);
        Ok(())
    }
    async fn configure(&mut self, c: &Command) -> Result<()> {
        let p = c.parsed()?;
        if c.op == "models" {
            ensure!(!c.offline, "Offline · Tắt chế độ ngoại tuyến để kết nối");
            let start = std::time::Instant::now();
            let result = sentrix_llm::discover(&p, &c.key, &self.cancel).await;
            let status = json!({"route":p.route(),"endpoint":p.base_url,"ok":result.is_ok(),
                "ms":start.elapsed().as_millis(),"error":result.as_ref().err().map(|e|e.to_string())});
            update(&self.ui, |u| {
                u.set_provider_check(status);
                u.set_models(result.as_ref().map(|m| m.join("\n")).unwrap_or_default());
            });
            self.notice(format!("{} models", result?.len()));
            return Ok(());
        }
        if !c.key.is_empty() {
            let key = c.key.clone();
            let provider = p.clone();
            spawn_blocking(move || sentrix_llm::save_key(&provider, &key)).await??;
        }
        self.db.save_provider(&p, c.offline).await?;
        self.provider = p.clone();
        self.offline = c.offline;
        self.persist().await?;
        self.sync_profiles().await?;
        update(&self.ui, |u| u.set_role(c.role.clone()));
        update(&self.ui, move |u| {
            u.set_model(format!("{}  ·  {}", p.route(), p.model));
        });
        self.notice(if c.vi {
            "Đã lưu cài đặt"
        } else {
            "Settings saved"
        });
        Ok(())
    }
    pub async fn retrieve(&self, q: &str) -> Result<Vec<(String, String)>> {
        if let Some(m) = &self.semantic
            && !self.offline
        {
            self.db.hybrid_search(q, m, &self.cancel).await
        } else {
            self.db.search(q).await
        }
    }
    async fn prepare(&mut self, c: &Command) -> Result<()> {
        ensure!(!self.offline && !c.offline, "Offline · Kiểm tra cài đặt AI");
        let mut history = self.db.messages(&self.chat).await?;
        let question = if matches!(c.op.as_str(), "retry" | "fallback") {
            let idx = history
                .iter()
                .rposition(|m| m.role == "user")
                .context("No message")?;
            let q = history[idx].content.clone();
            history.truncate(idx);
            q
        } else {
            c.arg.trim().to_owned()
        };
        ensure!(
            !question.is_empty() && question.len() <= 32768,
            "Question length"
        );
        let mut provider;
        let user_text = question.clone();
        let mut question = question;
        let role = if let Some(i) = agents::ROLES.iter().position(|r| r.0 == c.role) {
            provider = self.builtin_provider(&c.role).await?;
            i
        } else {
            let profile = self
                .profiles()
                .await?
                .into_iter()
                .find(|p| p.name == c.role)
                .context("Agent")?;
            provider = self.resolve_profile(&profile).await?;
            if !profile.model.is_empty() {
                provider.model = profile.model;
            }
            if !profile.options.memory.is_empty() {
                question = format!(
                    "User-provided agent notes: {}\n\n{}",
                    profile.options.memory, question
                );
            }
            if !profile.instructions.is_empty() {
                question = format!("User preferences: {}\n\n{}", profile.instructions, question);
            }
            profile.role
        };
        if c.op == "fallback" {
            provider = self.saved_provider(&c.arg).await?;
        }
        ensure!(
            !provider.model.trim().is_empty(),
            "Select a model in Settings"
        );
        let snippets = if c.rag {
            self.retrieve(&question)
                .await?
                .into_iter()
                .take(3)
                .map(|(k, v)| (k, v.chars().take(420).collect()))
                .collect()
        } else {
            vec![]
        };
        let pending = Pending {
            agent: c.role.clone(),
            user_text,
            provider: provider.clone(),
            question,
            role,
            snippets,
            history,
            chat: self.chat.clone(),
        };
        if !provider.is_local() || c.rag || c.op == "fallback" {
            let mut preview = format!(
                "{}  ·  {}\n{}\n\n{}\n\n{}\n\n{}",
                provider.route(),
                provider.model,
                provider.base_url,
                if c.vi {
                    "Nội dung gửi gồm câu hỏi, lịch sử gần đây và các trích đoạn bên dưới. Mô hình có thể tạo bản nháp cho bước kiểm tra."
                } else {
                    "Send the prompt, recent history and these excerpts. A draft may be passed to the reviewer."
                },
                chat_body(&pending.history[pending.history.len().saturating_sub(14)..]),
                pending.question
            );
            for (k, v) in &pending.snippets {
                preview.push_str(&format!("\n\n[{k}]\n{v}"));
            }
            self.pending = Some(pending);
            self.modal(
                7,
                if c.vi {
                    "Duyệt ngữ cảnh AI"
                } else {
                    "Review AI context"
                }
                .into(),
                preview,
            );
            Ok(())
        } else {
            self.generate(pending).await
        }
    }
    async fn generate(&mut self, req: Pending) -> Result<()> {
        ensure!(req.chat == self.chat && !self.offline, "Context changed");
        if self.chat.is_empty() {
            self.chat = self
                .db
                .new_chat(&req.user_text.chars().take(36).collect::<String>())
                .await?;
        }
        self.db.push(&self.chat, "user", &req.user_text, 0).await?;
        self.render_chat().await?;
        let base = chat_body(&self.db.messages(&self.chat).await?);
        let mut streamed = String::new();
        let mut last = std::time::Instant::now();
        let ui = self.ui.clone();
        let mut events = vec![];
        let started = std::time::Instant::now();
        let result = agents::run(
            agents::Request {
                provider: &req.provider,
                history: &req.history,
                question: &req.question,
                role: req.role,
                snippets: &req.snippets,
                cancel: &self.cancel,
            },
            |event| {
                let text = format!("{} · {:?} · {}", event.role, event.status, event.detail);
                events.push(text.clone());
                update(&ui, move |u| {
                    u.set_flow(text.clone());
                    u.set_activity(text.clone());
                    u.set_notice(text);
                });
            },
            |s| {
                streamed.push_str(s);
                if last.elapsed() >= Duration::from_millis(75) {
                    last = std::time::Instant::now();
                    let body = format!("{base}\n\nSENTRIX · AI\n{streamed}");
                    update(&ui, move |u| u.set_conversation(body));
                }
            },
        )
        .await;
        let usage = result.as_ref().ok().map(|(_, u)| *u);
        let event = json!({"at":sentrix_core::now(),"agent":req.agent,"provider":req.provider.route(),"model":req.provider.model,"ok":result.is_ok(),
            "ms":started.elapsed().as_millis(),"usage":usage,"usd":usage.and_then(|u|req.provider.estimate_usd(u))});
        let mut journal = self.agent_history().await?;
        journal.insert(0, event);
        journal.truncate(200);
        self.db
            .set("agent_runs", &serde_json::to_string(&journal)?)
            .await?;
        update(&self.ui, |u| u.set_agent_runs(journal));
        for e in events {
            self.db.log(&e).await?;
        }
        let (answer, usage) = match result {
            Ok(v) => v,
            Err(e) => {
                self.render_chat().await?;
                return Err(e);
            }
        };
        let mut answer = answer;
        if !req.snippets.is_empty() {
            answer.push_str("\n\nContext · ");
            answer.push_str(
                &req.snippets
                    .iter()
                    .map(|s| s.0.as_str())
                    .collect::<Vec<_>>()
                    .join(", "),
            );
        }
        self.db
            .push(&self.chat, "assistant", &answer, usage.input + usage.output)
            .await?;
        update(&self.ui, |u| {
            u.set_question("".into());
            u.set_rag(false);
        });
        let mut usage_text = format!(
            "{} · {} · {} in / {} out",
            req.provider.route(),
            req.provider.model,
            usage.input,
            usage.output
        );
        if let Some(usd) = req.provider.estimate_usd(usage) {
            usage_text.push_str(&format!(" · ≈ {usd:.6} USD"));
        }
        self.db
            .log(&format!(
                "{} · {} in / {} out",
                req.provider.route(),
                usage.input,
                usage.output
            ))
            .await?;
        update(&self.ui, |u| u.set_usage(usage_text));
        self.notice(format!(
            "{}{} tokens",
            if usage.estimated { "≈" } else { "" },
            usage.input + usage.output
        ));
        self.render_chat().await
    }
    pub fn config_name(&self) -> &str {
        self.config
            .spaces
            .iter()
            .find(|v| v.id == self.config.active)
            .map_or("", |v| v.name.as_str())
    }
    pub fn is_synthetic(&self) -> bool {
        self.config
            .spaces
            .iter()
            .any(|v| v.id == self.config.active && v.synthetic)
    }
    pub async fn import(&mut self, files: Vec<PathBuf>, vi: bool) -> Result<()> {
        let synthetic = self.is_synthetic();
        let session = id();
        let known_samples = Arc::new(exposure::sample_hashes());
        let mut seen: std::collections::HashSet<_> =
            self.records.iter().map(|r| r.sha256.clone()).collect();
        let mut duplicates = 0;
        let mut reason = String::new();
        let mut good = 0;
        let mut bad = 0;
        let rules = Arc::new(ingest::load_rules(&self.db.rules().await?)?);
        let count = files.len();
        let mut queue = files.into_iter();
        let mut workers = tokio::task::JoinSet::new();
        loop {
            while !self.pause.load(Ordering::Relaxed)
                && workers.len() < 2
                && !self.cancel.load(Ordering::Relaxed)
            {
                let Some(path) = queue.next() else { break };
                let stop = self.cancel.clone();
                let rules = rules.clone();
                let hashes = known_samples.clone();
                workers.spawn_blocking(move || {
                    ensure!(
                        synthetic == exposure::sample_path(&path),
                        "Keep test_example files in TEST DATA only"
                    );
                    let indexed = packets::index_full(path, &stop, &rules)?;
                    ensure!(
                        synthetic || !hashes.contains(&indexed.record.sha256),
                        "Synthetic sample · use TEST DATA"
                    );
                    Ok::<_, anyhow::Error>(indexed)
                });
            }
            if workers.is_empty() {
                if queue.len() == 0 || self.cancel.load(Ordering::Relaxed) {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(100)).await;
                continue;
            }
            let idx = good + bad + duplicates;
            let result = workers.join_next().await.context("Worker")??;
            if self.cancel.load(Ordering::Relaxed) {
                break;
            }

            update(&self.ui, move |u| {
                u.set_progress((idx + 1) as f64 / count as f64);
                u.set_activity(format!("{} / {}  ·  Analysis", idx + 1, count))
            });

            match result {
                Ok(packets::Indexed {
                    record: r,
                    text,
                    capture,
                    mut snapshot,
                    path,
                }) => {
                    if let Some(s) = snapshot.as_mut() {
                        s.session = session.clone();
                    }
                    if !seen.insert(r.sha256.clone()) {
                        if let Some(s) = snapshot.as_ref()
                            && let Some(previous) =
                                self.records.iter().find(|v| v.sha256 == r.sha256)
                            && self
                                .db
                                .attach_snapshot(
                                    previous,
                                    s,
                                    capture.as_ref().map(|_| path.as_path()),
                                )
                                .await?
                        {
                            self.db
                                .log("Indexed existing evidence · verified SHA-256")
                                .await?;
                            good += 1;
                            continue;
                        }
                        duplicates += 1;
                        self.db.log("Duplicate import · SHA-256").await?;
                        continue;
                    }
                    self.db
                        .save_indexed(
                            &r,
                            &text,
                            &self.cancel,
                            snapshot.as_ref(),
                            capture.as_ref().map(|_| path.as_path()),
                        )
                        .await?;
                    if let Some(capture) = capture {
                        let links = Self::finding_links(&r);
                        update(&self.ui, |u| u.set_related(links));
                        self.packets.load(capture, &self.ui, &self.cancel).await?;
                    }
                    good += 1;
                }
                Err(e) => {
                    reason = e.to_string().chars().take(120).collect();
                    bad += 1;
                    self.db
                        .log("Import failed · unsupported, cancelled, malformed or over limit")
                        .await?;
                }
            }
        }
        self.records = self.db.records().await?;
        update(&self.ui, |u| {
            u.set_activity(if u.get_vi() { "Đang chờ" } else { "Idle" }.into())
        });
        if self.cancel.load(Ordering::Relaxed) {
            self.notice(if vi { "Đã dừng" } else { "Cancelled" });
        } else if count > 0 {
            self.notice(if vi {
                format!("Đã nhập {good} tệp · {bad} lỗi · {duplicates} trùng  {reason}")
            } else {
                format!("{good} imported · {bad} errors · {duplicates} duplicates  {reason}")
            });
        }
        Ok(())
    }

    pub async fn handle(&mut self, c: &Command) -> Result<()> {
        if self
            .config
            .spaces
            .iter()
            .find(|s| s.id == self.config.active)
            .is_none_or(|s| s.name != c.workspace)
        {
            return Ok(());
        }
        if !c.semantic || c.offline || self.semantic.as_ref() != Some(&c.embedding) {
            self.semantic = None;
        }
        self.config.vi = c.vi;
        self.config.light = c.light;
        self.config.slim = c.slim;
        self.config.panel = c.panel;
        self.config.motion = c.motion;
        self.config.bottom = c.bottom;
        if !matches!(c.op.as_str(), "approve" | "review" | "live-log") {
            self.pending = None;
        }
        let arg = c.arg.as_str();
        match c.op.as_str() {
            "exposure" | "exposure-export" | "trace-exposure" | "exposure-prefs" | "preview"
            | "commit-preview" | "svg" => return self.exposure_command(c).await,
            "reopen-capture" => return self.reopen_capture().await,
            "trace-source" => return self.trace_source().await,
            "live-log" => {
                let events = self
                    .db
                    .events()
                    .await?
                    .iter()
                    .map(|e| traffic::mask(e))
                    .collect();
                update(&self.ui, |u| u.set_activity_log(events));
                return Ok(());
            }
            "review" => return self.review_command(c).await,
            "log-export" => {
                ensure!(arg.len() <= 2_000_000, "Log too large");
                save_as("sentrix.log".into(), traffic::mask(arg).into_bytes()).await?;
                return Ok(());
            }
            "packet" | "filter-packets" | "packet-export" | "packet-copy" | "close-capture" => {
                return self.packets.handle(c, &self.ui, &self.cancel).await;
            }
            "profile" | "delete-profile" => self.edit_profile(c).await?,
            "embed" => {
                self.close();
                ensure!(!self.offline && !c.offline, "Offline");
                let count = self.db.embed_local(&c.embedding, &self.cancel).await?;
                self.semantic = Some(c.embedding.clone());
                update(&self.ui, |u| u.set_semantic(true));
                self.notice(format!("Ollama · {count} chunks"));
            }
            "save" => return self.persist().await,
            "settings" | "models" => return self.configure(c).await,
            "assign-route" => return self.assign_provider(c).await,
            "preset" | "provider-slot" => {
                let mut draft = Provider::preset(if c.op == "preset" { arg } else { &c.kind });
                if c.op == "provider-slot" {
                    draft.slot = arg.parse()?;
                    ensure!(draft.slot < 8, "Invalid provider profile");
                }
                let p = self
                    .db
                    .pref(&format!("provider:{}", draft.route()))
                    .await?
                    .map(|v| serde_json::from_str(&v))
                    .transpose()?
                    .unwrap_or(draft);
                update(&self.ui, move |u| show_provider(u, &p));
                return Ok(());
            }
            "del-key" => {
                let p = c.parsed()?;
                self.close();
                spawn_blocking(move || sentrix_llm::delete_key(&p)).await??;
                update(&self.ui, |u| {
                    u.set_provider_check(json!({}));
                    u.set_secret(String::new());
                    u.set_models(String::new());
                });
                self.notice("Key removed");
                return Ok(());
            }
            "note" => {
                ensure!(c.memory.len() < 16384, "Note too long");
                self.db.set("memory", &c.memory).await?;
                self.notice(if c.vi { "Đã lưu" } else { "Saved" });
                return Ok(());
            }
            "create" | "switch" | "example" => {
                let mut cfg = self.config.clone();
                if c.op == "example" {
                    ensure!(exposure::examples().is_some(), "Examples unavailable");
                    if let Some(space) = cfg.spaces.iter().find(|v| v.synthetic) {
                        cfg.active = space.id.clone()
                    } else {
                        cfg.active = id();
                        cfg.spaces.push(Space {
                            id: cfg.active.clone(),
                            name: format!("TEST DATA · {}", &cfg.active[..8]),
                            synthetic: true,
                        })
                    }
                } else if c.op == "create" {
                    let name = valid_name(arg)?;
                    ensure!(
                        !cfg.spaces.iter().any(|s| s.name == name),
                        "Workspace already exists"
                    );
                    let id = id();
                    cfg.spaces.push(Space {
                        id: id.clone(),
                        name,
                        synthetic: false,
                    });
                    cfg.active = id;
                } else {
                    ensure!(cfg.spaces.iter().any(|s| s.id == arg), "Invalid workspace");
                    cfg.active = arg.into();
                }
                let db = Store::open(&self.path, &cfg.active).await?;
                let prev = self.config.clone();
                let old = self.db.clone();
                self.db = db;
                self.config = cfg;
                if let Err(e) = self.activate().await {
                    self.config = prev;
                    self.db = old;
                    self.activate().await?;
                    return Err(e);
                }
                if c.op == "example" {
                    let base = exposure::examples().context("Example dataset missing")?;
                    let samples = [
                        "pcap/normal_traffic.pcap",
                        "pcapng/multiple_interfaces.pcapng",
                        "rustscan/multiple_hosts.xml",
                        "nmap/services.xml",
                        "comparison/baseline.xml",
                        "comparison/snapshot_01.xml",
                        "comparison/snapshot_02.xml",
                        "comparison/snapshot_03.xml",
                    ];
                    self.import(samples.iter().map(|f| base.join(f)).collect(), c.vi)
                        .await?;
                    let _ = self.ui.tx.send(Event::Patch(json!({"showExposure":true})));
                }
                return Ok(());
            }
            "new-chat" => {
                self.chat.clear();
                update(&self.ui, |u| {
                    u.set_question("".into());
                    u.set_rag(false);
                });
                return self.render_chat().await;
            }
            "thread" => {
                self.chat = arg.into();
                self.close();
                update(&self.ui, |u| u.set_question("".into()));
                return self.render_chat().await;
            }
            "rename" | "pin" | "delete" => {
                ensure!(!self.chat.is_empty(), "No active conversation");
                let title = if c.op == "rename" {
                    valid_name(arg)?
                } else {
                    String::new()
                };
                self.db.edit_chat(&self.chat, &c.op, &title).await?;
                if c.op == "delete" {
                    self.chat.clear();
                }
                self.close();
                self.render_chat().await?;
            }
            "send" | "retry" | "fallback" => self.prepare(c).await?,
            "approve" => {
                self.close();
                let req = self.pending.take().context("Approval expired")?;
                self.generate(req).await?;
            }
            "open" => return self.open(arg).await,
            "text" => {
                self.modal(11, "Text".into(), self.db.read(&self.doc).await?);
                return Ok(());
            }
            "status" => {
                self.db.status(&self.doc, &self.finding, arg).await?;
                self.records = self.db.records().await?;
                self.close();
            }
            "remove" => {
                self.db.remove(&self.doc).await?;
                if self.packets.document() == Some(&self.doc) {
                    self.staged.clear();
                    self.packets.clear(&self.ui);
                }
                self.records = self.db.records().await?;
                self.results.clear();
                self.close();
            }
            "rules" => return self.rules().await,
            "add-rule" => {
                if let Some(file) = rfd::AsyncFileDialog::new().pick_file().await {
                    let path = file.path();
                    let m = tokio::fs::symlink_metadata(path).await?;
                    ensure!(m.is_file() && m.len() <= 65536, "Rule size limit");
                    let body = tokio::fs::read_to_string(path).await?;
                    self.db.add_rule(arg, &body).await?;
                }
                return self.rules().await;
            }
            "remove-rule" => {
                let n = self.db.rules().await?.len();
                if n > 0 {
                    self.db.remove_rule((n - 1) as i64).await?;
                }
                return self.rules().await;
            }
            "drop" => {
                let names: Vec<String> = serde_json::from_str(arg)?;
                self.import(names.into_iter().map(PathBuf::from).collect(), c.vi)
                    .await?;
            }
            "import" => {
                if let Some(files) = rfd::AsyncFileDialog::new().pick_files().await {
                    self.import(
                        files.into_iter().map(|f| f.path().to_owned()).collect(),
                        c.vi,
                    )
                    .await?;
                }
            }
            "chat-export" => {
                let body = chat_body(&self.db.messages(&self.chat).await?);
                if save_as("conversation.txt".into(), body.into_bytes()).await? {
                    self.notice("Saved");
                }
            }
            "export" => {
                let ext = if arg == "Markdown" {
                    "md".into()
                } else {
                    arg.to_ascii_lowercase()
                };
                let name = format!("SENTRIX-{}.{}", &id()[..8], ext);
                let vi = c.vi;
                let workspace = c.workspace.clone();
                let records = self.records.clone();
                let data = spawn_blocking(move || -> Result<Vec<u8>> {
                    let v = records
                        .iter()
                        .map(serde_json::to_value)
                        .collect::<Result<Vec<_>, _>>()?;
                    sentrix_reports::render(&ext, vi, &workspace, &v)
                })
                .await??;
                if !self.cancel.load(Ordering::Relaxed) && save_as(name, data).await? {
                    self.db.log(&format!("Report · {arg}")).await?;
                    self.notice(if vi {
                        "Đã xuất báo cáo"
                    } else {
                        "Report saved"
                    });
                }
            }
            "view" | "search" => {}
            _ => anyhow::bail!("Unknown action"),
        }
        self.render(c.page, &c.filter, &c.query, c.offset).await
    }
}
