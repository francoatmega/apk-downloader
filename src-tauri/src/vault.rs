//! Cofre de credenciais do sistema: Keychain (macOS), Credential Manager (Windows),
//! Secret Service (Linux). Uma entrada por provedor.

use keyring::Entry;
use serde::{Deserialize, Serialize};

const SERVICE: &str = "apk-downloader";

#[derive(Clone, Serialize, Deserialize)]
pub struct Session {
    pub email: String,
    pub aas_token: String,
}

// Nunca imprimir o token por engano em logs.
impl std::fmt::Debug for Session {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Session")
            .field("email", &self.email)
            .field("aas_token", &"***")
            .finish()
    }
}

fn entry(provider: &str) -> Result<Entry, String> {
    Entry::new(SERVICE, provider).map_err(|e| e.to_string())
}

pub fn load(provider: &str) -> Option<Session> {
    let secret = entry(provider).ok()?.get_password().ok()?;
    serde_json::from_str(&secret).ok()
}

pub fn store(provider: &str, session: &Session) -> Result<(), String> {
    let json = serde_json::to_string(session).map_err(|e| e.to_string())?;
    entry(provider)?.set_password(&json).map_err(|e| e.to_string())
}

pub fn delete(provider: &str) -> Result<(), String> {
    match entry(provider)?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(e.to_string()),
    }
}
