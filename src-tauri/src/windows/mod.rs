mod geometry;

use std::{
    ffi::c_void,
    mem::{size_of, zeroed},
    sync::atomic::Ordering,
    time::{Duration, Instant},
};

use ::windows::Win32::{
    Foundation::{HWND, POINT, RECT},
    Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE},
    Graphics::Gdi::{
        GetMonitorInfoW, MonitorFromWindow, HMONITOR, MONITORINFO, MONITOR_DEFAULTTONEAREST,
    },
    System::Threading::GetCurrentProcessId,
    UI::{
        HiDpi::GetDpiForWindow,
        Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON},
        WindowsAndMessaging::{
            GetClassNameW, GetCursorPos, GetForegroundWindow, GetWindowLongPtrW, GetWindowRect,
            GetWindowThreadProcessId, IsIconic, IsWindow, IsWindowVisible, SetWindowLongPtrW,
            SetWindowPos, GWL_EXSTYLE, GWL_STYLE, HWND_TOPMOST, SWP_FRAMECHANGED, SWP_NOACTIVATE,
            SWP_NOMOVE, SWP_NOSIZE, WS_CAPTION, WS_EX_APPWINDOW, WS_EX_NOACTIVATE,
            WS_EX_TOOLWINDOW, WS_EX_TRANSPARENT, WS_POPUP,
        },
    },
};
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, WebviewWindow};

use crate::{
    models::FullscreenBehavior,
    settings::{FreePosition, PersistedSettings},
    SharedState,
};
use geometry::Bounds;

fn hwnd(window: &WebviewWindow) -> Result<HWND, String> {
    window
        .hwnd()
        .map_err(|_| "Native HWND unavailable".to_owned())
}

fn bounds(rect: RECT) -> Bounds {
    Bounds {
        left: rect.left,
        top: rect.top,
        right: rect.right,
        bottom: rect.bottom,
    }
}

fn window_rect(handle: HWND) -> Option<Bounds> {
    let mut rect = RECT::default();
    unsafe {
        let _ = GetWindowRect(handle, &mut rect);
    }
    (rect.right > rect.left && rect.bottom > rect.top).then(|| bounds(rect))
}

fn monitor_info(handle: HWND) -> Option<MONITORINFO> {
    let monitor: HMONITOR = unsafe { MonitorFromWindow(handle, MONITOR_DEFAULTTONEAREST) };
    let mut info: MONITORINFO = unsafe { zeroed() };
    info.cbSize = size_of::<MONITORINFO>() as u32;
    unsafe {
        let _ = GetMonitorInfoW(monitor, &mut info);
    }
    (info.rcWork.right > info.rcWork.left && info.rcWork.bottom > info.rcWork.top).then_some(info)
}

fn dpi(handle: HWND) -> f64 {
    let value = unsafe { GetDpiForWindow(handle) };
    if value == 0 {
        1.0
    } else {
        value as f64 / 96.0
    }
}

fn cursor_position() -> (i32, i32) {
    let mut cursor = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut cursor);
    }
    (cursor.x, cursor.y)
}

fn left_button_down() -> bool {
    unsafe { (GetAsyncKeyState(VK_LBUTTON.0 as i32) as u16 & 0x8000) != 0 }
}

fn monitor_key(handle: HWND) -> Option<String> {
    let info = monitor_info(handle)?;
    let monitor = info.rcMonitor;
    let width = monitor.right - monitor.left;
    let height = monitor.bottom - monitor.top;
    Some(format!(
        "monitor:{},{}:{width}x{height}@{}",
        monitor.left,
        monitor.top,
        dpi(handle)
    ))
}

fn move_window(window: &WebviewWindow, x: i32, y: i32) {
    let app = window.app_handle().clone();
    let window = window.clone();
    let _ = app.run_on_main_thread(move || {
        let _ = window.set_position(PhysicalPosition::new(x, y));
    });
}

fn apply_window_styles(handle: HWND, ignored: bool) {
    unsafe {
        let current = GetWindowLongPtrW(handle, GWL_EXSTYLE) as u32;
        let mut next = (current | WS_EX_TOOLWINDOW.0 | WS_EX_NOACTIVATE.0) & !WS_EX_APPWINDOW.0;
        if ignored {
            next |= WS_EX_TRANSPARENT.0;
        } else {
            next &= !WS_EX_TRANSPARENT.0;
        }
        if next != current {
            SetWindowLongPtrW(handle, GWL_EXSTYLE, next as isize);
        }
    }
}

fn set_click_through(window: &WebviewWindow, state: &SharedState, ignored: bool) {
    if state.click_through.swap(ignored, Ordering::AcqRel) == ignored {
        return;
    }
    let app = window.app_handle().clone();
    let window = window.clone();
    let result = app.run_on_main_thread(move || {
        let _ = window.set_ignore_cursor_events(ignored);
        if let Ok(handle) = hwnd(&window) {
            apply_window_styles(handle, ignored);
        }
    });
    if result.is_err() {
        state.click_through.store(!ignored, Ordering::Release);
    }
}

