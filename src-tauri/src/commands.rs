//! Commands called by the UI. All business rules live in `apkdl-core`;
//! this file only orchestrates.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use apkdl_core::apkeep::{self, ApkeepInfo, DetectError, INSTALL_URL, MIN_VERSION};
use apkdl_core::{ApkeepError, ErrorKind};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

use crate::login::{self, LoginError, DEVICES_URL, EMBEDDED_SETUP};
use crate::provider::{AuthStatus, DownloadOptions, Provider, GOOGLE_PLAY};
use crate::settings::{self, Settings};
use crate::state::AppState;
use crate::vault::{self, Session};

// ---------- errors ----------

#[derive(Debug, Serialize)]
pub struct CmdError {
    pub code: String,
    /// Technical detail, always masked.
    pub detail: String,
}

impl CmdError {
    fn new(code: &str, detail: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            detail: apkdl_core::mask_secrets(&detail.into()),
        }
    }
}

impl From<ApkeepError> for CmdError {
    fn from(e: ApkeepError) -> Self {
        Self {
            code: e.kind.code().into(),
            detail: e.detail,
        }
    }
}

impl From<LoginError> for CmdError {
    fn from(e: LoginError) -> Self {
        let detail = match &e {
            LoginError::Webview(d) => d.clone(),
            _ => String::new(),
        };
        CmdError::new(e.code(), detail)
    }
}

type CmdResult<T> = Result<T, CmdError>;

fn internal(e: impl std::fmt::Display) -> CmdError {
    CmdError::new("internal", e.to_string())
}

/// Ensures a flag goes back to `false` even if the command fails.
struct FlagGuard<'a>(&'a AtomicBool);
impl Drop for FlagGuard<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}
fn take_flag<'a>(flag: &'a AtomicBool, busy_code: &str) -> CmdResult<FlagGuard<'a>> {
    if flag.swap(true, Ordering::SeqCst) {
        return Err(CmdError::new(busy_code, ""));
    }
    Ok(FlagGuard(flag))
}

// ---------- apkeep (RF-03) ----------

#[derive(Serialize)]
pub struct ApkeepStatus {
    ok: bool,
    code: Option<&'static str>,
    path: Option<String>,
    version: Option<String>,
    found_version: Option<String>,
    detail: Option<String>,
    min_version: String,
    install_url: &'static str,
}

fn status_of(r: Result<ApkeepInfo, DetectError>) -> ApkeepStatus {
    let (a, b, c) = MIN_VERSION;
    let mut s = ApkeepStatus {
        ok: false,
        code: None,
        path: None,
        version: None,
        found_version: None,
        detail: None,
        min_version: format!("{a}.{b}.{c}"),
        install_url: INSTALL_URL,
    };
    match r {
        Ok(info) => {
            s.ok = true;
            s.version = Some(info.version_string());
            s.path = Some(info.path.display().to_string());
        }
        Err(e) => {
            s.code = Some(e.code());
            match e {
                DetectError::NotFound => {}
                DetectError::TooOld { path, found } => {
                    s.path = Some(path.display().to_string());
                    s.found_version = Some(found);
                }
                DetectError::Broken { path, detail } => {
                    s.path = Some(path.display().to_string());
                    s.detail = Some(apkdl_core::mask_secrets(&detail));
                }
            }
        }
    }
    s
}

async fn detect(configured: Option<PathBuf>) -> Result<ApkeepInfo, DetectError> {
    tauri::async_runtime::spawn_blocking(move || apkeep::detect(configured.as_deref()))
        .await
        .unwrap_or(Err(DetectError::NotFound))
}

async fn require_apkeep(state: &AppState) -> CmdResult<ApkeepInfo> {
    detect(state.settings().apkeep_path)
        .await
        .map_err(|e| CmdError::new(&format!("apkeep_{}", e.code()), ""))
}

#[tauri::command]
pub async fn check_apkeep(state: State<'_, AppState>) -> CmdResult<ApkeepStatus> {
    Ok(status_of(detect(state.settings().apkeep_path).await))
}

