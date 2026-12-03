//! Testes de integração com um apkeep falso: cobrem sucesso e cada erro da tabela
//! de "Tratamento de erros" sem tocar no Google.
//!
//! As variáveis de ambiente valem para o processo inteiro, então os testes rodam em série
//! através de um mutex.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use apkdl_core::apkeep::{self, DetectError, DownloadRequest};
use apkdl_core::ErrorKind;

static LOCK: Mutex<()> = Mutex::new(());

fn fake() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_fake_apkeep"))
}

fn tmpdir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("apkdl-it-{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

fn request(dest: &Path) -> DownloadRequest {
    DownloadRequest {
        package_id: "com.example.app".into(),
        email: "teste@gmail.com".into(),
        aas_token: "aas_et/FAKE_AAS_TOKEN_1234567890==".into(),
        dest_dir: dest.to_path_buf(),
        device: None,
        locale: None,
        ini_dir: Some(dest.join("ini")),
    }
}

fn with_scenario<T>(scenario: &str, f: impl FnOnce() -> T) -> T {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    std::env::set_var("FAKE_APKEEP_SCENARIO", scenario);
    let r = f();
    std::env::remove_var("FAKE_APKEEP_SCENARIO");
    std::env::remove_var("FAKE_APKEEP_RECORD");
    std::env::remove_var("FAKE_APKEEP_VERSION");
    r
}

fn entries(d: &Path) -> Vec<String> {
    let mut v: Vec<String> = fs::read_dir(d)
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    v.sort();
    v
}

#[test]
fn detect_configured_path_and_version() {
    with_scenario("", || {
        let info = apkeep::detect(Some(&fake())).unwrap();
        assert_eq!(info.version, (0, 17, 0));

        std::env::set_var("FAKE_APKEEP_VERSION", "0.15.0");
        match apkeep::detect(Some(&fake())) {
            Err(DetectError::TooOld { found, .. }) => assert_eq!(found, "0.15.0"),
            other => panic!("{other:?}"),
        }
    });
}

#[test]
fn exchange_ok_and_expired() {
    let cancel = AtomicBool::new(false);
    with_scenario("exchange_ok", || {
        let aas = apkeep::exchange_token(&fake(), "teste@gmail.com", "oauth2_4/0AeaFAKE", &cancel).unwrap();
        assert_eq!(aas, "aas_et/FAKE_AAS_TOKEN_1234567890==");
    });
    with_scenario("exchange_expired", || {
        let e = apkeep::exchange_token(&fake(), "teste@gmail.com", "oauth2_4/0AeaFAKE", &cancel).unwrap_err();
        assert_eq!(e.kind, ErrorKind::OauthExpired);
        assert!(!e.detail.contains("0AeaFAKE"));
    });
}

#[test]
fn download_single_apk() {
    let d = tmpdir("single");
    fs::create_dir_all(d.join("ini")).unwrap();
    let rec = d.join("record.txt");
    let res = with_scenario("ok_single", || {
        std::env::set_var("FAKE_APKEEP_RECORD", &rec);
        let mut ticks = 0;
        let r = apkeep::download(&fake(), &request(&d), &AtomicBool::new(false), |_| ticks += 1);
        assert!(ticks >= 1);
        r
    })
    .unwrap();

    assert_eq!(res.files.len(), 1);
    assert_eq!(res.files[0].path, d.join("com.example.app.apk"));
    assert_eq!(res.total_bytes, 4096);
    // sem pasta de trabalho sobrando e .ini apagado
    assert_eq!(entries(&d), vec!["com.example.app.apk", "ini", "record.txt"]);
    assert!(entries(&d.join("ini")).is_empty());

    let recorded = fs::read_to_string(&rec).unwrap();
    assert!(recorded.contains("-d google-play"));
    assert!(recorded.contains("--accept-tos"));
    assert!(recorded.contains("-o split_apk=true"));
    // token nunca vai como argumento
    let args_line = recorded.lines().next().unwrap();
    assert!(!args_line.contains("aas_et/"));
    assert!(recorded.contains("aas_token = aas_et/"));
    fs::remove_dir_all(&d).unwrap();
}

#[test]
fn download_split_and_name_clash() {
    let d = tmpdir("split");
    fs::create_dir_all(d.join("ini")).unwrap();
    fs::create_dir_all(d.join("com.example.app")).unwrap(); // download anterior
    let mut req = request(&d);
    req.device = Some("px_9a".into());
    req.locale = Some("pt_BR".into());
    let rec = d.join("rec.txt");
    let res = with_scenario("ok_split", || {
        std::env::set_var("FAKE_APKEEP_RECORD", &rec);
        apkeep::download(&fake(), &req, &AtomicBool::new(false), |_| {})
    })
    .unwrap();
    assert_eq!(res.files.len(), 3);
    assert_eq!(res.top_level, vec![d.join("com.example.app (2)")]);
    assert_eq!(res.total_bytes, 8192 + 1024 + 512);
    assert!(fs::read_to_string(&rec)
        .unwrap()
        .contains("split_apk=true,device=px_9a,locale=pt_BR"));
    fs::remove_dir_all(&d).unwrap();
}

#[test]
fn download_errors_are_classified_and_cleaned() {
    let cases = [
        ("auth_invalid", ErrorKind::AuthInvalid),
        ("app_not_found", ErrorKind::AppNotFound),
        ("unavailable", ErrorKind::Unavailable),
        ("paid", ErrorKind::Paid),
        ("network", ErrorKind::Network),
        ("rate_limited", ErrorKind::RateLimited),
        ("unknown", ErrorKind::Unknown),
        ("exit0_error", ErrorKind::AppNotFound),
    ];
    for (scenario, want) in cases {
        let d = tmpdir(scenario);
        fs::create_dir_all(d.join("ini")).unwrap();
        let e = with_scenario(scenario, || {
            apkeep::download(&fake(), &request(&d), &AtomicBool::new(false), |_| {})
        })
        .unwrap_err();
        assert_eq!(e.kind, want, "{scenario}: {}", e.detail);
        assert_eq!(
            entries(&d),
            vec!["ini"],
            "{scenario}: arquivos parciais ficaram para trás"
        );
        assert!(entries(&d.join("ini")).is_empty());
        fs::remove_dir_all(&d).unwrap();
    }
}

#[test]
fn download_cancel_removes_partials() {
    let d = tmpdir("cancel");
    fs::create_dir_all(d.join("ini")).unwrap();
    let cancel = Arc::new(AtomicBool::new(false));
    let c2 = cancel.clone();
    let e = with_scenario("slow", || {
        let t = thread::spawn(move || {
            thread::sleep(Duration::from_millis(700));
            c2.store(true, Ordering::SeqCst);
        });
        let mut seen = 0;
        let r = apkeep::download(&fake(), &request(&d), &cancel, |b| seen = b);
        t.join().unwrap();
        assert!(seen > 0, "progresso deveria ter sido reportado");
        r
    })
    .unwrap_err();
    assert_eq!(e.kind, ErrorKind::Cancelled);
    assert_eq!(entries(&d), vec!["ini"]);
    assert!(entries(&d.join("ini")).is_empty());
    fs::remove_dir_all(&d).unwrap();
}

#[test]
fn write_error_when_dest_missing() {
    let d = std::env::temp_dir().join("apkdl-it-nao-existe-xyz");
    let _ = fs::remove_dir_all(&d);
    let e = with_scenario("ok_single", || {
        apkeep::download(&fake(), &request(&d), &AtomicBool::new(false), |_| {})
    })
    .unwrap_err();
    assert_eq!(e.kind, ErrorKind::Write);
}
