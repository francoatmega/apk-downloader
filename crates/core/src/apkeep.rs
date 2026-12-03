//! Integração com o apkeep como executável externo.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use crate::errors::{classify, ApkeepError, ErrorKind, Stage};
use crate::ini::{staging_name, TempIni};
use crate::input::is_valid_package_id;
use crate::mask::mask_with;
use crate::process::{self, Outcome};

/// Primeira versão que aceita `--oauth-token` e `--accept-tos`.
/// Confirmar no protótipo; a constante é o único lugar a mudar.
pub const MIN_VERSION: (u32, u32, u32) = (0, 17, 0);

/// Página de instalação mostrada na tela de configuração inicial.
pub const INSTALL_URL: &str = "https://github.com/EFForg/apkeep#installation";

const EXCHANGE_TIMEOUT: Duration = Duration::from_secs(90);
const VERSION_TIMEOUT: Duration = Duration::from_secs(15);

#[cfg(windows)]
const EXE_NAME: &str = "apkeep.exe";
#[cfg(not(windows))]
const EXE_NAME: &str = "apkeep";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApkeepInfo {
    pub path: PathBuf,
    pub version: (u32, u32, u32),
}

impl ApkeepInfo {
    pub fn version_string(&self) -> String {
        let (a, b, c) = self.version;
        format!("{a}.{b}.{c}")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DetectError {
    NotFound,
    TooOld { path: PathBuf, found: String },
    Broken { path: PathBuf, detail: String },
}

impl DetectError {
    pub fn code(&self) -> &'static str {
        match self {
            DetectError::NotFound => "not_found",
            DetectError::TooOld { .. } => "too_old",
            DetectError::Broken { .. } => "broken",
        }
    }
}

/// Locais comuns fora do PATH. Apps gráficos no macOS não herdam o PATH do shell,
/// então `~/.cargo/bin` e o Homebrew precisam ser procurados explicitamente.
fn fallback_dirs() -> Vec<PathBuf> {
    let mut v = Vec::new();
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from);
    if let Some(h) = &home {
        v.push(h.join(".cargo").join("bin"));
        v.push(h.join(".local").join("bin"));
    }
    #[cfg(not(windows))]
    {
        v.push(PathBuf::from("/opt/homebrew/bin"));
        v.push(PathBuf::from("/usr/local/bin"));
        v.push(PathBuf::from("/usr/bin"));
    }
    #[cfg(windows)]
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        v.push(PathBuf::from(local).join("Microsoft").join("WinGet").join("Links"));
    }
    v
}

fn is_executable_file(p: &Path) -> bool {
    match fs::metadata(p) {
        Ok(m) if m.is_file() => {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                m.permissions().mode() & 0o111 != 0
            }
            #[cfg(not(unix))]
            {
                true
            }
        }
        _ => false,
    }
}

/// Procura o apkeep: caminho configurado primeiro, depois PATH, depois locais comuns.
pub fn find(configured: Option<&Path>) -> Option<PathBuf> {
    if let Some(p) = configured {
        if is_executable_file(p) {
            return Some(p.to_path_buf());
        }
    }
    let path_var = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&path_var)
        .chain(fallback_dirs())
        .map(|d| d.join(EXE_NAME))
        .find(|p| is_executable_file(p))
}

/// Extrai `x.y.z` de uma saída como `apkeep 0.17.0`.
pub fn parse_version(s: &str) -> Option<(u32, u32, u32)> {
    s.split(|c: char| c.is_whitespace() || c == 'v').find_map(|tok| {
        let tok = tok.trim_matches(|c: char| !c.is_ascii_digit() && c != '.');
        let mut it = tok.split('.');
        let a = it.next()?.parse().ok()?;
        let b = it.next()?.parse().ok()?;
        let c = it
            .next()
            .map(|c| {
                c.chars()
                    .take_while(|ch| ch.is_ascii_digit())
                    .collect::<String>()
                    .parse()
                    .unwrap_or(0)
            })
            .unwrap_or(0);
        Some((a, b, c))
    })
}

/// RF-03: encontra o apkeep e confere a versão mínima.
pub fn detect(configured: Option<&Path>) -> Result<ApkeepInfo, DetectError> {
    let path = find(configured).ok_or(DetectError::NotFound)?;
    let never = AtomicBool::new(false);
    let out =
        process::run(&path, ["--version"], &never, Some(VERSION_TIMEOUT), || {}).map_err(|e| DetectError::Broken {
            path: path.clone(),
            detail: e.to_string(),
        })?;
    let text = out.combined();
    let version = parse_version(&text).ok_or_else(|| DetectError::Broken {
        path: path.clone(),
        detail: text.clone(),
    })?;
    if version < MIN_VERSION {
        return Err(DetectError::TooOld {
            path,
            found: format!("{}.{}.{}", version.0, version.1, version.2),
        });
    }
    Ok(ApkeepInfo { path, version })
}