#[tauri::command]
pub async fn pick_apkeep(app: AppHandle, state: State<'_, AppState>) -> CmdResult<ApkeepStatus> {
    let handle = app.clone();
    let picked = tauri::async_runtime::spawn_blocking(move || handle.dialog().file().blocking_pick_file())
        .await
        .map_err(internal)?;
    let Some(path) = picked.and_then(|p| p.into_path().ok()) else {
        return Ok(status_of(detect(state.settings().apkeep_path).await));
    };
    let status = status_of(detect(Some(path.clone())).await);
    if status.ok {
        let mut s = state.settings.lock().unwrap_or_else(|e| e.into_inner());
        s.apkeep_path = Some(path);
        settings::save(&app, &s).map_err(internal)?;
    }
    Ok(status)
}

// ---------- input (RF-01, RF-02) ----------

#[tauri::command]
pub fn parse_input(text: String) -> CmdResult<String> {
    GOOGLE_PLAY.parse_input(&text).map_err(|e| CmdError::new(e.code(), ""))
}

// ---------- state and settings ----------

#[derive(Serialize)]
pub struct UiState {
    settings: Settings,
    account: Option<String>,
    download_dir: Option<String>,
    devices_url: &'static str,
    version: String,
}

fn effective_download_dir(app: &AppHandle, s: &Settings) -> Option<PathBuf> {
    s.download_dir
        .clone()
        .filter(|d| d.is_dir())
        .or_else(|| app.path().download_dir().ok())
}

#[tauri::command]
pub fn get_state(app: AppHandle, state: State<'_, AppState>) -> UiState {
    let s = state.settings();
    let account = match GOOGLE_PLAY.auth_status() {
        AuthStatus::Active { email } => Some(email),
        AuthStatus::None => None,
    };
    UiState {
        download_dir: effective_download_dir(&app, &s).map(|d| d.display().to_string()),
        settings: s,
        account,
        devices_url: DEVICES_URL,
        version: app.package_info().version.to_string(),
    }
}

#[tauri::command]
pub async fn pick_folder(app: AppHandle, state: State<'_, AppState>) -> CmdResult<Option<String>> {
    let handle = app.clone();
    let picked = tauri::async_runtime::spawn_blocking(move || handle.dialog().file().blocking_pick_folder())
        .await
        .map_err(internal)?;
    let Some(dir) = picked.and_then(|p| p.into_path().ok()) else {
        return Ok(None);
    };
    let mut s = state.settings.lock().unwrap_or_else(|e| e.into_inner());
    s.download_dir = Some(dir.clone());
    settings::save(&app, &s).map_err(internal)?;
    Ok(Some(dir.display().to_string()))
}

#[derive(Deserialize)]
pub struct SettingsPatch {
    device: Option<String>,
    locale: Option<String>,
    language: Option<String>,
    check_updates: Option<bool>,
    /// `true` goes back to looking for apkeep on the PATH only.
    #[serde(default)]
    reset_apkeep_path: bool,
}

fn clean_option(v: Option<String>) -> CmdResult<Option<String>> {
    match v.map(|s| s.trim().to_string()).filter(|s| !s.is_empty()) {
        None => Ok(None),
        Some(s) if apkeep::is_valid_option_value(&s) => Ok(Some(s)),
        Some(_) => Err(CmdError::new("invalid_option", "")),
    }
}

#[tauri::command]
pub fn save_settings(app: AppHandle, state: State<'_, AppState>, patch: SettingsPatch) -> CmdResult<Settings> {
    let device = clean_option(patch.device)?;
    let locale = clean_option(patch.locale)?;
    let mut s = state.settings.lock().unwrap_or_else(|e| e.into_inner());
    s.device = device;
    s.locale = locale;
    s.language = patch.language.filter(|l| matches!(l.as_str(), "pt" | "en"));
    s.check_updates = patch.check_updates;
    if patch.reset_apkeep_path {
        s.apkeep_path = None;
    }
    settings::save(&app, &s).map_err(internal)?;
    Ok(s.clone())
}

// ---------- login (RF-04 to RF-07) ----------

