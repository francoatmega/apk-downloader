//! Google sign-in window (RF-05) and capture of the `oauth_token` cookie.
//!
//! Rules from the spec:
//! - the cookie is read through the webview's native cookie API, never by injected JavaScript
//!   (it may be HttpOnly);
//! - no script is injected into the page and form fields are never read;
//! - navigation is restricted to Google domains and the current address shows in the title;
//! - the AAS token exchange happens right after capture, with no user click.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use apkdl_core::domains;
use tauri::webview::PageLoadEvent;
use tauri::{AppHandle, Manager, Url, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

pub const LOGIN_LABEL: &str = "google-login";
pub const EMBEDDED_SETUP: &str = "https://accounts.google.com/EmbeddedSetup";
/// Page where the user revokes the device's access after signing out.
pub const DEVICES_URL: &str = "https://myaccount.google.com/device-activity";

const POLL: Duration = Duration::from_millis(500);
const TIMEOUT: Duration = Duration::from_secs(10 * 60);

#[derive(Debug)]
pub enum LoginError {
    /// Google refused sign-in in the embedded browser → offer manual mode.
    Blocked,
    /// The user closed the window.
    Cancelled,
    /// Timed out without a cookie → offer manual mode.
    Timeout,
    Webview(String),
}

impl LoginError {
    pub fn code(&self) -> &'static str {
        match self {
            LoginError::Blocked => "login_blocked",
            LoginError::Cancelled => "login_cancelled",
            LoginError::Timeout => "login_timeout",
            LoginError::Webview(_) => "login_webview",
        }
    }
}

fn display_address(url: &Url) -> String {
    format!("{}{}", url.host_str().unwrap_or(""), url.path())
}

fn find_oauth_cookie(w: &WebviewWindow) -> Option<String> {
    let is_token = |name: &str, value: &str| name == "oauth_token" && value.starts_with("oauth2_4/");
    if let Ok(url) = Url::parse("https://accounts.google.com/") {
        if let Ok(cookies) = w.cookies_for_url(url) {
            if let Some(c) = cookies.iter().find(|c| is_token(c.name(), c.value())) {
                return Some(c.value().to_string());
            }
        }
    }
    // Some engines only return the cookie in the full listing.
    w.cookies().ok()?.iter().find_map(|c| {
        let domain_ok = c
            .domain()
            .map(|d| d.trim_start_matches('.').ends_with("google.com"))
            .unwrap_or(true);
        (domain_ok && is_token(c.name(), c.value())).then(|| c.value().to_string())
    })
}

/// Clears cookies and session data from the app's webviews (they all share the same
/// storage). Used before sign-in, so a stale `oauth_token` is never reused,
/// and on "Sign out" (RF-12).
pub fn clear_browsing_data(app: &AppHandle) -> Result<(), String> {
    let w = app.get_webview_window("main").ok_or("main window missing")?;
    w.clear_all_browsing_data().map_err(|e| e.to_string())
}

pub fn close_login_window(app: &AppHandle) {
    if let Some(w) = app.get_webview_window(LOGIN_LABEL) {
        let _ = w.close();
    }
}

/// Opens the sign-in window and waits for the `oauth_token`. Must be called from an async
/// command: on Windows, the cookie API deadlocks if used on the main thread.
pub async fn capture_oauth_token(app: &AppHandle, title: &str) -> Result<String, LoginError> {
    close_login_window(app);
    clear_browsing_data(app).map_err(LoginError::Webview)?;

    let last_url: Arc<Mutex<String>> = Arc::default();
    let last_url_w = last_url.clone();
    let base_title = title.to_string();

    let blank = Url::parse("about:blank").expect("valid url");
    let window = WebviewWindowBuilder::new(app, LOGIN_LABEL, WebviewUrl::External(blank))
        .title(title)
        .inner_size(480.0, 720.0)
        .min_inner_size(380.0, 520.0)
        .center()
        .focused(true)
        .on_navigation(|url| domains::is_allowed_login_url(url.as_str()))
        .on_page_load(move |w, payload| {
            if payload.event() == PageLoadEvent::Finished {
                let url = payload.url();
                let _ = w.set_title(&format!("{base_title} — 🔒 {}", display_address(url)));
                *last_url_w.lock().unwrap_or_else(|e| e.into_inner()) = url.to_string();
            }
        })
        .build()
        .map_err(|e| LoginError::Webview(e.to_string()))?;

    let start = Url::parse(EMBEDDED_SETUP).expect("valid url");
    window.navigate(start).map_err(|e| LoginError::Webview(e.to_string()))?;

    let started = Instant::now();
    loop {
        tokio::time::sleep(POLL).await;

        let Some(w) = app.get_webview_window(LOGIN_LABEL) else {
            return Err(LoginError::Cancelled);
        };

        if let Some(token) = find_oauth_cookie(&w) {
            let _ = w.close();
            return Ok(token);
        }

        let url = last_url.lock().unwrap_or_else(|e| e.into_inner()).clone();
        if domains::is_blocked_page(&url) {
            let _ = w.close();
            return Err(LoginError::Blocked);
        }

        if started.elapsed() > TIMEOUT {
            let _ = w.close();
            return Err(LoginError::Timeout);
        }
    }
}