/// E-mail mínimo aceitável: sem espaços, com `@`, sem começar por `-` (seria lido como opção).
pub fn is_valid_email(email: &str) -> bool {
    let e = email.trim();
    !e.is_empty()
        && e.len() <= 254
        && !e.starts_with('-')
        && !e.chars().any(|c| c.is_whitespace() || c.is_control())
        && matches!(e.split_once('@'), Some((u, d)) if !u.is_empty() && d.contains('.') && !d.contains('@'))
}

fn token_chars(s: &str) -> &str {
    let end = s
        .char_indices()
        .find(|(_, c)| !(c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '~' | '+' | '/' | '=' | '%')))
        .map(|(i, _)| i)
        .unwrap_or(s.len());
    &s[..end]
}

/// Modo manual: aceita o valor do cookie colado de várias formas
/// (`oauth2_4/...`, `oauth_token=oauth2_4/...`, linha copiada do DevTools).
pub fn extract_oauth_token(pasted: &str) -> Option<String> {
    let i = pasted.find("oauth2_4/")?;
    let tok = token_chars(&pasted[i..]);
    let tok = tok.trim_end_matches(';');
    (tok.len() > "oauth2_4/".len()).then(|| tok.to_string())
}

/// Lê o token AAS (`aas_et/...`) da saída da troca.
pub fn extract_aas_token(output: &str) -> Option<String> {
    let i = output.find("aas_et/")?;
    let tok = token_chars(&output[i..]);
    (tok.len() > "aas_et/".len()).then(|| tok.to_string())
}

/// RF-06: troca o `oauth_token` (uso único, vale poucos minutos) pelo token AAS.
pub fn exchange_token(
    apkeep: &Path,
    email: &str,
    oauth_token: &str,
    cancel: &AtomicBool,
) -> Result<String, ApkeepError> {
    if !is_valid_email(email) {
        return Err(ApkeepError::new(ErrorKind::Unknown, "invalid email"));
    }
    if !oauth_token.starts_with("oauth2_4/") || token_chars(oauth_token) != oauth_token {
        return Err(ApkeepError::new(ErrorKind::OauthExpired, "invalid oauth_token format"));
    }
    let args = ["-e", email.trim(), "--oauth-token", oauth_token];
    let out = process::run(apkeep, args, cancel, Some(EXCHANGE_TIMEOUT), || {})
        .map_err(|e| ApkeepError::new(ErrorKind::Spawn, e.to_string()))?;
    match &out {
        Outcome::Cancelled => Err(ApkeepError::new(ErrorKind::Cancelled, "")),
        Outcome::TimedOut => Err(ApkeepError::new(ErrorKind::Network, "timed out")),
        Outcome::Finished { .. } => {
            let text = out.combined();
            if let Some(aas) = extract_aas_token(&text) {
                return Ok(aas);
            }
            let detail = mask_with(&text, &[oauth_token]);
            Err(ApkeepError::new(classify(&text, Stage::Exchange), detail))
        }
    }
}

#[derive(Debug, Clone)]
pub struct DownloadRequest {
    pub package_id: String,
    pub email: String,
    pub aas_token: String,
    pub dest_dir: PathBuf,
    /// RF-14: perfil de dispositivo do apkeep (ex.: `px_9a`).
    pub device: Option<String>,
    /// RF-14: localidade (ex.: `pt_BR`).
    pub locale: Option<String>,
    /// Onde criar o `.ini` temporário (padrão: diretório temporário do sistema).
    pub ini_dir: Option<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileEntry {
    pub path: PathBuf,
    pub size: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DownloadResult {
    pub files: Vec<FileEntry>,
    pub total_bytes: u64,
    /// O que foi criado no destino: `<pkg>.apk` ou a pasta `<pkg>`.
    pub top_level: Vec<PathBuf>,
}

/// Valores de `-o` não podem conter vírgula nem `=` (separadores do apkeep).
pub fn is_valid_option_value(v: &str) -> bool {
    !v.is_empty()
        && v.len() <= 64
        && v.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))
}

pub fn build_options(device: Option<&str>, locale: Option<&str>) -> Result<String, ApkeepError> {
    let mut opts = vec!["split_apk=true".to_string()];
    for (key, val) in [("device", device), ("locale", locale)] {
        if let Some(v) = val.map(str::trim).filter(|v| !v.is_empty()) {
            if !is_valid_option_value(v) {
                return Err(ApkeepError::new(ErrorKind::Unknown, format!("invalid {key} value")));
            }
            opts.push(format!("{key}={v}"));
        }
    }
    Ok(opts.join(","))
}