async fn exchange_and_store(info: ApkeepInfo, email: String, oauth: String) -> CmdResult<String> {
    let em = email.clone();
    let aas = tauri::async_runtime::spawn_blocking(move || {
        let never = AtomicBool::new(false);
        apkeep::exchange_token(&info.path, &em, &oauth, &never)
    })
    .await
    .map_err(internal)??;
    vault::store(
        GOOGLE_PLAY.id(),
        &Session {
            email: email.clone(),
            aas_token: aas,
        },
    )
    .map_err(|e| CmdError::new("vault", e))?;
    Ok(email)
}

fn check_email(email: &str) -> CmdResult<String> {
    let e = email.trim().to_string();
    if apkeep::is_valid_email(&e) {
        Ok(e)
    } else {
        Err(CmdError::new("invalid_email", ""))
    }
}

/// Opens the sign-in window, captures the token, exchanges it for the AAS token and stores it in the vault.
/// Returns the account e-mail.
#[tauri::command]
pub async fn login(
    app: AppHandle,
    state: State<'_, AppState>,
    email: String,
    window_title: String,
) -> CmdResult<String> {
    let email = check_email(&email)?;
    let _busy = take_flag(&state.logging_in, "login_busy")?;
    let info = require_apkeep(&state).await?;
    let oauth = login::capture_oauth_token(&app, &window_title).await?;
    // Captured: exchange right away (the oauth_token is valid for only a few minutes).
    exchange_and_store(info, email, oauth).await
}

#[tauri::command]
pub fn cancel_login(app: AppHandle) {
    login::close_login_window(&app);
}

/// Plan B: opens the sign-in page in the default browser.
#[tauri::command]
pub fn open_manual_login(app: AppHandle) -> CmdResult<()> {
    app.opener().open_url(EMBEDDED_SETUP, None::<&str>).map_err(internal)
}

/// Plan B: the user pastes the cookie; the exchange stays automatic.
#[tauri::command]
pub async fn manual_login(state: State<'_, AppState>, email: String, cookie: String) -> CmdResult<String> {
    let email = check_email(&email)?;
    let oauth = apkeep::extract_oauth_token(&cookie).ok_or_else(|| CmdError::new("invalid_cookie", ""))?;
    let _busy = take_flag(&state.logging_in, "login_busy")?;
    let info = require_apkeep(&state).await?;
    exchange_and_store(info, email, oauth).await
}

/// RF-12: deletes the token from the vault and clears the sign-in window cookies.
#[tauri::command]
pub async fn logout(app: AppHandle) -> CmdResult<&'static str> {
    login::close_login_window(&app);
    GOOGLE_PLAY.logout().map_err(|e| CmdError::new("vault", e))?;
    login::clear_browsing_data(&app).map_err(internal)?;
    Ok(DEVICES_URL)
}

// ---------- download (RF-08 to RF-11, RF-13) ----------

#[derive(Serialize)]
pub struct FileOut {
    path: String,
    name: String,
    size: u64,
}

#[derive(Serialize)]
pub struct DownloadOut {
    package_id: String,
    files: Vec<FileOut>,
    total_bytes: u64,
    /// Item to highlight in "Show in folder".
    reveal: Option<String>,
}

#[derive(Clone, Serialize)]
struct Progress {
    package_id: String,
    bytes: u64,
}

#[tauri::command]
pub async fn download(app: AppHandle, state: State<'_, AppState>, input: String) -> CmdResult<DownloadOut> {
    let package_id = GOOGLE_PLAY
        .parse_input(&input)
        .map_err(|e| CmdError::new(e.code(), ""))?;

    if matches!(GOOGLE_PLAY.auth_status(), AuthStatus::None) {
        return Err(CmdError::new("no_session", ""));
    }

    let _busy = take_flag(&state.downloading, "download_busy")?;
    let info = require_apkeep(&state).await?;
    let s = state.settings();
    let dest = effective_download_dir(&app, &s).ok_or_else(|| CmdError::new("write", "no download dir"))?;

    let cancel: Arc<AtomicBool> = state.cancel_download.clone();
    cancel.store(false, Ordering::SeqCst);

    let handle = app.clone();
    let pkg = package_id.clone();
    let result = tauri::async_runtime::spawn_blocking(move || {
        let opts = DownloadOptions {
            tool: &info.path,
            device: s.device.as_deref(),
            locale: s.locale.as_deref(),
        };
        let mut on_progress = |bytes: u64| {
            let _ = handle.emit(
                "download-progress",
                Progress {
                    package_id: pkg.clone(),
                    bytes,
                },
            );
        };
        GOOGLE_PLAY.download(&pkg, &dest, &opts, &cancel, &mut on_progress)
    })
    .await
    .map_err(internal)?;

    match result {
        Ok(r) => Ok(DownloadOut {
            package_id,
            reveal: r.top_level.first().map(|p| p.display().to_string()),
            total_bytes: r.total_bytes,
            files: r
                .files
                .into_iter()
                .map(|f| FileOut {
                    name: f
                        .path
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_default(),
                    path: f.path.display().to_string(),
                    size: f.size,
                })
                .collect(),
        }),
        Err(e) => {
            // RF-13: AAS token rejected → delete the session; the UI leads to a new sign-in.
            if e.kind == ErrorKind::AuthInvalid {
                let _ = GOOGLE_PLAY.logout();
            }
            Err(e.into())
        }
    }
}

