use tauri::{
    image::Image,
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    App, AppHandle, Emitter, Manager,
};

use crate::windows;

fn tray_image() -> Image<'static> {
    const SIZE: usize = 32;
    let mut pixels = vec![0_u8; SIZE * SIZE * 4];
    for y in 0..SIZE {
        for x in 0..SIZE {
            let edge = x.min(y).min(SIZE - 1 - x).min(SIZE - 1 - y);
            let rounded = (x >= 4 && x < 28 && y >= 4 && y < 28) || edge >= 4;
            let index = (y * SIZE + x) * 4;
            if rounded {
                let glow = ((x + y) as f32 / 62.0 * 40.0) as u8;
                pixels[index] = 15 + glow / 3;
                pixels[index + 1] = 30 + glow;
                pixels[index + 2] = 42 + glow;
                pixels[index + 3] = 244;
            }
        }
    }
    for y in 12..20 {
        for x in 8..24 {
            if y == 12 || y == 19 || x == 8 || x == 23 {
                let index = (y * SIZE + x) * 4;
                pixels[index] = 94;
                pixels[index + 1] = 234;
                pixels[index + 2] = 212;
                pixels[index + 3] = 255;
            }
        }
    }
    Image::new_owned(pixels, SIZE as u32, SIZE as u32)
}

fn show(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        windows::show(&window);
    }
}

pub fn initialize(app: &mut App) -> Result<(), Box<dyn std::error::Error>> {
    let show_item = MenuItem::with_id(app, "show", "显示 GlassDock", true, None::<&str>)?;
    let expand_item = MenuItem::with_id(app, "expand", "展开控制面板", true, None::<&str>)?;
    let hide_item = MenuItem::with_id(app, "hide", "隐藏到托盘", true, None::<&str>)?;
    let theme_item = MenuItem::with_id(app, "theme", "切换玻璃主题", true, None::<&str>)?;
    let dock_item = MenuItem::with_id(app, "dock", "切换停靠位置", true, None::<&str>)?;
    let quit_item = MenuItem::with_id(app, "quit", "退出 GlassDock", true, None::<&str>)?;
    let menu = Menu::with_items(
        app,
        &[
            &show_item,
            &expand_item,
            &hide_item,
            &theme_item,
            &dock_item,
            &quit_item,
        ],
    )?;

    TrayIconBuilder::with_id("glassdock-tray")
        .icon(tray_image())
        .tooltip("GlassDock · Offline Mock")
        .menu(&menu)
        .show_menu_on_left_click(true)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "show" => show(app),
            "expand" => {
                show(app);
                let _ = app.emit("glassdock://ui", "expand");
            }
            "hide" => {
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.hide();
                }
            }
            "theme" => crate::toggle_theme(app),
            "dock" => crate::cycle_dock(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .build(app)?;
    Ok(())
}