/// Remove a pasta de trabalho se o download não terminar bem (inclusive em pânico).
struct StagingGuard {
    path: PathBuf,
    keep: bool,
}

impl Drop for StagingGuard {
    fn drop(&mut self) {
        if !self.keep {
            let _ = fs::remove_dir_all(&self.path);
        }
    }
}

fn dir_size(p: &Path) -> u64 {
    let Ok(rd) = fs::read_dir(p) else { return 0 };
    rd.flatten()
        .map(|e| match e.file_type() {
            Ok(t) if t.is_dir() => dir_size(&e.path()),
            Ok(_) => e.metadata().map(|m| m.len()).unwrap_or(0),
            Err(_) => 0,
        })
        .sum()
}

fn collect_files(p: &Path, out: &mut Vec<FileEntry>) -> io::Result<()> {
    let meta = fs::metadata(p)?;
    if meta.is_file() {
        out.push(FileEntry {
            path: p.to_path_buf(),
            size: meta.len(),
        });
        return Ok(());
    }
    let mut entries: Vec<_> = fs::read_dir(p)?.flatten().map(|e| e.path()).collect();
    entries.sort();
    for e in entries {
        collect_files(&e, out)?;
    }
    Ok(())
}

/// `nome.apk` → `nome (2).apk`, `pasta` → `pasta (2)` até achar um nome livre.
fn free_target(dest: &Path, name: &std::ffi::OsStr, is_dir: bool) -> PathBuf {
    let first = dest.join(name);
    if !first.exists() {
        return first;
    }
    let name = name.to_string_lossy();
    let (stem, ext) = match name.rfind('.') {
        Some(i) if i > 0 && !is_dir => (&name[..i], &name[i..]),
        _ => (&name[..], ""),
    };
    (2..)
        .map(|n| dest.join(format!("{stem} ({n}){ext}")))
        .find(|p| !p.exists())
        .expect("infinite iterator")
}

fn io_err(e: io::Error) -> ApkeepError {
    ApkeepError::new(ErrorKind::Write, e.to_string())
}

