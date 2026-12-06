mod mock;
mod models;
mod settings;
mod tray;
mod windows;

use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        Mutex, RwLock,
    },
    time::Duration,
};

use models::{DockPosition, DockSnapshot, FullscreenBehavior, HitRegion, MockScenario, ThemeMode};
use settings::{PersistedSettings, WindowSettings};
use tauri::{AppHandle, Emitter, Manager, State, WebviewWindow, WindowEvent};

pub struct SharedState {
    pub snapshot: RwLock<DockSnapshot>,
    pub settings: Mutex<PersistedSettings>,
    pub settings_path: PathBuf,
    pub hit_regions: RwLock<Vec<HitRegion>>,
    pub dragging: AtomicBool,
    pub drag_offset: Mutex<(i32, i32)>,
    pub click_through: AtomicBool,
    pub panel_expanded: AtomicBool,
    /// Set when the user hid the dock explicitly (tray / close); fullscreen
    /// auto-dodge must not override it.
    pub user_hidden: AtomicBool,
}

impl SharedState {
    fn new(settings: PersistedSettings, settings_path: PathBuf) -> Self {
        Self {
            snapshot: RwLock::new(mock::snapshot(MockScenario::Live)),
            settings: Mutex::new(settings),
            settings_path,
            hit_regions: RwLock::new(Vec::new()),
            dragging: AtomicBool::new(false),
            drag_offset: Mutex::new((0, 0)),
            click_through: AtomicBool::new(true),
            panel_expanded: AtomicBool::new(false),
            user_hidden: AtomicBool::new(false),
        }
    }
}

fn emit_snapshot(app: &AppHandle) {
    let state = app.state::<SharedState>();
    let snapshot = state
        .snapshot
        .read()
        .unwrap_or_else(|error| error.into_inner())
        .clone();
    let _ = app.emit("glassdock://snapshot", snapshot);
}

fn emit_settings(app: &AppHandle) {
    let state = app.state::<SharedState>();
    let settings = state
        .settings
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .window
        .clone();
    let _ = app.emit("glassdock://settings", settings);
}

fn persist_settings(state: &SharedState) -> Result<(), String> {
    let settings = state
        .settings
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    settings::save(&state.settings_path, &settings)
}

#[tauri::command]
fn get_snapshot(state: State<'_, SharedState>) -> DockSnapshot {
    state
        .snapshot
        .read()
        .unwrap_or_else(|error| error.into_inner())
        .clone()
}

#[tauri::command]
fn get_settings(state: State<'_, SharedState>) -> WindowSettings {
    state
        .settings
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .window
        .clone()
}

#[tauri::command]
fn apply_mock_scenario(app: AppHandle, state: State<'_, SharedState>, scenario: MockScenario) {
    *state
        .snapshot
        .write()
        .unwrap_or_else(|error| error.into_inner()) = mock::snapshot(scenario);
    emit_snapshot(&app);
}

#[tauri::command]
fn respond_to_mock_approval(
    app: AppHandle,
    state: State<'_, SharedState>,
    session_id: String,
    approved: bool,
) -> bool {
    let changed = {
        let mut snapshot = state
            .snapshot
            .write()
            .unwrap_or_else(|error| error.into_inner());
        mock::respond_to_approval(&mut snapshot, &session_id, approved)
    };
    if changed {
        emit_snapshot(&app);
    }
    changed
}

#[tauri::command]
fn set_panel_expanded(state: State<'_, SharedState>, expanded: bool) {
    state.panel_expanded.store(expanded, Ordering::Release);
}

#[tauri::command]
fn update_hit_regions(state: State<'_, SharedState>, regions: Vec<HitRegion>) {
    let mut current = state
        .hit_regions
        .write()
        .unwrap_or_else(|error| error.into_inner());
    *current = regions.into_iter().filter(HitRegion::is_valid).collect();
}

fn update_dock_position(app: &AppHandle, position: DockPosition) -> Result<(), String> {
    let state = app.state::<SharedState>();
    let window = app
        .get_webview_window("main")
        .ok_or_else(|| "Main window unavailable".to_owned())?;
    {
        let mut settings = state
            .settings
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        settings.window.dock_position = position;
        match position {
            DockPosition::TopCenter => {
                settings.window.free_alignment = models::HorizontalAlignment::Center;
                settings.window.free_flow_up = false;
            }
            DockPosition::TopRight => {
                settings.window.free_alignment = models::HorizontalAlignment::Right;
                settings.window.free_flow_up = false;
            }
            DockPosition::BottomRight => {
                settings.window.free_alignment = models::HorizontalAlignment::Right;
                settings.window.free_flow_up = true;
            }
            DockPosition::FreeFloat => {}
        }
        windows::apply_dock_position(&window, &settings)?;
        settings::save(&state.settings_path, &settings)?;
    }
    emit_settings(app);
    Ok(())
}