pub fn initialize(window: &WebviewWindow) -> Result<(), String> {
    window
        .set_ignore_cursor_events(true)
        .map_err(|_| "Could not enable initial click-through".to_owned())?;
    let handle = hwnd(window)?;
    apply_window_styles(handle, true);
    unsafe {
        let border_color = DWMWA_COLOR_NONE;
        let _ = DwmSetWindowAttribute(
            handle,
            DWMWA_BORDER_COLOR,
            (&border_color as *const _) as *const c_void,
            size_of::<u32>() as u32,
        );
        let _ = SetWindowPos(
            handle,
            Some(HWND_TOPMOST),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED,
        );
    }
    Ok(())
}

fn show(window: &WebviewWindow) {
    let app = window.app_handle().clone();
    let window = window.clone();
    let _ = app.run_on_main_thread(move || {
        let _ = window.show();
        let _ = window.set_always_on_top(true);
    });
}

fn hide(window: &WebviewWindow) {
    let app = window.app_handle().clone();
    let window = window.clone();
    let _ = app.run_on_main_thread(move || {
        let _ = window.hide();
    });
}

/// Explicit user request (tray / close button) to show the dock.
pub fn show_by_user(app: &AppHandle) {
    app.state::<SharedState>()
        .user_hidden
        .store(false, Ordering::Release);
    if let Some(window) = app.get_webview_window("main") {
        show(&window);
    }
}

/// Explicit user request to hide the dock. Fullscreen auto-dodge will not
/// bring it back; only another explicit show does.
pub fn hide_by_user(app: &AppHandle) {
    app.state::<SharedState>()
        .user_hidden
        .store(true, Ordering::Release);
    if let Some(window) = app.get_webview_window("main") {
        hide(&window);
    }
}

pub fn apply_dock_position(
    window: &WebviewWindow,
    settings: &PersistedSettings,
) -> Result<(), String> {
    let handle = hwnd(window)?;
    let outer = window_rect(handle).ok_or_else(|| "Window bounds unavailable".to_owned())?;
    let info = monitor_info(handle).ok_or_else(|| "Monitor work area unavailable".to_owned())?;
    let saved = monitor_key(handle)
        .and_then(|key| settings.free_positions.get(&key).copied())
        .map(|point| (point.x, point.y));
    let (x, y) = geometry::preset_origin(
        settings.window.dock_position,
        bounds(info.rcWork),
        outer.width(),
        outer.height(),
        (outer.left, outer.top),
        saved,
    );
    move_window(window, x, y);
    Ok(())
}

pub fn begin_drag(window: &WebviewWindow, state: &SharedState) -> Result<(), String> {
    let handle = hwnd(window)?;
    let outer = window_rect(handle).ok_or_else(|| "Window bounds unavailable".to_owned())?;
    let (x, y) = cursor_position();
    *state
        .drag_offset
        .lock()
        .unwrap_or_else(|error| error.into_inner()) = (x - outer.left, y - outer.top);
    set_click_through(window, state, false);
    state.dragging.store(true, Ordering::Release);
    Ok(())
}

fn screen_regions(handle: HWND, state: &SharedState, outer: Bounds) -> Vec<(String, Bounds)> {
    let scale = dpi(handle);
    state
        .hit_regions
        .read()
        .unwrap_or_else(|error| error.into_inner())
        .iter()
        .map(|region| {
            (
                region.id.clone(),
                geometry::region_to_screen(outer.left, outer.top, region, scale),
            )
        })
        .collect()
}

fn finish_drag(app: &AppHandle, handle: HWND) {
    let state = app.state::<SharedState>();
    let Some(outer) = window_rect(handle) else {
        return;
    };
    let Some(info) = monitor_info(handle) else {
        return;
    };
    let Some(capsule) = screen_regions(handle, &state, outer)
        .into_iter()
        .find_map(|(id, rect)| (id == "capsule").then_some(rect))
    else {
        return;
    };
    let previous_flow_up = state
        .settings
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .window
        .free_flow_up;
    let snap = geometry::compute_snap(
        outer,
        capsule,
        bounds(info.rcWork),
        dpi(handle),
        previous_flow_up,
    );
    if let Some(window) = app.get_webview_window("main") {
        move_window(&window, snap.left, snap.top);
    }

    let public_settings = {
        let mut settings = state
            .settings
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        settings.window.dock_position = crate::models::DockPosition::FreeFloat;
        settings.window.free_flow_up = snap.flow_up;
        if let Some(key) = monitor_key(handle) {
            settings.free_positions.insert(
                key,
                FreePosition {
                    x: snap.left,
                    y: snap.top,
                },
            );
        }
        let _ = crate::settings::save(&state.settings_path, &settings);
        settings.window.clone()
    };
    let _ = app.emit("glassdock://settings", public_settings);
}

