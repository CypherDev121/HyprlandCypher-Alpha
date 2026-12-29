//! Daemon shared state, command execution, background threads and SSE fan-out.

use crate::config::Config;
use crate::i18n::{self, LocaleFile};
use crate::ipc::{self, Command, IpcError};
use crate::metrics::MetricsCollector;
use crate::theme;
use crate::types::{
    LayoutConfig, LauncherEntry, Metrics, NotificationItem, Rect, StateSnapshot, Theme, WindowInfo,
    WorkspaceInfo, VERSION,
};
use crate::win;
use crate::{paths, tiling};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashSet};
use std::hash::{Hash, Hasher};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU16, AtomicU32, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Instant;

/// One server-sent event queued for a subscriber.
#[derive(Clone, Debug)]
pub struct SseEvent {
    pub name: &'static str,
    pub data: String,
}

struct Inner {
    config: Config,
    themes: Vec<Theme>,
    theme: Theme,
    locales: BTreeMap<String, LocaleFile>,
    locale: String,
    strings: BTreeMap<String, String>,
    widgets: BTreeMap<String, bool>,
    layout: LayoutConfig,
    windows: Vec<WindowInfo>,
    workspaces: Vec<WorkspaceInfo>,
    active_workspace: u32,
    metrics: Metrics,
    notifications: Vec<NotificationItem>,
    launcher: Vec<LauncherEntry>,
    scratchpad_visible: Vec<bool>,
    notif_counter: u64,
    windows_sig: u64,
}

pub struct AppState {
    config_path: PathBuf,
    port: AtomicU16,
    inner: Mutex<Inner>,
    subs: Mutex<Vec<Sender<SseEvent>>>,
    clients: AtomicUsize,
    started: Instant,
    hotkey_tid: AtomicU32,
    reloading: AtomicBool,
    shutdown: AtomicBool,
}

pub const WORKSPACE_SLOTS: u32 = 5;

fn now_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

fn now_secs() -> i64 {
    chrono::Utc::now().timestamp()
}

fn workspace_list(active: u32, windows: &[WindowInfo], slots: u32) -> Vec<WorkspaceInfo> {
    (1..=slots)
        .map(|id| WorkspaceInfo {
            id,
            name: id.to_string(),
            active: id == active,
            windows: windows.iter().filter(|w| w.workspace == id).count() as u32,
        })
        .collect()
}

impl AppState {
    /// Build the daemon state from disk (config is created with defaults when missing).
    pub fn new(config_path: PathBuf, port_override: Option<u16>) -> Arc<Self> {
        let mut cfg = match Config::load_or_init(&config_path) {
            Ok(cfg) => cfg,
            Err(err) => {
                eprintln!("Warning: {err}. Using built-in defaults.");
                Config::default()
            }
        };
        let env_port = std::env::var("HYPRLANDCYPHER_PORT").ok().and_then(|v| v.parse::<u16>().ok());
        let port = port_override.or(env_port).unwrap_or(cfg.server.port).max(1024);
        cfg.server.port = port;

        let themes = theme::load_themes(paths::themes_dir().as_deref());
        let selected_theme = theme::find_theme(&themes, &cfg.theme).unwrap_or_else(|| {
            themes.first().cloned().unwrap_or_else(theme::default_theme)
        });
        cfg.theme = selected_theme.id.clone();

        let locales = i18n::load_locales(paths::locales_dir().as_deref());
        let (locale, strings) = i18n::strings_for(&locales, &cfg.locale);
        cfg.locale = locale.clone();

        let widgets = cfg.widgets_map();
        let layout = cfg.layout();
        let scratchpads = vec![false; cfg.scratchpads.len()];
        let workspaces = workspace_list(1, &[], WORKSPACE_SLOTS);
        let launcher = crate::launcher::scan_launcher();

        let inner = Inner {
            config: cfg,
            themes,
            theme: selected_theme,
            locales,
            locale,
            strings,
            widgets,
            layout,
            windows: Vec::new(),
            workspaces,
            active_workspace: 1,
            metrics: Metrics::default(),
            notifications: Vec::new(),
            launcher,
            scratchpad_visible: scratchpads,
            notif_counter: 0,
            windows_sig: 0,
        };

        Arc::new(Self {
            config_path,
            port: AtomicU16::new(port),
            inner: Mutex::new(inner),
            subs: Mutex::new(Vec::new()),
            clients: AtomicUsize::new(0),
            started: Instant::now(),
            hotkey_tid: AtomicU32::new(0),
            reloading: AtomicBool::new(false),
            shutdown: AtomicBool::new(false),
        })
    }

