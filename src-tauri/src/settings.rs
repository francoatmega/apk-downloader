//! Configurações locais. Nunca contêm credenciais (essas ficam no cofre do sistema).

use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Última pasta de destino usada (RF-09).
    pub download_dir: Option<PathBuf>,
    /// Caminho do apkeep quando não está no PATH (RF-03).
    pub apkeep_path: Option<PathBuf>,
    /// RF-14: perfil de dispositivo passado ao apkeep.
    pub device: Option<String>,
    /// RF-14: localidade passada ao apkeep.
    pub locale: Option<String>,
    /// Idioma da interface (`pt` / `en`); vazio segue o sistema.
    pub language: Option<String>,
    /// Checagem opcional de nova versão no GitHub.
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
    // grava num temporário e renomeia, para não corromper o arquivo se o app fechar no meio
    let tmp = p.with_extension("json.tmp");
    fs::write(&tmp, json).map_err(|e| e.to_string())?;
    fs::rename(&tmp, &p).map_err(|e| e.to_string())
}
