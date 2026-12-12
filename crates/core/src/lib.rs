//! App core: everything that depends on neither the UI nor Tauri.
//!
//! - [`input`]: package id extraction and validation (RF-01, RF-02).
//! - [`apkeep`]: detection, token exchange and download (RF-03, RF-06, RF-08, RF-10).
//! - [`search`]: Play Store search query/URL and results parsing.
//! - [`errors`]: classification of apkeep messages (Error handling, RF-13).
//! - [`mask`]: token masking before anything is displayed.
//! - [`domains`]: domains allowed in the sign-in window.

pub mod apkeep;
pub mod domains;
pub mod errors;
pub mod ini;
pub mod input;
pub mod mask;
pub mod process;
pub mod search;

pub use apkeep::{ApkeepInfo, DetectError, DownloadRequest, DownloadResult, FileEntry};
pub use errors::{ApkeepError, ErrorKind};
pub use input::{parse_input, InputError};
pub use mask::mask_secrets;
pub use search::{SearchError, SearchResult};