    pub fn port(&self) -> u16 {
        self.port.load(Ordering::Relaxed)
    }

    pub fn config_path(&self) -> &PathBuf {
        &self.config_path
    }

    pub fn uptime_secs(&self) -> u64 {
        self.started.elapsed().as_secs()
    }

    pub fn client_count(&self) -> usize {
        self.clients.load(Ordering::Relaxed)
    }

    pub fn is_shutting_down(&self) -> bool {
        self.shutdown.load(Ordering::Relaxed)
    }

    pub fn set_hotkey_thread_id(&self, tid: u32) {
        self.hotkey_tid.store(tid, Ordering::Relaxed);
    }

    pub fn hotkey_thread_id(&self) -> Option<u32> {
        let tid = self.hotkey_tid.load(Ordering::Relaxed);
        if tid == 0 { None } else { Some(tid) }
    }

    pub fn config(&self) -> Config {
        self.inner.lock().unwrap_or_else(|e| e.into_inner()).config.clone()
    }

    /// Subscribe to the SSE event stream.
    pub fn subscribe(&self) -> Receiver<SseEvent> {
        let (tx, rx) = mpsc::channel();
        self.subs.lock().unwrap_or_else(|e| e.into_inner()).push(tx);
        self.clients.fetch_add(1, Ordering::Relaxed);
        rx
    }

    pub fn client_disconnected(&self) {
        self.clients.fetch_sub(1, Ordering::Relaxed);
    }

    /// Fan out an event to every subscriber; slow or closed subscribers are dropped.
    pub fn broadcast(&self, name: &'static str, data: String) {
        let mut subs = self.subs.lock().unwrap_or_else(|e| e.into_inner());
        subs.retain(|tx| tx.send(SseEvent { name, data: data.clone() }).is_ok());
    }

    /// Full state snapshot sent on `state.get` and on the `state` SSE event.
    pub fn snapshot(&self) -> StateSnapshot {
        let inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        StateSnapshot {
            version: VERSION.to_string(),
            theme: inner.theme.clone(),
            themes: inner.themes.clone(),
            locale: inner.locale.clone(),
            locales: i18n::locale_metas(&inner.locales),
            strings: inner.strings.clone(),
            config: inner.config.to_json(),
            widgets: inner.widgets.clone(),
            layout: inner.layout.clone(),
            workspaces: inner.workspaces.clone(),
            active_workspace: inner.active_workspace,
            windows: inner.windows.clone(),
            metrics: inner.metrics.clone(),
            notifications: inner.notifications.clone(),
            launcher: inner.launcher.clone(),
            image: inner.config.widgets_config.image.clone(),
            uptime_secs: self.uptime_secs(),
        }
    }

    fn save_config(&self, cfg: &Config) {
        if let Err(err) = std::fs::write(&self.config_path, cfg.to_toml()) {
            eprintln!("Warning: cannot save configuration: {err}");
        }
    }

    fn add_notification(&self, title: &str, body: &str, level: &str) -> NotificationItem {
        let item = {
            let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            inner.notif_counter = inner.notif_counter.wrapping_add(1);
            let item = NotificationItem {
                id: format!("n{}", inner.notif_counter),
                title: crate::sanitize::text(title, ipc::TITLE_MAX),
                body: crate::sanitize::text(body, ipc::BODY_MAX),
                level: match level {
                    "warn" | "error" => level.to_string(),
                    _ => "info".to_string(),
                },
                time: now_ms(),
                read: false,
            };
            inner.notifications.push(item.clone());
            let max = inner.config.notifications.max as usize;
            if inner.notifications.len() > max {
                let overflow = inner.notifications.len() - max;
                inner.notifications.drain(0..overflow);
            }
            item
        };
        if let Ok(json) = serde_json::to_string(&item) {
            self.broadcast("notification", json);
        }
        item
    }

    /// Re-read the configuration file and apply it without restarting.
    pub fn reload_config(&self) -> Result<(), String> {
        self.reloading.store(true, Ordering::Relaxed);
        let result = self.reload_config_inner();
        self.reloading.store(false, Ordering::Relaxed);
        result
    }

