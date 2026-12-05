use std::{collections::HashMap, fs, path::Path};

use serde::{Deserialize, Serialize};

use crate::models::{DockPosition, FullscreenBehavior, HorizontalAlignment, ThemeMode};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct WindowSettings {
    pub theme_mode: ThemeMode,
    pub dock_position: DockPosition,
    pub fullscreen_behavior: FullscreenBehavior,
    pub mute_alerts: bool,
    pub free_flow_up: bool,
    pub free_alignment: HorizontalAlignment,
}

impl Default for WindowSettings {
    fn default() -> Self {
        Self {
            theme_mode: ThemeMode::Obsidian,
            dock_position: DockPosition::TopCenter,
            fullscreen_behavior: FullscreenBehavior::AutoHide,
            mute_alerts: false,
            free_flow_up: false,
            free_alignment: HorizontalAlignment::Center,
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FreePosition {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PersistedSettings {
    #[serde(flatten)]
    pub window: WindowSettings,
    pub free_positions: HashMap<String, FreePosition>,
}

impl Default for PersistedSettings {
    fn default() -> Self {
        Self {
            window: WindowSettings::default(),
            free_positions: HashMap::new(),
        }
    }
}

pub fn load(path: &Path) -> PersistedSettings {
    fs::read_to_string(path)
        .ok()
        .and_then(|contents| serde_json::from_str(&contents).ok())
        .unwrap_or_default()
}

pub fn save(path: &Path, settings: &PersistedSettings) -> Result<(), String> {
    let parent = path
        .parent()
        .ok_or_else(|| "Invalid settings path".to_owned())?;
    fs::create_dir_all(parent).map_err(|_| "Could not create settings directory".to_owned())?;
    let contents = serde_json::to_string_pretty(settings)
        .map_err(|_| "Could not serialize settings".to_owned())?;
    let temporary = path.with_extension("json.tmp");
    fs::write(&temporary, contents).map_err(|_| "Could not write settings".to_owned())?;
    fs::rename(&temporary, path).map_err(|_| "Could not replace settings".to_owned())?;
    Ok(())
}
