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
    models::{DockPosition, FullscreenBehavior},
    settings::{FreePosition, PersistedSettings},
    SharedState,
};

const EDGE_MARGIN: i32 = 8;
const SNAP_DISTANCE: f64 = 32.0;

fn hwnd(window: &WebviewWindow) -> Result<HWND, String> {
    window
        .hwnd()
        .map_err(|_| "Native HWND unavailable".to_owned())
}

fn window_rect(handle: HWND) -> Option<RECT> {
    let mut rect = RECT::default();
    unsafe {
        let _ = GetWindowRect(handle, &mut rect);
    }
    (rect.right > rect.left && rect.bottom > rect.top).then_some(rect)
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

pub fn show(window: &WebviewWindow) {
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

pub fn apply_dock_position(
    window: &WebviewWindow,
    settings: &PersistedSettings,
) -> Result<(), String> {
    let handle = hwnd(window)?;
    let outer = window_rect(handle).ok_or_else(|| "Window bounds unavailable".to_owned())?;
    let info = monitor_info(handle).ok_or_else(|| "Monitor work area unavailable".to_owned())?;
    let work = info.rcWork;
    let width = outer.right - outer.left;
    let height = outer.bottom - outer.top;
    let (x, y) = match settings.window.dock_position {
        DockPosition::TopCenter => (
            work.left + (work.right - work.left - width) / 2,
            work.top + 4,
        ),
        DockPosition::TopRight => (work.right - width - 12, work.top + 4),
        DockPosition::BottomRight => (work.right - width - 12, work.bottom - height - 4),
        DockPosition::FreeFloat => {
            let saved =
                monitor_key(handle).and_then(|key| settings.free_positions.get(&key).copied());
            (
                saved.map_or(outer.left, |point| point.x),
                saved.map_or(outer.top, |point| point.y),
            )
        }
    };
    let x = x.clamp(work.left - width + 48, work.right - 48);
    let y = y.clamp(work.top - height + 48, work.bottom - 48);
    move_window(window, x, y);
    Ok(())
}

pub fn begin_drag(window: &WebviewWindow, state: &SharedState) -> Result<(), String> {
    let handle = hwnd(window)?;
    let outer = window_rect(handle).ok_or_else(|| "Window bounds unavailable".to_owned())?;
    let mut cursor = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut cursor);
    }
    *state
        .drag_offset
        .lock()
        .unwrap_or_else(|error| error.into_inner()) = (cursor.x - outer.left, cursor.y - outer.top);
    set_click_through(window, state, false);
    state.dragging.store(true, Ordering::Release);
    Ok(())
}

fn capsule_screen_rect(handle: HWND, state: &SharedState, outer: RECT) -> Option<RECT> {
    let regions = state
        .hit_regions
        .read()
        .unwrap_or_else(|error| error.into_inner());
    let capsule = regions.iter().find(|region| region.id == "capsule")?;
    let scale = dpi(handle);
    Some(RECT {
        left: outer.left + (capsule.left * scale).round() as i32,
        top: outer.top + (capsule.top * scale).round() as i32,
        right: outer.left + ((capsule.left + capsule.width) * scale).round() as i32,
        bottom: outer.top + ((capsule.top + capsule.height) * scale).round() as i32,
    })
}