    fn reload_config_inner(&self) -> Result<(), String> {
        let text = std::fs::read_to_string(&self.config_path)
            .map_err(|e| format!("Cannot read configuration: {e}"))?;
        let mut cfg = Config::from_toml(&text)?;
        cfg.server.port = self.port();
        let themes = theme::load_themes(paths::themes_dir().as_deref());
        let theme = theme::find_theme(&themes, &cfg.theme).unwrap_or_else(theme::default_theme);
        cfg.theme = theme.id.clone();
        let locales = i18n::load_locales(paths::locales_dir().as_deref());
        let (locale, strings) = i18n::strings_for(&locales, &cfg.locale);
        cfg.locale = locale.clone();
        {
            let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            inner.widgets = cfg.widgets_map();
            inner.layout = cfg.layout();
            inner.scratchpad_visible.resize(cfg.scratchpads.len(), false);
            inner.config = cfg;
            inner.themes = themes;
            inner.theme = theme;
            inner.locales = locales;
            inner.locale = locale;
            inner.strings = strings;
        }
        win::request_hotkey_reload(self);
        self.broadcast("config", json!({ "reloaded": true }).to_string());
        Ok(())
    }

    /// Execute one validated whitelisted command.
    pub fn execute(&self, cmd: Command) -> Result<Value, IpcError> {
        match cmd {
            Command::StateGet => Ok(serde_json::to_value(self.snapshot()).map_err(|e| IpcError::internal(e.to_string()))?),
            Command::DaemonStatus => Ok(json!({
                "version": VERSION,
                "uptimeSecs": self.uptime_secs(),
                "pid": std::process::id(),
                "port": self.port()
            })),
            Command::DaemonQuit => {
                self.shutdown.store(true, Ordering::Relaxed);
                let state = self as *const AppState as usize;
                std::thread::spawn(move || {
                    let _ = state;
                    std::thread::sleep(std::time::Duration::from_millis(150));
                    win::ensure_explorer();
                    std::process::exit(0);
                });
                Ok(json!({ "stopping": true }))
            }
            Command::ConfigReload => {
                self.reload_config().map_err(IpcError::invalid)?;
                Ok(json!({ "reloaded": true }))
            }
            Command::ThemeList => {
                let inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
                Ok(json!({ "themes": inner.themes }))
            }
            Command::ThemeSet { id } => {
                let theme = {
                    let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
                    let found = inner
                        .themes
                        .iter()
                        .find(|t| t.id == id)
                        .cloned()
                        .ok_or_else(|| IpcError::not_found(format!("Unknown theme \"{id}\"")))?;
                    inner.theme = found.clone();
                    inner.config.theme = found.id.clone();
                    let cfg = inner.config.clone();
                    drop(inner);
                    self.save_config(&cfg);
                    found
                };
                if let Ok(json) = serde_json::to_string(&theme) {
                    self.broadcast("theme", json);
                }
                Ok(json!({ "theme": theme }))
            }
            Command::LocaleList => {
                let inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
                Ok(json!({ "locales": i18n::locale_metas(&inner.locales) }))
            }
            Command::LocaleSet { code } => {
                let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
                if !inner.locales.contains_key(&code) {
                    return Err(IpcError::not_found(format!("Unknown locale \"{code}\"")));
                }
                let (resolved, strings) = i18n::strings_for(&inner.locales, &code);
                inner.locale = resolved.clone();
                inner.strings = strings;
                inner.config.locale = resolved.clone();
                let cfg = inner.config.clone();
                drop(inner);
                self.save_config(&cfg);
                Ok(json!({ "locale": resolved }))
            }
            Command::LayoutSet { mode } => {
                let layout = {
                    let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
                    inner.config.tiling.mode = mode;
                    inner.layout.mode = inner.config.tiling.mode.clone();
                    let layout = inner.layout.clone();
                    let cfg = inner.config.clone();
                    drop(inner);
                    self.save_config(&cfg);
                    layout
                };
                Ok(json!({ "layout": layout }))
            }
            Command::LayoutCycle => {
                let layout = {
                    let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
                    let next = if inner.config.tiling.mode == "master" { "dwindle" } else { "master" };
                    inner.config.tiling.mode = next.to_string();
                    inner.layout.mode = next.to_string();
                    let layout = inner.layout.clone();
                    let cfg = inner.config.clone();
                    drop(inner);
                    self.save_config(&cfg);
                    layout
                };
                Ok(json!({ "layout": layout }))
            }
            Command::TilingToggle => {
                let enabled = {
                    let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
                    let next = !inner.config.tiling.enabled;
                    inner.config.tiling.enabled = next;
                    inner.layout.enabled = next;
                    let cfg = inner.config.clone();
                    drop(inner);
                    self.save_config(&cfg);
                    next
                };
                Ok(json!({ "enabled": enabled }))
            }
            Command::TileNow => {
                let tiled = self.tick_tiling();
                Ok(json!({ "tiled": tiled }))
            }
            Command::WindowList => {
                let inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
                Ok(json!({ "windows": inner.windows }))
            }
            Command::WindowFocus { id } => {
                if win::focus_window(id) {
                    Ok(json!({ "focused": id }))
                } else {
                    Err(IpcError::not_found("Window not found"))
                }
            }
            Command::WindowClose { id } => {
                if win::close_window(id) {
                    Ok(json!({ "closed": id }))
                } else {
                    Err(IpcError::not_found("Window not found"))
                }
            }
            Command::WorkspaceSwitch { id } => {
                {
                    let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
                    inner.active_workspace = id;
                }
                self.tick_tiling_force_broadcast();
                Ok(json!({ "workspace": id }))
            }
            Command::ScratchpadToggle { slot } => {
                let (process, visible) = {
                    let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
                    let idx = (slot as usize).saturating_sub(1);
                    let process = inner
                        .config
                        .scratchpads
                        .get(idx)
                        .map(|p| p.process.clone())
                        .ok_or_else(|| IpcError::not_found("No scratchpad configured for this slot"))?;
                    if inner.scratchpad_visible.len() < idx + 1 {
                        inner.scratchpad_visible.resize(idx + 1, false);
                    }
                    let next = !inner.scratchpad_visible[idx];
                    inner.scratchpad_visible[idx] = next;
                    (process, next)
                };
                let raw = win::enumerate_windows();
                let mut touched = 0;
                for w in raw.iter().filter(|w| win::rule_matches(&process, &w.process, &w.title)) {
                    win::show_window(w.hwnd, visible);
                    if visible {
                        win::focus_window(w.hwnd);
                    }
                    touched += 1;
                }
                Ok(json!({ "visible": visible, "windows": touched }))
            }
            Command::WidgetToggle { name, enabled } => {
                let widgets = {
                    let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
                    inner.config.set_widget(&name, enabled);
                    inner.widgets = inner.config.widgets_map();
                    let cfg = inner.config.clone();
                    drop(inner);
                    self.save_config(&cfg);
                    widgets_from_cfg(&cfg)
                };
                Ok(json!({ "widgets": widgets }))
            }
            Command::WidgetSetImage { data_url } => {
                let image = {
                    let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
                    let safe = crate::sanitize::data_url(&data_url, ipc::DATA_URL_MAX)
                        .ok_or_else(|| IpcError::invalid("Invalid image data URL"))?;
                    inner.config.widgets_config.image = Some(safe.clone());
                    let cfg = inner.config.clone();
                    drop(inner);
                    self.save_config(&cfg);
                    safe
                };
                Ok(json!({ "image": image }))
            }
            Command::Notify { title, body, level } => {
                let item = self.add_notification(&title, &body, &level);
                Ok(json!({ "id": item.id }))
            }
            Command::NotificationClear => {
                let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
                inner.notifications.clear();
                Ok(json!({ "cleared": true }))
            }
            Command::LauncherQuery { query } => {
                let inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
                Ok(json!({ "results": crate::launcher::query(&inner.launcher, &query) }))
            }
            Command::LauncherLaunch { id } => {
                let entry = {
                    let inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
                    inner.launcher.iter().find(|e| e.id == id).cloned()
                }
                .ok_or_else(|| IpcError::not_found("Unknown launcher entry"))?;
                if entry.exec == "hyprlandcypher:settings" {
                    let _ = crate::client::open_ui(self.port());
                    return Ok(json!({ "launched": true }));
                }
                if !crate::launcher::is_safe_exec(&entry.exec) {
                    return Err(IpcError::invalid("Launcher entry target is not allowed"));
                }
                if entry.exec.starts_with("ms-settings:") {
                    let _ = std::process::Command::new("cmd")
                        .args(["/C", "start", "", &entry.exec])
                        .spawn();
                } else {
                    let _ = std::process::Command::new(&entry.exec).spawn();
                }
                Ok(json!({ "launched": true }))
            }
            Command::AudioLevels => {
                let inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
                Ok(json!({ "bands": inner.metrics.audio_bands }))
            }
        }
    }