/// RF-08/RF-10: baixa o app numa pasta de trabalho dentro do destino, reportando o
/// tamanho já gravado; ao concluir, move o resultado para o destino. Em erro ou
/// cancelamento, a pasta de trabalho (e os arquivos parciais) é removida.
pub fn download<F: FnMut(u64)>(
    apkeep: &Path,
    req: &DownloadRequest,
    cancel: &AtomicBool,
    mut on_progress: F,
) -> Result<DownloadResult, ApkeepError> {
    if !is_valid_package_id(&req.package_id) {
        return Err(ApkeepError::new(ErrorKind::AppNotFound, "invalid package id"));
    }
    if !is_valid_email(&req.email) {
        return Err(ApkeepError::new(ErrorKind::AuthInvalid, "invalid email"));
    }
    if !req.aas_token.starts_with("aas_et/") {
        return Err(ApkeepError::new(ErrorKind::AuthInvalid, "invalid aas token"));
    }
    let options = build_options(req.device.as_deref(), req.locale.as_deref())?;

    if !req.dest_dir.is_dir() {
        return Err(ApkeepError::new(
            ErrorKind::Write,
            format!("not a directory: {}", req.dest_dir.display()),
        ));
    }
    let staging = req.dest_dir.join(staging_name());
    fs::create_dir(&staging).map_err(io_err)?;
    let guard = StagingGuard {
        path: staging.clone(),
        keep: false,
    };

    let ini = TempIni::create(req.ini_dir.as_deref(), req.email.trim(), &req.aas_token).map_err(io_err)?;

    let args: Vec<&std::ffi::OsStr> = vec![
        "-a".as_ref(),
        req.package_id.as_ref(),
        "-d".as_ref(),
        "google-play".as_ref(),
        "-i".as_ref(),
        ini.path().as_os_str(),
        "--accept-tos".as_ref(),
        "-o".as_ref(),
        options.as_ref(),
        staging.as_os_str(),
    ];

    let mut last = u64::MAX;
    let out = process::run(apkeep, args, cancel, None, || {
        let now = dir_size(&staging);
        if now != last {
            last = now;
            on_progress(now);
        }
    })
    .map_err(|e| ApkeepError::new(ErrorKind::Spawn, e.to_string()))?;
    drop(ini); // apaga as credenciais assim que o processo termina

    let text = match &out {
        Outcome::Cancelled => return Err(ApkeepError::new(ErrorKind::Cancelled, "")),
        Outcome::TimedOut => return Err(ApkeepError::new(ErrorKind::Network, "timed out")),
        Outcome::Finished { .. } => out.combined(),
    };
    let detail = mask_with(&text, &[&req.aas_token]);

    let mut produced = Vec::new();
    collect_files(&staging, &mut produced).map_err(io_err)?;
    let produced_apks = produced.iter().any(|f| f.size > 0);
    let ok_code = matches!(out, Outcome::Finished { code: Some(0), .. });

    // O apkeep às vezes termina com código 0 mesmo quando falha: só conta como
    // sucesso se houver arquivos.
    if !(ok_code && produced_apks) {
        let kind = if ok_code && text.trim().is_empty() {
            ErrorKind::Unknown
        } else {
            classify(&text, Stage::Download)
        };
        return Err(ApkeepError::new(kind, detail));
    }
    on_progress(dir_size(&staging));

    // Move para o destino com nomes livres.
    let mut top_level = Vec::new();
    let mut names: Vec<_> = fs::read_dir(&staging)
        .map_err(io_err)?
        .flatten()
        .map(|e| e.file_name())
        .collect();
    names.sort();
    for name in names {
        let is_dir = staging.join(&name).is_dir();
        let target = free_target(&req.dest_dir, &name, is_dir);
        fs::rename(staging.join(&name), &target).map_err(io_err)?;
        top_level.push(target);
    }
    drop(guard); // a pasta de trabalho, agora vazia, é removida aqui

    let mut files = Vec::new();
    for t in &top_level {
        collect_files(t, &mut files).map_err(io_err)?;
    }
    let total_bytes = files.iter().map(|f| f.size).sum();
    Ok(DownloadResult {
        files,
        total_bytes,
        top_level,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions() {
        assert_eq!(parse_version("apkeep 0.17.0\n"), Some((0, 17, 0)));
        assert_eq!(parse_version("apkeep v1.2.3"), Some((1, 2, 3)));
        assert_eq!(parse_version("apkeep 0.18"), Some((0, 18, 0)));
        assert_eq!(parse_version("apkeep 0.17.1-beta"), Some((0, 17, 1)));
        assert_eq!(parse_version("nada"), None);
        assert!((0, 16, 9) < MIN_VERSION && (0, 17, 0) >= MIN_VERSION && (1, 0, 0) > MIN_VERSION);
    }

    #[test]
    fn emails() {
        assert!(is_valid_email("conta.descartavel@gmail.com"));
        assert!(!is_valid_email("-e@x.com"));
        assert!(!is_valid_email("a b@x.com"));
        assert!(!is_valid_email("semarroba"));
        assert!(!is_valid_email("a@semponto"));
    }

    #[test]
    fn oauth_extraction() {
        assert_eq!(
            extract_oauth_token("oauth2_4/0AeaYSHB-abc_D").as_deref(),
            Some("oauth2_4/0AeaYSHB-abc_D")
        );
        assert_eq!(
            extract_oauth_token("oauth_token=oauth2_4/0Aea-x; Path=/").as_deref(),
            Some("oauth2_4/0Aea-x")
        );
        assert_eq!(
            extract_oauth_token("oauth_token\toauth2_4/0Aea\taccounts.google.com").as_deref(),
            Some("oauth2_4/0Aea")
        );
        assert_eq!(extract_oauth_token("  oauth2_4/  "), None);
        assert_eq!(extract_oauth_token("lixo"), None);
    }

    #[test]
    fn aas_extraction() {
        assert_eq!(
            extract_aas_token("AAS Token: aas_et/AKpp-x==\n").as_deref(),
            Some("aas_et/AKpp-x==")
        );
        assert_eq!(extract_aas_token("erro"), None);
    }

    #[test]
    fn options() {
        assert_eq!(build_options(None, None).unwrap(), "split_apk=true");
        assert_eq!(
            build_options(Some("px_9a"), Some("pt_BR")).unwrap(),
            "split_apk=true,device=px_9a,locale=pt_BR"
        );
        assert_eq!(build_options(Some("  "), None).unwrap(), "split_apk=true");
        assert!(build_options(Some("x,split_apk=false"), None).is_err());
    }

    #[test]
    fn free_names() {
        let d = std::env::temp_dir().join(format!("apkdl-test-{}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join("a.apk"), b"x").unwrap();
        fs::write(d.join("a (2).apk"), b"x").unwrap();
        fs::create_dir_all(d.join("com.x")).unwrap();
        assert_eq!(free_target(&d, "a.apk".as_ref(), false), d.join("a (3).apk"));
        assert_eq!(free_target(&d, "com.x".as_ref(), true), d.join("com.x (2)"));
        assert_eq!(free_target(&d, "b.apk".as_ref(), false), d.join("b.apk"));
        fs::remove_dir_all(&d).unwrap();
    }
}