fn foreground_is_fullscreen(own: HWND) -> bool {
    unsafe {
        let foreground = GetForegroundWindow();
        if foreground == own
            || !IsWindowVisible(foreground).as_bool()
            || IsIconic(foreground).as_bool()
        {
            return false;
        }
        let mut process_id = 0_u32;
        let _ = GetWindowThreadProcessId(foreground, Some(&mut process_id));
        if process_id == GetCurrentProcessId() {
            return false;
        }
        let mut class = [0_u16; 64];
        let length = GetClassNameW(foreground, &mut class) as usize;
        let class_name = String::from_utf16_lossy(&class[..length.min(class.len())]);
        if matches!(class_name.as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd") {
            return false;
        }
        let Some(rect) = window_rect(foreground) else {
            return false;
        };
        let Some(info) = monitor_info(foreground) else {
            return false;
        };
        let style = GetWindowLongPtrW(foreground, GWL_STYLE) as u32;
        geometry::looks_fullscreen(
            rect,
            bounds(info.rcMonitor),
            style & WS_CAPTION.0 != 0,
            style & WS_POPUP.0 != 0,
        )
    }
}

/// Updates click-through from the cursor position. Returns whether the
/// cursor is over an interactive region and its distance to the nearest one.
fn update_hit_test(window: &WebviewWindow, state: &SharedState) -> Option<(bool, i32)> {
    let handle = hwnd(window).ok()?;
    let outer = window_rect(handle)?;
    let (x, y) = cursor_position();
    let regions = screen_regions(handle, state, outer);
    let interactive = regions.iter().any(|(_, rect)| rect.contains(x, y));
    let distance = regions
        .iter()
        .map(|(_, rect)| rect.distance_to(x, y))
        .min()
        .unwrap_or_else(|| outer.distance_to(x, y));
    set_click_through(window, state, !interactive);
    Some((interactive, distance))
}

pub fn spawn_native_loop(app: AppHandle) {
    std::thread::spawn(move || {
        let Some(window) = app.get_webview_window("main") else {
            return;
        };
        let Ok(handle) = hwnd(&window) else { return };
        let mut last_fullscreen = false;
        let mut hidden_for_fullscreen = false;
        let mut outside_click_armed = true;
        let mut last_fullscreen_check = Instant::now() - Duration::from_secs(1);

        loop {
            if !unsafe { IsWindow(Some(handle)).as_bool() } {
                break;
            }
            let state = app.state::<SharedState>();
            let dragging = state.dragging.load(Ordering::Acquire);
            let visible = unsafe { IsWindowVisible(handle).as_bool() };
            let expanded = state.panel_expanded.load(Ordering::Acquire);
            let mut cursor_distance = i32::MAX;

            let interactive = if dragging {
                outside_click_armed = true;
                if left_button_down() {
                    let (x, y) = cursor_position();
                    let offset = *state
                        .drag_offset
                        .lock()
                        .unwrap_or_else(|error| error.into_inner());
                    move_window(&window, x - offset.0, y - offset.1);
                } else {
                    state.dragging.store(false, Ordering::Release);
                    finish_drag(&app, handle);
                }
                None
            } else if visible {
                update_hit_test(&window, &state).map(|(interactive, distance)| {
                    cursor_distance = distance;
                    interactive
                })
            } else {
                None
            };

            if !left_button_down() {
                outside_click_armed = true;
            } else if outside_click_armed && expanded && interactive == Some(false) {
                let _ = app.emit("glassdock://ui", "collapse");
                outside_click_armed = false;
            }

            if last_fullscreen_check.elapsed() >= Duration::from_millis(450) {
                last_fullscreen_check = Instant::now();
                let fullscreen = foreground_is_fullscreen(handle);
                let behavior = state
                    .settings
                    .lock()
                    .unwrap_or_else(|error| error.into_inner())
                    .window
                    .fullscreen_behavior;
                if fullscreen != last_fullscreen {
                    let _ = app.emit("glassdock://fullscreen", fullscreen);
                    last_fullscreen = fullscreen;
                }
                let user_hidden = state.user_hidden.load(Ordering::Acquire);
                if fullscreen && behavior == FullscreenBehavior::AutoHide {
                    if !hidden_for_fullscreen {
                        hidden_for_fullscreen = true;
                        if !user_hidden {
                            hide(&window);
                        }
                    }
                } else if hidden_for_fullscreen {
                    hidden_for_fullscreen = false;
                    if !user_hidden {
                        show(&window);
                    }
                }
            }

            std::thread::sleep(geometry::poll_interval(
                dragging,
                visible,
                cursor_distance,
                expanded,
            ));
        }
    });
}
