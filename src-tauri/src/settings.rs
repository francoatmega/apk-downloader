//! Local settings. They never contain credentials (those live in the system vault).

use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Last destination folder used (RF-09).
    pub download_dir: Option<PathBuf>,
    /// apkeep path when it is not on the PATH (RF-03).
    pub apkeep_path: Option<PathBuf>,
    /// RF-14: device profile passed to apkeep.
    pub device: Option<String>,
    /// RF-14: locale passed to apkeep.
    pub locale: Option<String>,
    /// UI language (`pt` / `en`); empty follows the system.
    pub language: Option<String>,
    /// Optional new-version check on GitHub.
    pub check_updates: Option<bool>,
}

fn path(app: &AppHandle) -> Option<PathBuf> {
    app.path().app_config_dir().ok().map(|d| d.join("settings.json"))
}

pub fn load(app: &AppHandle) -> Settings {
    path(app)
        .and_then(|p| fs::read_to_string(p).ok())
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save(app: &AppHandle, s: &Settings) -> Result<(), String> {
    let p = path(app).ok_or("no config dir")?;
    if let Some(dir) = p.parent() {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string_pretty(s).map_err(|e| e.to_string())?;
    // write to a temp file and rename, so the file isn't corrupted if the app closes midway
    let tmp = p.with_extension("json.tmp");
    fs::write(&tmp, json).map_err(|e| e.to_string())?;
    fs::rename(&tmp, &p).map_err(|e| e.to_string())
}
