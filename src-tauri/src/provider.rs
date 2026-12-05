//! Provider contract. The UI and the core know nothing about Google specifics;
//! the App Store (ipatool) comes later as a second provider.

use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use apkdl_core::apkeep::{self, DownloadRequest, DownloadResult};
use apkdl_core::{ApkeepError, ErrorKind, InputError};

use crate::vault;

#[derive(Debug, Clone)]
pub enum AuthStatus {
    None,
    Active { email: String },
}

/// Options that come from the settings (RF-14).
pub struct DownloadOptions<'a> {
    pub tool: &'a Path,
    pub device: Option<&'a str>,
    pub locale: Option<&'a str>,
}

pub trait Provider: Send + Sync {
    fn id(&self) -> &'static str;
    fn parse_input(&self, text: &str) -> Result<String, InputError>;
    fn auth_status(&self) -> AuthStatus;
    fn logout(&self) -> Result<(), String>;
    fn download(
        &self,
        app_ref: &str,
        dest: &Path,
        opts: &DownloadOptions<'_>,
        cancel: &AtomicBool,
        on_progress: &mut dyn FnMut(u64),
    ) -> Result<DownloadResult, ApkeepError>;
    // login(): provider-specific and UI-dependent (embedded window for
    // Google, Apple ID + 2FA for the App Store); implemented in `login.rs`.
}

pub struct GooglePlay;

pub const GOOGLE_PLAY: GooglePlay = GooglePlay;

impl Provider for GooglePlay {
    fn id(&self) -> &'static str {
        "google-play"
    }

    fn parse_input(&self, text: &str) -> Result<String, InputError> {
        apkdl_core::parse_input(text)
    }

    fn auth_status(&self) -> AuthStatus {
        match vault::load(self.id()) {
            Some(s) => AuthStatus::Active { email: s.email },
            None => AuthStatus::None,
        }
    }

    fn logout(&self) -> Result<(), String> {
        vault::delete(self.id())
    }

    fn download(
        &self,
        app_ref: &str,
        dest: &Path,
        opts: &DownloadOptions<'_>,
        cancel: &AtomicBool,
        on_progress: &mut dyn FnMut(u64),
    ) -> Result<DownloadResult, ApkeepError> {
        let session = vault::load(self.id()).ok_or_else(|| ApkeepError::new(ErrorKind::AuthInvalid, "no session"))?;
        let req = DownloadRequest {
            package_id: app_ref.to_string(),
            email: session.email,
            aas_token: session.aas_token,
            dest_dir: PathBuf::from(dest),
            device: opts.device.map(str::to_string),
            locale: opts.locale.map(str::to_string),
            ini_dir: None,
        };
        apkeep::download(opts.tool, &req, cancel, |b| on_progress(b))
    }
}
