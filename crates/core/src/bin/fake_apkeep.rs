//! Fake apkeep for integration tests. Returns outputs recorded in
//! `tests/fixtures/` according to the `FAKE_APKEEP_SCENARIO` variable.
//!
//! Download scenarios: `ok_single`, `ok_split`, `slow`, `exit0_error`, or the name of
//! any error fixture (`auth_invalid`, `app_not_found`, `unavailable`, `paid`,
//! `network`, `rate_limited`, `unknown`), which is printed to stderr with exit code 1.
//! Exchange scenarios: `exchange_ok` (default) or `exchange_expired`.
//! `FAKE_APKEEP_RECORD=<file>` records the arguments and the contents of the received `.ini`.

use std::env;
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::exit;
use std::thread::sleep;
use std::time::Duration;

macro_rules! fixture {
    ($name:literal) => {
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/", $name, ".txt"))
    };
}

fn error_fixture(name: &str) -> Option<&'static str> {
    Some(match name {
        "auth_invalid" => fixture!("auth_invalid"),
        "app_not_found" => fixture!("app_not_found"),
        "unavailable" => fixture!("unavailable"),
        "paid" => fixture!("paid"),
        "network" => fixture!("network"),
        "rate_limited" => fixture!("rate_limited"),
        "unknown" => fixture!("unknown"),
        _ => return None,
    })
}

fn arg_after(args: &[String], flag: &str) -> Option<String> {
    args.iter()
        .position(|a| a == flag)
        .and_then(|i| args.get(i + 1))
        .cloned()
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let scenario = env::var("FAKE_APKEEP_SCENARIO").unwrap_or_default();

    if let Ok(rec) = env::var("FAKE_APKEEP_RECORD") {
        let mut f = fs::File::create(rec).unwrap();
        writeln!(f, "ARGS {}", args.join(" ")).unwrap();
        if let Some(ini) = arg_after(&args, "-i") {
            writeln!(f, "INI_PATH {ini}").unwrap();
            writeln!(f, "{}", fs::read_to_string(ini).unwrap_or_default()).unwrap();
        }
    }

    if args.iter().any(|a| a == "--version") {
        println!(
            "apkeep {}",
            env::var("FAKE_APKEEP_VERSION").unwrap_or_else(|_| "0.17.0".into())
        );
        return;
    }

    if args.iter().any(|a| a == "--oauth-token") {
        if scenario == "exchange_expired" {
            eprint!("{}", fixture!("exchange_expired"));
            exit(1);
        }
        print!("{}", fixture!("exchange_ok"));
        return;
    }

    let Some(pkg) = arg_after(&args, "-a") else {
        eprintln!("error: missing -a");
        exit(2);
    };
    let ini = arg_after(&args, "-i")
        .map(|p| fs::read_to_string(p).unwrap_or_default())
        .unwrap_or_default();
    if !(ini.contains("[google]") && ini.contains("email = ") && ini.contains("aas_token = aas_et/")) {
        eprintln!("Error: Could not log in to Google Play. BadAuthentication");
        exit(1);
    }
    let out_dir = PathBuf::from(args.last().unwrap());

    match scenario.as_str() {
        "" | "ok_single" => {
            fs::write(out_dir.join(format!("{pkg}.apk")), vec![0u8; 4096]).unwrap();
            print!("{}", fixture!("download_ok"));
        }
        "ok_split" => {
            let d = out_dir.join(&pkg);
            fs::create_dir_all(&d).unwrap();
            fs::write(d.join(format!("{pkg}.apk")), vec![0u8; 8192]).unwrap();
            fs::write(d.join("config.arm64_v8a.apk"), vec![0u8; 1024]).unwrap();
            fs::write(d.join("config.pt.apk"), vec![0u8; 512]).unwrap();
            print!("{}", fixture!("download_ok"));
        }
        "slow" => {
            let p = out_dir.join(format!("{pkg}.apk"));
            let mut f = fs::File::create(p).unwrap();
            for _ in 0..200 {
                f.write_all(&[0u8; 1024]).unwrap();
                f.flush().unwrap();
                sleep(Duration::from_millis(50));
            }
        }
        "exit0_error" => {
            print!("{}", fixture!("app_not_found"));
        }
        other => match error_fixture(other) {
            Some(text) => {
                // simulate a partial file before failing
                fs::write(out_dir.join(format!("{pkg}.apk.part")), b"partial").unwrap();
                eprint!("{text}");
                exit(1);
            }
            None => {
                eprintln!("unknown scenario {other}");
                exit(3);
            }
        },
    }
}