    /// Handle a global hotkey action (called from the hotkey thread).
    pub fn handle_hotkey(&self, action: &str) {
        match action {
            "reload" => {
                let _ = self.reload_config();
            }
            "cycle_layout" => {
                let _ = self.execute(Command::LayoutCycle);
            }
            "toggle_tiling" => {
                let _ = self.execute(Command::TilingToggle);
            }
            "launcher" => {
                let _ = crate::client::open_ui(self.port());
            }
            other => {
                if let Some(rest) = other.strip_prefix("workspace:") {
                    if let Ok(id) = rest.parse::<u32>() {
                        if (1..=10).contains(&id) {
                            let _ = self.execute(Command::WorkspaceSwitch { id });
                            self.tick_tiling_force_broadcast();
                        }
                    }
                }
            }
        }
    }

    /// Sample metrics, store them and broadcast to UI clients. Returns the sample.
    pub fn tick_metrics(&self, collector: &mut MetricsCollector, include_audio: bool) -> Metrics {
        let sensitivity = self.config().widgets_config.cava_sensitivity;
        let metrics = collector.sample(sensitivity, include_audio);
        {
            let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            inner.metrics = metrics.clone();
        }
        if self.client_count() > 0 {
            if let Ok(json) = serde_json::to_string(&metrics) {
                self.broadcast("metrics", json);
            }
        }
        metrics
    }

