//! Núcleo do app: tudo que não depende da interface nem do Tauri.
//!
//! - [`input`]: extração e validação do package id (RF-01, RF-02).
//! - [`apkeep`]: detecção, troca do token e download (RF-03, RF-06, RF-08, RF-10).
//! - [`errors`]: classificação das mensagens do apkeep (Tratamento de erros, RF-13).
//! - [`mask`]: mascaramento de tokens antes de qualquer exibição.
//! - [`domains`]: domínios permitidos na janela de login.

pub mod apkeep;
pub mod domains;
pub mod errors;
pub mod ini;
pub mod input;
pub mod mask;
pub mod process;

pub use apkeep::{ApkeepInfo, DetectError, DownloadRequest, DownloadResult, FileEntry};
pub use errors::{ApkeepError, ErrorKind};
pub use input::{parse_input, InputError};
pub use mask::mask_secrets;
