//! Executor de processos: lista de argumentos (nunca shell), captura de saída, cancelamento.

use std::ffi::OsStr;
use std::io::{self, Read};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Debug)]
pub enum Outcome {
    Finished {
        code: Option<i32>,
        stdout: String,
        stderr: String,
    },
    Cancelled,
    TimedOut,
}

impl Outcome {
    pub fn combined(&self) -> String {
        match self {
            Outcome::Finished { stdout, stderr, .. } => {
                let mut s = String::new();
                if !stdout.trim().is_empty() {
                    s.push_str(stdout.trim_end());
                }
                if !stderr.trim().is_empty() {
                    if !s.is_empty() {
                        s.push('\n');
                    }
                    s.push_str(stderr.trim_end());
                }
                s
            }
            Outcome::Cancelled => "cancelled".into(),
            Outcome::TimedOut => "timed out".into(),
        }
    }
}

const POLL: Duration = Duration::from_millis(150);

/// Monta um `Command` sem janela de console no Windows.
pub fn command(program: &Path) -> Command {
    #[allow(unused_mut)]
    let mut cmd = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

/// Executa `program args...` e espera o fim, chamando `tick` a cada ~150 ms.
/// Se `cancel` virar `true`, o processo é encerrado e o resultado é `Cancelled`.
pub fn run<I, S, F>(
    program: &Path,
    args: I,
    cancel: &AtomicBool,
    timeout: Option<Duration>,
    mut tick: F,
) -> io::Result<Outcome>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
    F: FnMut(),
{
    let mut cmd = command(program);
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let mut child = cmd.spawn()?;
    let out_h = spawn_reader(child.stdout.take());
    let err_h = spawn_reader(child.stderr.take());
    let started = Instant::now();

    let status = loop {
        if cancel.load(Ordering::SeqCst) {
            kill(&mut child);
            let _ = out_h.join();
            let _ = err_h.join();
            return Ok(Outcome::Cancelled);
        }
        if let Some(t) = timeout {
            if started.elapsed() > t {
                kill(&mut child);
                let _ = out_h.join();
                let _ = err_h.join();
                return Ok(Outcome::TimedOut);
            }
        }
        match child.try_wait()? {
            Some(status) => break status,
            None => {
                tick();
                thread::sleep(POLL);
            }
        }
    };

    let stdout = out_h.join().unwrap_or_default();
    let stderr = err_h.join().unwrap_or_default();
    Ok(Outcome::Finished {
        code: status.code(),
        stdout,
        stderr,
    })
}

fn kill(child: &mut Child) {
    let _ = child.kill();
    let _ = child.wait();
}

fn spawn_reader<R: Read + Send + 'static>(r: Option<R>) -> thread::JoinHandle<String> {
    thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(mut r) = r {
            let _ = r.read_to_end(&mut buf);
        }
        String::from_utf8_lossy(&buf).into_owned()
    })
}