    fn tick_tiling_force_broadcast(&self) -> usize {
        self.tick_tiling_impl(true)
    }

    /// Enumerate windows, assign workspaces, tile the active workspace and broadcast
    /// a new state snapshot when something changed. Returns the number of tiled windows.
    pub fn tick_tiling(&self) -> usize {
        self.tick_tiling_impl(false)
    }

    fn tick_tiling_impl(&self, force_broadcast: bool) -> usize {
        let raw = win::enumerate_windows();
        let fg = win::foreground();
        let (
            enabled,
            mode,
            ratio,
            gap,
            active,
            float_rules,
            ws_rules,
            outer_gap,
            bar_offset,
            previous_sig,
        ) = {
            let inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            (
                inner.config.tiling.enabled,
                inner.config.tiling.mode.clone(),
                inner.config.tiling.master_ratio,
                inner.config.tiling.gap as i32,
                inner.active_workspace,
                inner.config.float_rules.clone(),
                inner.config.workspace_rules.clone(),
                inner.config.gaps.outer as i32,
                (inner.config.bar.height + inner.config.bar.top + inner.config.bar.margin) as i32,
                inner.windows_sig,
            )
        };

        let minimized: HashSet<i64> = raw.iter().filter(|w| w.minimized).map(|w| w.hwnd).collect();
        let mut windows: Vec<WindowInfo> = Vec::with_capacity(raw.len());
        for w in &raw {
            let floating = float_rules.iter().any(|r| win::rule_matches(r, &w.process, &w.title));
            let workspace = ws_rules
                .iter()
                .find(|r| win::rule_matches(&r.process, &w.process, &w.title))
                .map(|r| r.workspace)
                .unwrap_or(active);
            windows.push(WindowInfo {
                id: w.hwnd,
                title: crate::sanitize::text(&w.title, 200),
                process: w.process.clone(),
                workspace,
                floating,
                focused: Some(w.hwnd) == fg,
                rect: w.rect.clone(),
            });
        }

        let mut tiled_count = 0usize;
        if enabled {
            let work = win::work_area(fg.or_else(|| windows.first().map(|w| w.id)));
            let area = Rect::new(
                work.x + outer_gap,
                work.y + bar_offset + outer_gap.min(0),
                (work.w - outer_gap * 2).max(200),
                (work.h - bar_offset - outer_gap).max(150),
            );
            let targets: Vec<usize> = windows
                .iter()
                .enumerate()
                .filter(|(_, w)| {
                    w.workspace == active && !w.floating && !minimized.contains(&w.id)
                })
                .map(|(i, _)| i)
                .collect();
            let rects = tiling::compute(&mode, targets.len(), area, ratio, gap);
            for (slot, &idx) in targets.iter().enumerate() {
                if let Some(rect) = rects.get(slot) {
                    let current = &windows[idx].rect;
                    if current.x != rect.x || current.y != rect.y || current.w != rect.w || current.h != rect.h {
                        win::set_rect(windows[idx].id, rect.clone());
                        windows[idx].rect = rect.clone();
                    }
                }
            }
            tiled_count = targets.len();

            // Workspace visibility: hide windows assigned to other workspaces, show active ones.
            for w in windows.iter().filter(|w| !w.floating) {
                if w.workspace != active {
                    if !minimized.contains(&w.id) {
                        win::show_window(w.id, false);
                    }
                } else if !minimized.contains(&w.id) {
                    win::show_window(w.id, true);
                }
            }
        }

        let workspaces = workspace_list(active, &windows, WORKSPACE_SLOTS);
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        windows.hash(&mut hasher);
        workspaces.hash(&mut hasher);
        let sig = hasher.finish();

        let changed = sig != previous_sig;
        {
            let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            inner.windows_sig = sig;
            inner.windows = windows;
            inner.workspaces = workspaces;
        }
        if changed || force_broadcast {
            if self.client_count() > 0 || force_broadcast {
                if let Ok(json) = serde_json::to_string(&self.snapshot()) {
                    self.broadcast("state", json);
                }
            }
        }
        tiled_count
    }
}

