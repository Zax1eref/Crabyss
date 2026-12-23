//! Compiles and runs a player's code with the `rustc` on this computer.

use crabyss_core::judge::{RunRequest, RunResult};
use std::fs;
use std::io::{self, Read};
use std::path::PathBuf;
use std::process::{Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;
use std::time::{Duration, Instant};

const COMPILE_LIMIT: Duration = Duration::from_secs(60);
const RUN_LIMIT: Duration = Duration::from_secs(5);
const OUTPUT_LIMIT: u64 = 64 * 1024;
// For the final program, which works on a million fish and prints a film.
const LONG_RUN_LIMIT: Duration = Duration::from_secs(30);
const LONG_OUTPUT_LIMIT: u64 = 640 * 1024;

/// `rustc 1.99.1`, or `None` when there is no compiler here.
pub fn rustc_version() -> Option<String> {
    let out = Command::new("rustc").arg("--version").output().ok()?;
    let text = String::from_utf8(out.stdout).ok()?;
    let mut words = text.split_whitespace();
    Some(format!("{} {}", words.next()?, words.next()?))
}

/// A folder that removes itself.
struct Workshop(PathBuf);

impl Workshop {
    fn new() -> io::Result<Self> {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("crabyss-{}-{n}", std::process::id()));
        fs::create_dir_all(&dir)?;
        Ok(Self(dir))
    }
}

impl Drop for Workshop {
    fn drop(&mut self) {
        // A program that was just stopped can hold its file for a moment.
        for _ in 0..10 {
            if fs::remove_dir_all(&self.0).is_ok() {
                return;
            }
            thread::sleep(Duration::from_millis(50));
        }
    }
}

pub fn run(request: &RunRequest) -> io::Result<RunResult> {
    let shop = Workshop::new()?;
    fs::write(shop.0.join("main.rs"), &request.code)?;
    let program = shop.0.join(if cfg!(windows) { "main.exe" } else { "main" });

    let mut rustc = Command::new("rustc");
    rustc
        .current_dir(&shop.0)
        .args(["--edition", "2021", "--crate-name", "main", "--color", "never"])
        .args(["-C", "debuginfo=0", "main.rs", "-o"])
        .arg(&program);
    if request.tests {
        rustc.arg("--test");
    }
    if request.release {
        rustc.args(["-C", "opt-level=3"]);
    }
    let built = finish(rustc, COMPILE_LIMIT, OUTPUT_LIMIT)?;
    if !built.status.is_some_and(|s| s.success()) {
        return Ok(RunResult {
            stderr: built.stderr,
            ..RunResult::default()
        });
    }

    let mut play = Command::new(&program);
    play.current_dir(&shop.0);
    let (time, room) = if request.release { (LONG_RUN_LIMIT, LONG_OUTPUT_LIMIT) } else { (RUN_LIMIT, OUTPUT_LIMIT) };
    let ran = finish(play, time, room)?;
    Ok(RunResult {
        success: ran.status.is_some_and(|s| s.success()),
        // Once we stop reading, some programs end by themselves with an error
        // about the closed pipe. The flood is still the real reason.
        error: (ran.status.is_none() || ran.stdout.len() as u64 >= room)
            .then(|| "stopped: it ran too long or printed too much".into()),
        stdout: ran.stdout,
        stderr: ran.stderr,
    })
}

struct Finished {
    /// `None` when we had to stop it.
    status: Option<ExitStatus>,
    stdout: String,
    stderr: String,
}

fn finish(mut command: Command, limit: Duration, room: u64) -> io::Result<Finished> {
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let stdout = child.stdout.take().map(|p| thread::spawn(move || read_some(p, room)));
    let stderr = child.stderr.take().map(|p| thread::spawn(move || read_some(p, room)));
    let start = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break Some(status);
        }
        let flooded = stdout.as_ref().is_some_and(|h| h.is_finished());
        if start.elapsed() > limit || (flooded && child.try_wait()?.is_none() && still_running(&mut child)) {
            // It may have ended by itself in the meantime. Either way it is over.
            let _ = child.kill();
            let _ = child.wait();
            break None;
        }
        thread::sleep(Duration::from_millis(5));
    };
    let text = |h: Option<thread::JoinHandle<Vec<u8>>>| {
        let bytes = h.and_then(|h| h.join().ok()).unwrap_or_default();
        String::from_utf8_lossy(&bytes).into_owned()
    };
    Ok(Finished {
        status,
        stdout: text(stdout),
        stderr: text(stderr),
    })
}

/// Its output pipe is closed. Give it a moment to end properly.
fn still_running(child: &mut std::process::Child) -> bool {
    for _ in 0..40 {
        if !matches!(child.try_wait(), Ok(None)) {
            return false;
        }
        thread::sleep(Duration::from_millis(5));
    }
    true
}

fn read_some(pipe: impl Read, room: u64) -> Vec<u8> {
    let mut bytes = Vec::new();
    // An error here only means that there is nothing more to read.
    let _ = pipe.take(room).read_to_end(&mut bytes);
    bytes
}