fn finish_drag(app: &AppHandle, handle: HWND) {
    let state = app.state::<SharedState>();
    let Some(mut outer) = window_rect(handle) else {
        return;
    };
    let Some(info) = monitor_info(handle) else {
        return;
    };
    let work = info.rcWork;
    let scale = dpi(handle);
    let Some(mut capsule) = capsule_screen_rect(handle, &state, outer) else {
        return;
    };

    let capsule_width = capsule.right - capsule.left;
    let capsule_height = capsule.bottom - capsule.top;
    let flow_up = (capsule.top + capsule.bottom) / 2 > (work.top + work.bottom) / 2;
    let previous_flow_up = state
        .settings
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .window
        .free_flow_up;
    if flow_up != previous_flow_up {
        let delta = ((outer.bottom - outer.top) as f64 - capsule_height as f64 - 20.0 * scale)
            .round() as i32;
        outer.top += if flow_up { -delta } else { delta };
        outer.bottom += if flow_up { -delta } else { delta };
    }

    let left_gap = capsule.left - work.left - EDGE_MARGIN;
    let center_gap = (capsule.left + capsule.right - work.left - work.right) / 2;
    let right_gap = work.right - capsule.right - EDGE_MARGIN;
    let candidates = [left_gap.abs(), center_gap.abs(), right_gap.abs()];
    let nearest = candidates
        .iter()
        .enumerate()
        .min_by_key(|(_, distance)| *distance)
        .map(|(index, _)| index)
        .unwrap_or(0);
    let horizontal_gap = [left_gap, center_gap, right_gap][nearest];
    if horizontal_gap.abs() as f64 <= SNAP_DISTANCE * scale {
        let adjustment = match nearest {
            0 => -left_gap,
            1 => -center_gap,
            _ => right_gap,
        };
        outer.left += adjustment;
        outer.right += adjustment;
        capsule.left += adjustment;
        capsule.right += adjustment;
    }

    let vertical_gap = if flow_up {
        work.bottom - capsule.bottom - EDGE_MARGIN
    } else {
        capsule.top - work.top - EDGE_MARGIN
    };
    if vertical_gap.abs() as f64 <= SNAP_DISTANCE * scale {
        let adjustment = if flow_up { vertical_gap } else { -vertical_gap };
        outer.top += adjustment;
        outer.bottom += adjustment;
        capsule.top += adjustment;
        capsule.bottom += adjustment;
    }

    let clamped_left = capsule.left.clamp(
        work.left + 4,
        (work.right - capsule_width - 4).max(work.left + 4),
    );
    let clamped_top = capsule.top.clamp(
        work.top + 4,
        (work.bottom - capsule_height - 4).max(work.top + 4),
    );
    outer.left += clamped_left - capsule.left;
    outer.top += clamped_top - capsule.top;
    if let Some(window) = app.get_webview_window("main") {
        move_window(&window, outer.left, outer.top);
    }

    let public_settings = {
        let mut settings = state
            .settings
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        settings.window.dock_position = DockPosition::FreeFloat;
        settings.window.free_flow_up = flow_up;
        if let Some(key) = monitor_key(handle) {
            settings.free_positions.insert(
                key,
                FreePosition {
                    x: outer.left,
                    y: outer.top,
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
        let monitor = info.rcMonitor;
        let covers_monitor = rect.left <= monitor.left + 1
            && rect.top <= monitor.top + 1
            && rect.right >= monitor.right - 1
            && rect.bottom >= monitor.bottom - 1;
        let style = GetWindowLongPtrW(foreground, GWL_STYLE) as u32;
        covers_monitor && (style & WS_CAPTION.0 == 0 || style & WS_POPUP.0 != 0)
    }
}

fn update_hit_test(window: &WebviewWindow, state: &SharedState) -> Option<bool> {
    let Ok(handle) = hwnd(window) else {
        return None;
    };
    if state.dragging.load(Ordering::Acquire) {
        set_click_through(window, state, false);
        return Some(true);
    }
    let mut cursor = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut cursor);
    }
    let Some(outer) = window_rect(handle) else {
        return None;
    };
    let scale = dpi(handle);
    let interactive = {
        let regions = state
            .hit_regions
            .read()
            .unwrap_or_else(|error| error.into_inner());
        regions.iter().any(|region| {
            let left = outer.left + (region.left * scale).round() as i32;
            let top = outer.top + (region.top * scale).round() as i32;
            let right = outer.left + ((region.left + region.width) * scale).round() as i32;
            let bottom = outer.top + ((region.top + region.height) * scale).round() as i32;
            cursor.x >= left && cursor.x < right && cursor.y >= top && cursor.y < bottom
        })
    };
    set_click_through(window, state, !interactive);
    Some(interactive)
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
            let interactive = if state.dragging.load(Ordering::Acquire) {
                outside_click_armed = true;
                unsafe {
                    let pressed = (GetAsyncKeyState(VK_LBUTTON.0 as i32) as u16 & 0x8000) != 0;
                    if pressed {
                        let mut cursor = POINT::default();
                        let _ = GetCursorPos(&mut cursor);
                        let offset = *state
                            .drag_offset
                            .lock()
                            .unwrap_or_else(|error| error.into_inner());
                        move_window(&window, cursor.x - offset.0, cursor.y - offset.1);
                    } else {
                        state.dragging.store(false, Ordering::Release);
                        finish_drag(&app, handle);
                    }
                }
                None
            } else {
                update_hit_test(&window, &state)
            };

            let pressed = unsafe { (GetAsyncKeyState(VK_LBUTTON.0 as i32) as u16 & 0x8000) != 0 };
            if !pressed {
                outside_click_armed = true;
            } else if outside_click_armed
                && state.panel_expanded.load(Ordering::Acquire)
                && interactive == Some(false)
            {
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
                if fullscreen && behavior == FullscreenBehavior::AutoHide {
                    if !hidden_for_fullscreen {
                        hide(&window);
                        hidden_for_fullscreen = true;
                    }
                } else if hidden_for_fullscreen {
                    show(&window);
                    hidden_for_fullscreen = false;
                }
            }
            std::thread::sleep(Duration::from_millis(16));
        }
    });
}