#[tauri::command]
fn set_dock_position(app: AppHandle, position: DockPosition) -> Result<(), String> {
    update_dock_position(&app, position)
}

#[tauri::command]
fn set_theme_mode(
    app: AppHandle,
    state: State<'_, SharedState>,
    theme_mode: ThemeMode,
) -> Result<(), String> {
    state
        .settings
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .window
        .theme_mode = theme_mode;
    persist_settings(&state)?;
    emit_settings(&app);
    Ok(())
}

#[tauri::command]
fn set_fullscreen_behavior(
    app: AppHandle,
    state: State<'_, SharedState>,
    behavior: FullscreenBehavior,
) -> Result<(), String> {
    state
        .settings
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .window
        .fullscreen_behavior = behavior;
    persist_settings(&state)?;
    emit_settings(&app);
    Ok(())
}

#[tauri::command]
fn set_muted(app: AppHandle, state: State<'_, SharedState>, muted: bool) -> Result<(), String> {
    state
        .settings
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .window
        .mute_alerts = muted;
    persist_settings(&state)?;
    emit_settings(&app);
    Ok(())
}

#[tauri::command]
fn begin_drag(
    app: AppHandle,
    window: WebviewWindow,
    state: State<'_, SharedState>,
) -> Result<(), String> {
    windows::begin_drag(&window, &state)?;
    {
        let mut settings = state
            .settings
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        match settings.window.dock_position {
            DockPosition::TopCenter => {
                settings.window.free_alignment = models::HorizontalAlignment::Center;
                settings.window.free_flow_up = false;
            }
            DockPosition::TopRight => {
                settings.window.free_alignment = models::HorizontalAlignment::Right;
                settings.window.free_flow_up = false;
            }
            DockPosition::BottomRight => {
                settings.window.free_alignment = models::HorizontalAlignment::Right;
                settings.window.free_flow_up = true;
            }
            DockPosition::FreeFloat => {}
        }
        settings.window.dock_position = DockPosition::FreeFloat;
        settings::save(&state.settings_path, &settings)?;
    }
    emit_settings(&app);
    Ok(())
}

pub fn cycle_dock(app: &AppHandle) {
    let state = app.state::<SharedState>();
    let current = state
        .settings
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .window
        .dock_position;
    let next = match current {
        DockPosition::TopCenter => DockPosition::TopRight,
        DockPosition::TopRight => DockPosition::BottomRight,
        DockPosition::BottomRight => DockPosition::FreeFloat,
        DockPosition::FreeFloat => DockPosition::TopCenter,
    };
    let _ = update_dock_position(app, next);
}

pub fn toggle_theme(app: &AppHandle) {
    let state = app.state::<SharedState>();
    {
        let mut settings = state
            .settings
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        settings.window.theme_mode = match settings.window.theme_mode {
            ThemeMode::Obsidian => ThemeMode::Cloud,
            ThemeMode::Cloud | ThemeMode::System => ThemeMode::Obsidian,
        };
    }
    let _ = persist_settings(&state);
    emit_settings(app);
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let settings_path = app.path().app_config_dir()?.join("preferences.json");
            let persisted = settings::load(&settings_path);
            app.manage(SharedState::new(persisted, settings_path));

            let window = app
                .get_webview_window("main")
                .ok_or_else(|| "Main window was not created".to_owned())?;
            windows::initialize(&window)?;
            {
                let state = app.state::<SharedState>();
                windows::apply_dock_position(
                    &window,
                    &state
                        .settings
                        .lock()
                        .unwrap_or_else(|error| error.into_inner()),
                )?;
            }
            tray::initialize(app)?;
            windows::spawn_native_loop(app.handle().clone());

            let clock_app = app.handle().clone();
            std::thread::spawn(move || loop {
                std::thread::sleep(Duration::from_secs(5));
                let state = clock_app.state::<SharedState>();
                let changed = mock::tick(
                    &mut state
                        .snapshot
                        .write()
                        .unwrap_or_else(|error| error.into_inner()),
                );
                if changed {
                    emit_snapshot(&clock_app);
                }
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_snapshot,
            get_settings,
            apply_mock_scenario,
            respond_to_mock_approval,
            set_panel_expanded,
            update_hit_regions,
            set_dock_position,
            set_theme_mode,
            set_fullscreen_behavior,
            set_muted,
            begin_drag,
        ])
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                windows::hide_by_user(window.app_handle());
            }
        })
        .run(tauri::generate_context!())
        .expect("GlassDock could not start");
}
