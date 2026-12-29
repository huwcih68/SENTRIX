#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
#![deny(unsafe_op_in_unsafe_fn)]
use anyhow::{Context, Result, ensure};
use sentrix_core::{Record, Store, agents, id, ingest};
use sentrix_llm::{Message, Provider};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
mod bridge;
mod exposure;
mod filter;
mod packets;
mod review;
mod traffic;

use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};
use tokio::sync::mpsc;
use zeroize::Zeroizing;

mod controller;
mod profiles;
mod view;
use controller::Controller;

#[derive(Serialize, Deserialize, Clone)]
struct Space {
    id: String,
    name: String,
    #[serde(default)]
    synthetic: bool,
}
#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
struct Config {
    active: String,
    spaces: Vec<Space>,
    vi: bool,
    light: bool,
    motion: bool,
    slim: bool,
    panel: bool,
    bottom: bool,
}
impl Default for Config {
    fn default() -> Self {
        let active = id();
        Self {
            spaces: vec![Space {
                id: active.clone(),
                name: "Personal".into(),
                synthetic: false,
            }],
            active,
            vi: true,
            light: false,
            motion: true,
            slim: false,
            panel: true,
            bottom: false,
        }
    }
}
#[derive(Deserialize, Default)]
#[serde(default)]
struct Command {
    op: String,
    arg: String,
    workspace: String,
    page: i32,
    offset: usize,
    query: String,
    filter: String,
    vi: bool,
    light: bool,
    motion: bool,
    slim: bool,
    panel: bool,
    bottom: bool,
    offline: bool,
    #[serde(skip)]
    provider: Provider,
    endpoint: String,
    model_id: String,
    provider_slot: u8,
    kind: String,
    live: bool,
    options: String,
    billing: String,
    role: String,
    rag: bool,
    memory: String,
    #[serde(skip)]
    key: Zeroizing<String>,
    profile_id: String,
    agent_config: profiles::Options,
    base_role: String,
    custom_model: String,
    prompt: String,
    embedding: String,
    semantic: bool,
}
impl Command {
    fn parsed(&self) -> Result<Provider> {
        let mut p = self.provider.clone();
        let opts = self.options.split('/').map(str::trim).collect::<Vec<_>>();
        ensure!(opts.len() == 6, "Expected six provider options");
        p.temperature = opts[0].parse()?;
        p.max_tokens = opts[1].parse()?;
        p.context_window = opts[2].parse()?;
        p.timeout_secs = opts[3].parse()?;
        p.retries = opts[4].parse()?;
        p.token_budget = opts[5].parse()?;
        let fields = self.billing.split('/').map(str::trim).collect::<Vec<_>>();
        ensure!(
            matches!(fields.len(), 1 | 3),
            "RPM or RPM / USD input / USD output"
        );
        p.requests_per_minute = fields[0].parse()?;
        p.usd_per_million = if fields.len() == 3 {
            Some([fields[1].parse()?, fields[2].parse()?])
        } else {
            None
        };
        p.validate()?;
        Ok(p)
    }
}

#[derive(Serialize, Clone)]
struct Row {
    title: String,
    hint: String,
    tag: String,
    key: String,
}
fn model<T>(v: Vec<T>) -> Vec<T> {
    v
}

enum Event {
    Patch(Value),
    Table(packets::Table, Value),
}
#[derive(Clone)]
struct Ui {
    tx: std::sync::mpsc::Sender<Event>,
    vi: Arc<AtomicBool>,
}
struct Patch {
    fields: serde_json::Map<String, Value>,
    vi: bool,
}
impl Patch {
    fn get_vi(&self) -> bool {
        self.vi
    }
}
macro_rules! setters {
    ($($method:ident:$ty:ty),* $(,)?)=>{
        impl Patch {$(fn $method(&mut self,v:$ty){self.fields.insert(stringify!($method)[4..].to_owned(),json!(v));})*}
    };
}
setters! {
    set_exposure:Value, set_example:bool,set_synthetic:bool,set_preview:Value,set_progress:f64,
    set_activity:String,
    set_base_role:String,
    set_chat_title:String,
    set_conversation:String,
    set_cpu:String,
    set_current_status:String,
    set_custom_model:String,
    set_detail:String,
    set_detail_title:String,
    set_draft:String,
    set_embedding:String,
    set_endpoint:String,
    set_filter:String,
    set_flow:String,
    set_agent_config:Value,
    set_capture_record:bool,
    set_task_info:Value,
    set_tasks:Vec<Value>,
    set_source_start:i32,
    set_source_end:i32,
    set_activity_log:Vec<String>,
    set_related:Vec<Value>,
    set_relations:Vec<Value>,
    set_usage:String,
    set_billing:String,
    set_agent_meta:Value,
    set_agent_runs:Vec<Value>,
    set_log:String,
    set_memory:String,
    set_model:String,
    set_model_id:String,
    set_models:String,
    set_notice:String,
    set_options:String,
    set_profile_id:String,
    set_prompt:String,
    set_provider:String,
    set_provider_slot:u8,
    set_provider_routes:Vec<String>,
    set_provider_check:Value,
    set_builtin_roles:Vec<String>,
    set_query:String,
    set_question:String,
    set_ram:String,
    set_role:String,
    set_secret:String,
    set_workspace:String,
    set_batch:bool,
    set_bottom:bool,
    set_busy:bool,
    set_light:bool,
    set_live:bool,
    set_motion:bool,
    set_offline:bool,
    set_panel:bool,
    set_paused:bool,
    set_rag:bool,
    set_semantic:bool,
    set_slim:bool,
    set_vi:bool,
    set_dialog:i32,
    set_offset:i32,
    set_page:i32,
    set_total:i32,
    set_workspace_count:i32,
    set_for_page:i32,
    set_rows:Vec<Row>,
    set_threads:Vec<Row>,
    set_spaces:Vec<Row>,
    set_roles:Vec<String>,
    set_counts:Vec<String>,
    set_samples:Vec<f32>,
}
fn update(ui: &Ui, f: impl FnOnce(&mut Patch)) {
    let mut u = Patch {
        fields: Default::default(),
        vi: ui.vi.load(Ordering::Relaxed),
    };
    f(&mut u);
    if let Some(v) = u.fields.get("vi").and_then(Value::as_bool) {
        ui.vi.store(v, Ordering::Relaxed);
    }
    let _ = ui.tx.send(Event::Patch(Value::Object(u.fields)));
}

