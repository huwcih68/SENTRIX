#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
#![deny(unsafe_code)]
use anyhow::{Context, Result, ensure};
use sentrix_core::{Record, Store, agents, id, ingest};
use sentrix_llm::{Message, Provider};
use serde::{Deserialize, Serialize};
use slint::{ComponentHandle, ModelRc, VecModel};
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
slint::include_modules!();
mod controller;
mod profiles;
mod view;
use controller::Controller;

#[derive(Serialize, Deserialize, Clone)]
struct Space {
    id: String,
    name: String,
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
    provider: Provider,
    options: String,
    role: String,
    rag: bool,
    memory: String,
    key: Zeroizing<String>,
    profile_id: String,
    base_role: String,
    custom_model: String,
    prompt: String,
    embedding: String,
    semantic: bool,
}
impl Command {
    fn capture(u: &App, op: String, arg: String) -> Self {
        let mut provider = Provider::preset(u.get_provider().as_str());
        provider.base_url = u.get_endpoint().trim().into();
        provider.model = u.get_model_id().trim().into();
        provider.streaming = u.get_live();
        let key = if matches!(op.as_str(), "settings" | "models") {
            let key = u.get_secret().to_string();
            u.set_secret("".into());
            key
        } else {
            String::new()
        };
        Self {
            op,
            arg,
            workspace: u.get_workspace().to_string(),
            page: u.get_page(),
            offset: u.get_offset().max(0) as usize,
            query: u.get_query().to_string(),
            filter: u.get_filter().to_string(),
            vi: u.get_vi(),
            light: u.get_light(),
            motion: u.get_motion(),
            slim: u.get_slim(),
            panel: u.get_panel(),
            bottom: u.get_bottom(),
            offline: u.get_offline(),
            provider,
            options: u.get_options().to_string(),
            role: u.get_role().to_string(),
            rag: u.get_rag(),
            memory: u.get_memory().to_string(),
            key: Zeroizing::new(key),
            profile_id: u.get_profile_id().into(),
            base_role: u.get_base_role().into(),
            custom_model: u.get_custom_model().into(),
            prompt: u.get_prompt().into(),
            embedding: u.get_embedding().into(),
            semantic: u.get_semantic(),
        }
    }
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
        p.validate()?;
        Ok(p)
    }
}
fn model<T: 'static + Clone>(v: Vec<T>) -> ModelRc<T> {
    std::rc::Rc::new(VecModel::from(v)).into()
}
fn update(ui: &slint::Weak<App>, f: impl FnOnce(App) + Send + 'static) {
    let _ = ui.upgrade_in_event_loop(f);
}
fn show_provider(u: &App, p: &Provider) {
    u.set_provider(p.kind.clone().into());
    u.set_endpoint(p.base_url.clone().into());
    u.set_model_id(p.model.clone().into());
    u.set_live(p.streaming);
    u.set_options(
        format!(
            "{} / {} / {} / {} / {} / {}",
            p.temperature,
            p.max_tokens,
            p.context_window,
            p.timeout_secs,
            p.retries,
            p.token_budget
        )
        .into(),
    );
    u.set_models("".into());
    u.set_secret("".into());
}
fn measure(ui: slint::Weak<App>) {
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
            if ui
                .upgrade_in_event_loop(move |u| {
                    u.set_cpu(format!("{cpu:.1}%").into());
                    u.set_ram(format!("{ram:.1} GB").into());
                    u.set_samples(model(v));
                })
                .is_err()
            {
                break;
            }
        }
    });
}
fn ensure_snapshot(u: &App) {
    use slint::Model;
    eprintln!(
        "workspace_count={} isolated_rows={}",
        u.get_workspace_count(),
        u.get_rows().row_count()
    );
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
    let ui = App::new()?;
    let (tx, mut rx) = mpsc::channel::<Command>(24);
    let cancel = Arc::new(AtomicBool::new(false));
    let weak = ui.as_weak();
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
                    | "drop"
                    | "embed"
                    | "models"
                    | "export"
                    | "approve"
                    | "retry"
                    | "send"
                    | "batch"
            );
            if long {
                state.cancel.store(false, Ordering::Relaxed);
                state.pause.store(false, Ordering::Relaxed);
                let batch = c.op == "import";
                update(&app, move |u| {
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
                    u.set_notice(display.into());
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
    let w = weak.clone();
    let cancel_ui = cancel.clone();
    ui.on_action(move |op, arg| {
        if let Some(u) = w.upgrade() {
            match op.as_str() {
                "pause" => {
                    let p = !pause_ui.load(Ordering::Relaxed);
                    pause_ui.store(p, Ordering::Relaxed);
                    u.set_paused(p);
                    return;
                }
                "cancel" => {
                    cancel_ui.store(true, Ordering::Relaxed);
                    u.set_notice("…".into());
                    return;
                }
                "fullscreen" => {
                    u.window().set_fullscreen(!u.window().is_fullscreen());
                    return;
                }
                _ => {}
            }
            if u.get_busy() && !matches!(op.as_str(), "view" | "save" | "search") {
                return;
            }
            if tx
                .try_send(Command::capture(&u, op.into(), arg.into()))
                .is_err()
            {
                u.set_notice("Worker unavailable".into());
            }
        }
    });
    use slint::winit_030::{EventResult, WinitWindowAccessor, winit::event::WindowEvent};
    let drop_target = ui.as_weak();
    ui.window().on_winit_window_event(move |_, event| {
        if let WindowEvent::DroppedFile(path) = event
            && let Some(u) = drop_target.upgrade()
            && u.get_dialog() == 0
            && !u.get_busy()
            && let Some(name) = path.to_str()
        {
            u.invoke_action("drop".into(), name.into());
        }
        EventResult::Propagate
    });
    let w = weak.clone();
    ui.window().on_close_requested(move || {
        if let Some(u) = w.upgrade() {
            u.invoke_action("save".into(), "".into());
        }
        slint::CloseRequestResponse::HideWindow
    });
    measure(weak.clone());
    let smoke = std::env::args().any(|a| a == "--smoke");
    if smoke {
        slint::Timer::single_shot(Duration::from_secs(4), move || {
            let _ = slint::quit_event_loop();
        });
    }
    let timer = slint::Timer::default();
    let writers = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let capture_writers = writers.clone();
    if cfg!(debug_assertions)
        && let Some(folder) = std::env::var_os("SENTRIX_SCREENSHOTS")
    {
        let folder = PathBuf::from(folder);
        std::fs::create_dir_all(&folder)?;
        let page = std::cell::Cell::new(-1);
        timer.start(
            slint::TimerMode::Repeated,
            Duration::from_millis(1800),
            move || {
                let Some(u) = weak.upgrade() else { return };
                let i = page.get();
                if i >= 0
                    && let Ok(bitmap) = u.window().take_snapshot()
                {
                    use slint::Model;
                    eprintln!(
                        "snapshot={i} page={} rows={} total={}",
                        u.get_page(),
                        u.get_rows().row_count(),
                        u.get_total()
                    );
                    let folder = folder.clone();
                    let pixels = bitmap.as_bytes().to_vec();
                    let (width, height) = (bitmap.width(), bitmap.height());
                    capture_writers
                        .borrow_mut()
                        .push(std::thread::spawn(move || {
                            image::save_buffer(
                                folder.join(format!("page-{i:02}.png")),
                                &pixels,
                                width,
                                height,
                                image::ColorType::Rgba8,
                            )
                        }));
                }
                if i == 14 {
                    u.window().set_size(slint::LogicalSize::new(920., 640.));
                    u.invoke_go(5);
                    page.set(15);
                    return;
                }
                if i == 13 {
                    u.set_light(false);
                    u.invoke_go(2);
                    page.set(14);
                    return;
                }
                if i == 15 {
                    use slint::Model;
                    if let Some(row) = u.get_rows().row_data(0) {
                        u.invoke_action("open".into(), row.key);
                    }
                    page.set(16);
                    return;
                }
                if i == 16 {
                    u.set_dialog(0);
                    u.invoke_go(2);
                    u.set_draft("QA Analyst".into());
                    u.set_base_role("Log Analyst".into());
                    u.invoke_action("profile".into(), "QA Analyst".into());
                    page.set(17);
                    return;
                }
                if i == 17 {
                    u.invoke_action("create".into(), "QA Workspace".into());
                    page.set(18);
                    return;
                }
                if i == 18 {
                    use slint::Model;
                    ensure_snapshot(&u);
                    if let Some(r) = u.get_spaces().row_data(0) {
                        u.invoke_action("switch".into(), r.key);
                    }
                    page.set(19);
                    return;
                }
                if i == 19 {
                    u.set_query("SENTRIX".into());
                    u.invoke_search_now();
                    page.set(20);
                    return;
                }
                if i == 20 {
                    u.invoke_go(12);
                    u.set_dialog(14);
                    page.set(21);
                    return;
                }
                if i == 21 {
                    let _ = slint::quit_event_loop();
                    return;
                }
                if i == 12 {
                    u.set_light(true);
                    u.invoke_go(0);
                } else {
                    u.invoke_go(i + 1);
                }
                page.set(i + 1);
            },
        );
    }
    ui.run()?;
    cancel.store(true, Ordering::Relaxed);
    drop(ui);
    for writer in writers.take() {
        writer
            .join()
            .map_err(|_| anyhow::anyhow!("Screenshot worker failed"))??;
    }
    runtime.block_on(async {
        let _ = tokio::time::timeout(Duration::from_secs(3), actor).await;
    });
    runtime.shutdown_timeout(Duration::from_secs(2));
    Ok(())
}
