use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use crate::settings::Settings;

pub struct AppState {
    pub settings: Mutex<Settings>,
    /// Cancellation signal for the download in progress (RF-10).
    pub cancel_download: Arc<AtomicBool>,
    /// Prevents two simultaneous downloads (MVP: one at a time).
    pub downloading: AtomicBool,
    /// Prevents two simultaneous sign-ins.
    pub logging_in: AtomicBool,
}

impl AppState {
    pub fn new(settings: Settings) -> Self {
        Self {
            settings: Mutex::new(settings),
            cancel_download: Arc::new(AtomicBool::new(false)),
            downloading: AtomicBool::new(false),
            logging_in: AtomicBool::new(false),
        }
    }

    pub fn settings(&self) -> Settings {
        self.settings.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
}