struct Desktop {
    tx: mpsc::Sender<Command>,
    rx: std::sync::mpsc::Receiver<Event>,
    ui: Ui,
    cancel: Arc<AtomicBool>,
    pause: Arc<AtomicBool>,
}
thread_local! {static DESKTOP:std::cell::RefCell<Option<Desktop>>=const{std::cell::RefCell::new(None)};}
fn dispatch(data: &str) {
    DESKTOP.with_borrow(|d| {
        let Some(d) = d else { return };
        let Ok(mut input) = serde_json::from_str::<Value>(data) else {
            return;
        };
        let key = input["secret"].take();
        let Ok(mut cmd) = serde_json::from_value::<Command>(input) else {
            update(&d.ui, |u| u.set_notice("Invalid UI command".into()));
            return;
        };
        cmd.provider = Provider::preset(&cmd.kind);
        cmd.provider.slot = cmd.provider_slot;
        cmd.provider.base_url = cmd.endpoint.trim().into();
        cmd.provider.model = cmd.model_id.trim().into();
        cmd.provider.streaming = cmd.live;
        if let Value::String(key) = key {
            cmd.key = Zeroizing::new(key);
        }
        match cmd.op.as_str() {
            "cancel" => d.cancel.store(true, Ordering::Relaxed),
            "pause" => {
                let v = !d.pause.fetch_xor(true, Ordering::Relaxed);
                update(&d.ui, |u| u.set_paused(v));
            }
            _ => {
                if d.tx.try_send(cmd).is_err() {
                    update(&d.ui, |u| u.set_notice("Worker unavailable".into()));
                }
            }
        }
    })
}
fn poll() -> String {
    DESKTOP.with_borrow(|d| {
        let Some(d) = d else { return String::new() };
        match d.rx.try_recv() {
            Ok(Event::Patch(v)) => v.to_string(),
            Ok(Event::Table(t, v)) => {
                packets::publish(t);
                v.to_string()
            }
            Err(_) => String::new(),
        }
    })
}
fn show_provider(u: &mut Patch, p: &Provider) {
    u.set_provider(p.kind.clone());
    u.set_provider_slot(p.slot);
    u.set_provider_check(json!({}));
    u.set_endpoint(p.base_url.clone());
    u.set_model_id(p.model.clone());
    u.set_live(p.streaming);
    u.set_billing(match p.usd_per_million {
        Some([a, b]) => format!("{} / {a} / {b}", p.requests_per_minute),
        None => p.requests_per_minute.to_string(),
    });
    u.set_options(format!(
        "{} / {} / {} / {} / {} / {}",
        p.temperature, p.max_tokens, p.context_window, p.timeout_secs, p.retries, p.token_budget
    ));
    u.set_models("".into());
    u.set_secret("".into());
}
fn measure(ui: Ui) {
    std::thread::spawn(move || {
        let mut system = sysinfo::System::new();
        system.refresh_cpu_usage();
        let mut samples = Vec::new();
        loop {
            std::thread::sleep(Duration::from_secs(2));
            system.refresh_cpu_usage();
            system.refresh_memory();
            let cpu = system.global_cpu_usage();
            let ram = system.used_memory() as f64 / (1_u64 << 30) as f64;
            samples.push(cpu);
            if samples.len() > 90 {
                samples.remove(0);
            }
            let v = samples.clone();
            update(&ui, move |u| {
                u.set_cpu(format!("{cpu:.1}%"));
                u.set_ram(format!("{ram:.1} GB"));
                u.set_samples(model(v));
            });
        }
    });
}
fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::WARN)
        .with_target(false)
        .init();
    let path = std::env::var_os("SENTRIX_DATA_DIR")
        .map(PathBuf::from)
        .or_else(|| {
            directories::ProjectDirs::from("org", "Sentrix", "SENTRIX")
                .map(|p| p.data_local_dir().to_owned())
        })
        .context("No data directory")?;
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(3)
        .max_blocking_threads(6)
        .enable_all()
        .build()?;
    let (events, queue) = std::sync::mpsc::channel();
    let (tx, mut rx) = mpsc::channel::<Command>(24);
    let cancel = Arc::new(AtomicBool::new(false));
    let weak = Ui {
        tx: events,
        vi: Arc::new(AtomicBool::new(true)),
    };
    let stop = cancel.clone();
    let app = weak.clone();
    let pause = Arc::new(AtomicBool::new(false));
    let pause_ui = pause.clone();
    let actor = runtime.spawn(async move {
        let mut state = match Controller::load(path, app.clone(), stop).await {
            Ok(s) => s,
            Err(_) => {
                update(&app, |u| {
                    u.set_notice(
                        "Không mở được dữ liệu. Kiểm tra quyền, cấu hình và cơ sở dữ liệu.".into(),
                    )
                });
                return;
            }
        };
        state.pause = pause;
        #[cfg(debug_assertions)]
        if std::env::var_os("SENTRIX_SCREENSHOTS").is_some()
            && let Some(files) = std::env::var_os("SENTRIX_TEST_IMPORT")
        {
            let _ = state
                .import(std::env::split_paths(&files).collect(), true)
                .await;
            let _ = state.render(0, "All", "", 0).await;
        }
        while let Some(c) = rx.recv().await {
            let long = matches!(
                c.op.as_str(),
                "import"
                    | "preview"
                    | "commit-preview"
                    | "example"
                    | "trace-exposure"
                    | "exposure-export"
                    | "drop"
                    | "embed"
                    | "models"
                    | "export"
                    | "approve"
                    | "fallback"
                    | "retry"
                    | "send"
                    | "batch"
                    | "trace-source"
                    | "reopen-capture"
                    | "filter-packets"
                    | "packet-export"
                    | "packet-copy"
            );
            if long {
                state.cancel.store(false, Ordering::Relaxed);
                state.pause.store(false, Ordering::Relaxed);
                let batch = matches!(
                    c.op.as_str(),
                    "import" | "commit-preview" | "drop" | "example"
                );
                update(&app, move |u| {
                    u.set_progress(0.);
                    u.set_batch(batch);
                    u.set_paused(false);
                });
                update(&app, |u| {
                    u.set_busy(true);
                    u.set_activity(
                        if u.get_vi() {
                            "Đang xử lý…"
                        } else {
                            "Working…"
                        }
                        .into(),
                    );
                });
            }
            if let Err(e) = state.handle(&c).await {
                let display = if matches!(
                    c.op.as_str(),
                    "models" | "send" | "retry" | "approve" | "settings" | "del-key"
                ) {
                    e.to_string().chars().take(180).collect::<String>()
                } else if state.cancel.load(Ordering::Relaxed) {
                    "Cancelled".into()
                } else {
                    format!(
                        "{} · {}",
                        c.op,
                        e.to_string()
                            .lines()
                            .next()
                            .unwrap_or("Error")
                            .chars()
                            .take(140)
                            .collect::<String>()
                    )
                };
                let _ = state.db.log(&format!("Failed · {}", c.op)).await;
                update(&app, move |u| {
                    u.set_notice(display);
                });
            }
            if long {
                update(&app, |u| {
                    u.set_busy(false);
                    u.set_activity(if u.get_vi() { "Đang chờ" } else { "Idle" }.into());
                });
            }
        }
    });
    measure(weak.clone());
    DESKTOP.set(Some(Desktop {
        tx,
        rx: queue,
        ui: weak,
        cancel: cancel.clone(),
        pause: pause_ui,
    }));
    let smoke = std::env::args().any(|a| a == "--smoke");
    let shots = if cfg!(debug_assertions) {
        std::env::var("SENTRIX_SCREENSHOTS").unwrap_or_default()
    } else {
        String::new()
    };
    if !shots.is_empty() {
        std::fs::create_dir_all(&shots)?;
    }
    let result = bridge::ffi::run_desktop(smoke, &cxx_qt_lib::QString::from(&shots));
    cancel.store(true, Ordering::Relaxed);
    DESKTOP.set(None);
    runtime.block_on(async {
        let _ = tokio::time::timeout(Duration::from_secs(3), actor).await;
    });
    runtime.shutdown_timeout(Duration::from_secs(2));
    ensure!(result == 0, "Qt exited with code {result}");
    Ok(())
}