pub fn widgets_from_cfg(cfg: &Config) -> BTreeMap<String, bool> {
    cfg.widgets_map()
}

/// Spawn the background threads of the daemon (metrics, tiling, config watcher, hotkeys).
pub fn spawn_background_threads(state: Arc<AppState>) {
    // Metrics thread
    {
        let state = Arc::clone(&state);
        std::thread::Builder::new()
            .name("hypr-metrics".into())
            .spawn(move || {
                let mut collector = MetricsCollector::new();
                loop {
                    if state.is_shutting_down() {
                        break;
                    }
                    let clients = state.client_count();
                    state.tick_metrics(&mut collector, clients > 0);
                    let wait = if clients > 0 { 1000 } else { 3000 };
                    std::thread::sleep(std::time::Duration::from_millis(wait));
                }
            })
            .ok();
    }

    // Tiling thread
    {
        let state = Arc::clone(&state);
        std::thread::Builder::new()
            .name("hypr-tiling".into())
            .spawn(move || loop {
                if state.is_shutting_down() {
                    break;
                }
                let cfg = state.config();
                state.tick_tiling();
                let wait = cfg.tiling.poll_ms.clamp(100, 5000) as u64;
                std::thread::sleep(std::time::Duration::from_millis(wait));
            })
            .ok();
    }

    // Configuration watcher (mtime polling, 1 Hz to stay light on CPU)
    {
        let state = Arc::clone(&state);
        std::thread::Builder::new()
            .name("hypr-config-watch".into())
            .spawn(move || {
                let mut last: Option<std::time::SystemTime> = std::fs::metadata(state.config_path())
                    .and_then(|m| m.modified())
                    .ok();
                loop {
                    if state.is_shutting_down() {
                        break;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(1000));
                    let modified = std::fs::metadata(state.config_path()).and_then(|m| m.modified()).ok();
                    if modified.is_some() && modified != last {
                        last = modified;
                        if !state.reloading.load(Ordering::Relaxed) {
                            if let Err(err) = state.reload_config() {
                                let msg = crate::sanitize::text(&err, 180);
                                state.broadcast(
                                    "notification",
                                    serde_json::to_string(&NotificationItem {
                                        id: "config-error".into(),
                                        title: "Configuration error".into(),
                                        body: msg,
                                        level: "warn".into(),
                                        time: now_ms(),
                                        read: false,
                                    })
                                    .unwrap_or_default(),
                                );
                            }
                        }
                    }
                }
            })
            .ok();
    }

    // Global hotkeys
    {
        let state = Arc::clone(&state);
        std::thread::Builder::new()
            .name("hypr-hotkeys".into())
            .spawn(move || win::run_hotkey_loop(state))
            .ok();
    }
}

