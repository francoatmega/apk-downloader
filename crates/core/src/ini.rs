//! Arquivo `.ini` temporário com as credenciais do download.
//!
//! Passar o token AAS como argumento o exporia na lista de processos; por isso ele vai
//! num arquivo criado com permissão só para o usuário e apagado no `Drop`
//! (sucesso, erro, cancelamento ou pânico).

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

pub struct TempIni {
    path: PathBuf,
}

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn unique_name(prefix: &str, ext: &str) -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    format!("{prefix}-{}-{nanos:x}-{n}{ext}", std::process::id())
}

impl TempIni {
    /// Cria o arquivo em `dir` (ou no diretório temporário do sistema).
    pub fn create(dir: Option<&Path>, email: &str, aas_token: &str) -> io::Result<Self> {
        if email.contains(['\n', '\r']) || aas_token.contains(['\n', '\r']) {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "newline in credential"));
        }
        let base = dir.map(Path::to_path_buf).unwrap_or_else(std::env::temp_dir);
        let path = base.join(unique_name("apkdl", ".ini"));

        let mut opts = OpenOptions::new();
        opts.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        // No Windows, %TEMP% fica no perfil do usuário e herda uma ACL só dele.
        let mut f = opts.open(&path)?;
        let ini = TempIni { path };
        write!(f, "[google]\nemail = {email}\naas_token = {aas_token}\n")?;
        f.sync_all()?;
        Ok(ini)
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempIni {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

pub(crate) fn staging_name() -> String {
    unique_name(".apkdl-partial", "")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_and_deletes() {
        let p;
        {
            let ini = TempIni::create(None, "a@b.com", "aas_et/XYZ").unwrap();
            p = ini.path().to_path_buf();
            let c = fs::read_to_string(&p).unwrap();
            assert!(c.contains("[google]"));
            assert!(c.contains("email = a@b.com"));
            assert!(c.contains("aas_token = aas_et/XYZ"));
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                assert_eq!(fs::metadata(&p).unwrap().permissions().mode() & 0o777, 0o600);
            }
        }
        assert!(!p.exists());
    }

    #[test]
    fn rejects_newlines() {
        assert!(TempIni::create(None, "a@b.com\n[x]", "t").is_err());
    }
}