#[tauri::command]
pub fn cancel_download(state: State<'_, AppState>) {
    state.cancel_download.store(true, Ordering::SeqCst);
}

// ---------- search ----------

/// Desktop browser User-Agent: the search page serves a lighter payload to
/// unknown clients. No personal data is sent — only the query and locale.
const SEARCH_UA: &str =
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/122.0.0.0 Safari/537.36";

const SEARCH_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(20);

#[derive(Serialize)]
pub struct SearchResultOut {
    package_id: String,
    title: String,
    developer: Option<String>,
}

/// One blocking GET of the public results page. Any transport/HTTP failure maps
/// to the shared `network` error the UI already knows.
fn fetch_search_page(url: &str, accept_language: &str) -> Result<String, CmdError> {
    let agent = ureq::AgentBuilder::new().timeout(SEARCH_TIMEOUT).build();
    agent
        .get(url)
        .set("User-Agent", SEARCH_UA)
        .set("Accept-Language", accept_language)
        .call()
        .map_err(|_| CmdError::new("network", ""))?
        .into_string()
        .map_err(|_| CmdError::new("network", ""))
}

/// Searches the Play Store and returns the apps found. No sign-in required: the
/// results page is public. `apkeep` is not involved here.
#[tauri::command]
pub async fn search(state: State<'_, AppState>, query: String) -> CmdResult<Vec<SearchResultOut>> {
    use apkdl_core::search;

    let query = search::validate_query(&query).map_err(|e| CmdError::new(e.code(), ""))?;
    let (hl, gl) = state
        .settings()
        .locale
        .as_deref()
        .map(search::locale_to_hl_gl)
        .unwrap_or((None, None));
    let url = search::search_url(&query, hl.as_deref(), gl.as_deref());
    let accept_language = match &hl {
        Some(h) => format!("{},en;q=0.8", h.replace('_', "-")),
        None => "en-US,en;q=0.9".to_string(),
    };

    let results = tauri::async_runtime::spawn_blocking(move || {
        fetch_search_page(&url, &accept_language).map(|html| search::parse_results(&html))
    })
    .await
    .map_err(internal)??;

    Ok(results
        .into_iter()
        .map(|r| SearchResultOut {
            package_id: r.package_id,
            title: r.title,
            developer: r.developer,
        })
        .collect())
}

#[tauri::command]
pub fn reveal(app: AppHandle, path: String) -> CmdResult<()> {
    let p = PathBuf::from(&path);
    if !p.exists() {
        return Err(CmdError::new("not_found", ""));
    }
    app.opener().reveal_item_in_dir(p).map_err(internal)
}

/// Opens only known links in the browser (apkeep installation, Google account
/// devices, releases page).
#[tauri::command]
pub fn open_link(app: AppHandle, url: String) -> CmdResult<()> {
    let allowed = url == INSTALL_URL
        || url == DEVICES_URL
        || url.starts_with("https://github.com/")
        || url.starts_with("https://support.google.com/");
    if !allowed {
        return Err(CmdError::new("link_not_allowed", ""));
    }
    app.opener().open_url(url, None::<&str>).map_err(internal)
}
