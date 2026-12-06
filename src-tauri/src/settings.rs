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

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PersistedSettings {
    #[serde(flatten)]
    pub window: WindowSettings,
    pub free_positions: HashMap<String, FreePosition>,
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

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "glassdock-test-{name}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        ));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn missing_file_loads_defaults() {
        let dir = temp_dir("missing");
        let settings = load(&dir.join("preferences.json"));
        assert_eq!(settings.window.dock_position, DockPosition::TopCenter);
        assert_eq!(settings.window.theme_mode, ThemeMode::Obsidian);
        assert!(settings.free_positions.is_empty());
    }

    #[test]
    fn save_then_load_round_trips_and_creates_directory() {
        let dir = temp_dir("roundtrip");
        let path = dir.join("nested").join("preferences.json");
        let mut settings = PersistedSettings::default();
        settings.window.theme_mode = ThemeMode::Cloud;
        settings.window.dock_position = DockPosition::BottomRight;
        settings.window.mute_alerts = true;
        settings
            .free_positions
            .insert("monitor:0,0:1920x1080@1".into(), FreePosition { x: 12, y: 34 });
        save(&path, &settings).expect("save should succeed");
        assert!(!path.with_extension("json.tmp").exists(), "temp file is renamed away");

        let loaded = load(&path);
        assert_eq!(loaded.window.theme_mode, ThemeMode::Cloud);
        assert_eq!(loaded.window.dock_position, DockPosition::BottomRight);
        assert!(loaded.window.mute_alerts);
        let point = loaded.free_positions["monitor:0,0:1920x1080@1"];
        assert_eq!((point.x, point.y), (12, 34));

        // Overwriting an existing file also works (rename over target).
        save(&path, &PersistedSettings::default()).expect("overwrite should succeed");
        assert_eq!(load(&path).window.theme_mode, ThemeMode::Obsidian);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn corrupt_file_falls_back_to_defaults() {
        let dir = temp_dir("corrupt");
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("preferences.json");
        fs::write(&path, "{ not json").unwrap();
        assert_eq!(load(&path).window.dock_position, DockPosition::TopCenter);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn partial_file_keeps_known_fields_and_defaults_the_rest() {
        let dir = temp_dir("partial");
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("preferences.json");
        fs::write(&path, r#"{ "themeMode": "cloud", "unknownField": 1 }"#).unwrap();
        let loaded = load(&path);
        assert_eq!(loaded.window.theme_mode, ThemeMode::Cloud);
        assert_eq!(loaded.window.dock_position, DockPosition::TopCenter);
        assert_eq!(loaded.window.fullscreen_behavior, FullscreenBehavior::AutoHide);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn persisted_file_contains_only_window_preferences() {
        let json = serde_json::to_value(PersistedSettings::default()).unwrap();
        let keys: Vec<_> = json.as_object().unwrap().keys().cloned().collect();
        let allowed = [
            "themeMode",
            "dockPosition",
            "fullscreenBehavior",
            "muteAlerts",
            "freeFlowUp",
            "freeAlignment",
            "freePositions",
        ];
        for key in keys {
            assert!(allowed.contains(&key.as_str()), "unexpected persisted key {key}");
        }
    }
}
