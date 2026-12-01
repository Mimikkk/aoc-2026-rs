//! `aoc watch`: rebuild and rerun a day whenever its sources or examples change.
//!
//! Builds with the `watch` profile (optimized, no LTO) into `target/watch`, so it never fights
//! over `target/release/aoc.exe` with a running `cargo run --release`. A change while a build or
//! run is still going kills it and starts over, so an accidental infinite loop is harmless.

use std::{
    fs,
    path::{Path, PathBuf},
    process::{Child, Command},
    thread::sleep,
    time::{Duration, Instant, SystemTime},
};

use crate::root;

const POLL: Duration = Duration::from_millis(200);

type Snapshot = Vec<(PathBuf, SystemTime)>;

/// Modification times of every file that can affect the result.
fn snapshot() -> Snapshot {
    fn walk(dir: &Path, out: &mut Snapshot) {
        for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
            let path = entry.path();
            match entry.metadata() {
                Ok(m) if m.is_dir() => walk(&path, out),
                Ok(m) => out.push((path, m.modified().unwrap_or(SystemTime::UNIX_EPOCH))),
                Err(_) => {}
            }
        }
    }
    let mut out = Vec::new();
    walk(&root().join("src"), &mut out);
    walk(&root().join("examples"), &mut out);
    for file in ["Cargo.toml", "Cargo.lock"] {
        if let Ok(m) = fs::metadata(root().join(file)) {
            out.push((
                root().join(file),
                m.modified().unwrap_or(SystemTime::UNIX_EPOCH),
            ));
        }
    }
    out.sort();
    out
}

/// Waits until the snapshot differs from `last`, then until it settles (editors save in bursts).
fn changed(last: &mut Snapshot) -> bool {
    let now = snapshot();
    if now == *last {
        return false;
    }
    let mut settled = now;
    loop {
        sleep(Duration::from_millis(100));
        let again = snapshot();
        if again == settled {
            break;
        }
        settled = again;
    }
    *last = settled;
    true
}

enum Outcome {
    Finished(bool),
    Interrupted,
}

/// Waits for `child` to exit, killing it if a file changes in the meantime.
fn wait(mut child: Child, last: &mut Snapshot) -> Result<Outcome, String> {
    loop {
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            return Ok(Outcome::Finished(status.success()));
        }
        if changed(last) {
            child.kill().ok();
            child.wait().ok();
            return Ok(Outcome::Interrupted);
        }
        sleep(POLL);
    }
}

pub fn watch(year: u16, day: u8) -> Result<(), String> {
    let target = format!("{}/{day}", year % 100);
    let target_dir = root().join("target");
    let exe = target_dir
        .join("watch")
        .join(format!("aoc{}", std::env::consts::EXE_SUFFIX));
    let mut last = snapshot();

    loop {
        // Clear screen + scrollback, cursor home.
        print!("\x1b[2J\x1b[3J\x1b[H");
        println!("watching {year} day {day} - save a file to rerun, ctrl+c to quit\n");
        let start = Instant::now();

        let build = Command::new("cargo")
            .args(["build", "--quiet", "--profile", "watch", "--manifest-path"])
            .arg(root().join("Cargo.toml"))
            .arg("--target-dir")
            .arg(&target_dir)
            .spawn()
            .map_err(|e| format!("failed to start cargo: {e}"))?;
        let outcome = match wait(build, &mut last)? {
            Outcome::Finished(true) => {
                let run = Command::new(&exe)
                    .args(["run", &target, "--check"])
                    .spawn()
                    .map_err(|e| format!("failed to start {}: {e}", exe.display()))?;
                wait(run, &mut last)?
            }
            other => other,
        };

        match outcome {
            Outcome::Interrupted => continue,
            Outcome::Finished(ok) => {
                let mark = if ok { "done" } else { "failed" };
                println!(
                    "\n{mark} in {:.1?}, waiting for changes...",
                    start.elapsed()
                );
            }
        }
        while !changed(&mut last) {
            sleep(POLL);
        }
    }
}