// Keep `now_secs` available for diagnostics and future event stamps.
#[allow(dead_code)]
pub fn event_time_secs() -> i64 {
    now_secs()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_state() -> (Arc<AppState>, PathBuf) {
        static COUNTER: AtomicUsize = AtomicUsize::new(0);
        let unique = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "hypr-test-{}-{}-{}",
            std::process::id(),
            unique,
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0)
        ));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("config.toml");
        let _ = std::fs::remove_file(&path);
        // Tiling disabled so tests never move real windows.
        let mut cfg = Config::default();
        cfg.tiling.enabled = false;
        cfg.server.port = 47999;
        std::fs::write(&path, cfg.to_toml()).unwrap();
        let state = AppState::new(path.clone(), None);
        (state, path)
    }

    #[test]
    fn commands_roundtrip_on_state() {
        let (state, path) = temp_state();
        let snap = state.execute(Command::StateGet).unwrap();
        assert_eq!(snap["version"], json!(VERSION));
        assert!(snap["themes"].as_array().unwrap().len() >= 1);
        assert!(snap["locales"].as_array().unwrap().len() >= 70);
        assert_eq!(snap["config"]["tiling"]["enabled"], json!(false));

        let status = state.execute(Command::DaemonStatus).unwrap();
        assert_eq!(status["port"], json!(47999));

        let themes = state.execute(Command::ThemeList).unwrap();
        let first = themes["themes"][0]["id"].as_str().unwrap().to_string();
        let set = state.execute(Command::ThemeSet { id: first.clone() }).unwrap();
        assert_eq!(set["theme"]["id"], json!(first));
        assert!(state.execute(Command::ThemeSet { id: "does-not-exist".into() }).is_err());

        let unknown = state.execute(Command::LocaleSet { code: "xx".into() });
        assert_eq!(unknown.unwrap_err().code, "NOT_FOUND");
        let _ = state.execute(Command::LocaleSet { code: "fr".into() }).unwrap();

        let layout = state.execute(Command::LayoutSet { mode: "master".into() }).unwrap();
        assert_eq!(layout["layout"]["mode"], json!("master"));
        let cycled = state.execute(Command::LayoutCycle).unwrap();
        assert_eq!(cycled["layout"]["mode"], json!("dwindle"));

        let toggled = state.execute(Command::TilingToggle).unwrap();
        assert_eq!(toggled["enabled"], json!(true));
        let _ = state.execute(Command::TilingToggle).unwrap();

        let widgets = state.execute(Command::WidgetToggle { name: "matrix".into(), enabled: true }).unwrap();
        assert_eq!(widgets["widgets"]["matrix"], json!(true));

        let note = state.execute(Command::Notify {
            title: "Hello".into(),
            body: "World".into(),
            level: "warn".into(),
        }).unwrap();
        assert!(note["id"].as_str().unwrap().starts_with('n'));
        let snap = state.execute(Command::StateGet).unwrap();
        assert_eq!(snap["notifications"].as_array().unwrap().len(), 1);
        let _ = state.execute(Command::NotificationClear).unwrap();
        let snap = state.execute(Command::StateGet).unwrap();
        assert_eq!(snap["notifications"].as_array().unwrap().len(), 0);

        let query = state.execute(Command::LauncherQuery { query: "note".into() }).unwrap();
        assert!(query["results"].as_array().is_some());
        let missing = state.execute(Command::LauncherLaunch { id: "nope".into() });
        assert_eq!(missing.unwrap_err().code, "NOT_FOUND");

        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn hot_reload_reads_new_config() {
        let (state, path) = temp_state();
        let mut cfg = Config::default();
        cfg.tiling.enabled = false;
        cfg.tiling.mode = "master".into();
        cfg.theme = "obsidian-dark".into();
        cfg.gaps.inner = 20;
        std::fs::write(&path, cfg.to_toml()).unwrap();
        state.reload_config().unwrap();
        let snap = state.snapshot();
        assert_eq!(snap.layout.mode, "master");
        assert_eq!(snap.theme.id, "obsidian-dark");
        assert_eq!(snap.config["gaps"]["inner"], json!(20));

        std::fs::write(&path, "this is not toml = = =").unwrap();
        assert!(state.reload_config().is_err());
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn subscribers_receive_broadcast() {
        let (state, path) = temp_state();
        let rx = state.subscribe();
        state.broadcast("config", "{}".into());
        let ev = rx.recv_timeout(std::time::Duration::from_secs(1)).unwrap();
        assert_eq!(ev.name, "config");
        assert_eq!(ev.data, "{}");
        assert_eq!(state.client_count(), 1);
        state.client_disconnected();
        assert_eq!(state.client_count(), 0);
        let _ = std::fs::remove_file(&path);
    }
}
