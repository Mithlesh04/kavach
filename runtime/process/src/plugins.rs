// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Plugins' processes, from the game's side (spec 8.10, decision 0219):
//! each `plugin.load` starts the host program, `kavach-plugin-host`,
//! beside the running program, and talks to it in lines on its standard
//! input and output. The interpreter and native code both call these, by
//! the plugin's number. How the host is started is each system's own:
//! on Linux it locks itself in (`sandbox.rs`); on Windows the game starts
//! it in an AppContainer and a job (`plugins_windows.rs`).

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

/// The host program's file name.
pub const HOST: &str = if cfg!(windows) {
    "kavach-plugin-host.exe"
} else {
    "kavach-plugin-host"
};

/// A started host: its standard streams and its process.
pub(crate) struct Started {
    pub(crate) input: Box<dyn Write + Send>,
    pub(crate) output: Box<dyn Read + Send>,
    pub(crate) errors: Box<dyn Read + Send>,
    pub(crate) process: Box<dyn Running>,
}

/// A host's process, as each system holds it.
pub(crate) trait Running: Send {
    fn kill(&mut self);
    /// Waits for its end: how it ended, or `None` when it broke a rule
    /// of its sandbox.
    fn wait(&mut self) -> Option<String>;
}

/// A plugin's process: what it prints, line by line, its standard error
/// so far, and why it ended once it has; and its first line and memory,
/// to start it again after it ended.
struct Host {
    child: Option<Box<dyn Running>>,
    input: Option<Box<dyn Write + Send>>,
    lines: Arc<Mutex<Receiver<String>>>,
    errors: Arc<Mutex<String>>,
    why: Option<String>,
    load: String,
    memory: u64,
}

fn hosts() -> std::sync::MutexGuard<'static, HashMap<i64, Host>> {
    static HOSTS: OnceLock<Mutex<HashMap<i64, Host>>> = OnceLock::new();
    HOSTS
        .get_or_init(Mutex::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

fn next_number() -> i64 {
    static NEXT: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(1);
    NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

/// Where the host program is: `KAVACH_PLUGIN_HOST` when set (the
/// command line sets it for programs it runs itself), else beside the
/// running program, where `kavach build` puts it.
pub fn host_path() -> PathBuf {
    if let Some(p) = std::env::var_os("KAVACH_PLUGIN_HOST") {
        return PathBuf::from(p);
    }
    let exe = std::env::current_exe().unwrap_or_default();
    exe.with_file_name(HOST)
}

/// Starts a plugin's process with a budget of `memory` bytes and sends
/// it `load`, its first line. Gives its number; a process that couldn't
/// start is one that has ended, with the reason in `why`.
pub fn open(load: &str, memory: i64) -> i64 {
    let id = next_number();
    let (_, rx) = mpsc::channel();
    let mut host = Host {
        child: None,
        input: None,
        lines: Arc::new(Mutex::new(rx)),
        errors: Arc::default(),
        why: None,
        load: load.to_string(),
        memory: memory.max(0) as u64,
    };
    launch(&mut host);
    hosts().insert(id, host);
    send(id, load);
    id
}

/// Starts `host`'s process, with threads reading what it prints.
fn launch(host: &mut Host) {
    let (tx, rx) = mpsc::channel();
    host.lines = Arc::new(Mutex::new(rx));
    host.errors = Arc::default();
    host.why = None;
    match start(host.memory, &[]) {
        Ok(started) => {
            let (out, mut err) = (started.output, started.errors);
            host.input = Some(started.input);
            std::thread::spawn(move || {
                for line in BufReader::new(out).lines() {
                    let Ok(line) = line else { break };
                    if tx.send(line).is_err() {
                        break;
                    }
                }
            });
            {
                let errors = host.errors.clone();
                std::thread::spawn(move || {
                    let mut buf = [0u8; 4096];
                    while let Ok(n @ 1..) = err.read(&mut buf) {
                        let mut kept = errors.lock().unwrap_or_else(|e| e.into_inner());
                        kept.push_str(&String::from_utf8_lossy(&buf[..n]));
                        if kept.len() > 16_384 {
                            let cut = kept.len() - 8_192;
                            let cut = (cut..kept.len()).find(|i| kept.is_char_boundary(*i));
                            *kept = kept[cut.unwrap_or(0)..].to_string();
                        }
                    }
                });
            }
            host.child = Some(started.process);
        }
        Err(why) => host.why = Some(why),
    }
}

/// The host program, started sandboxed with its standard streams as
/// pipes, and `extra` arguments.
fn start(memory: u64, extra: &[String]) -> Result<Started, String> {
    start_at(&host_path(), memory, extra)
}

fn start_at(path: &Path, memory: u64, extra: &[String]) -> Result<Started, String> {
    if !path.is_file() {
        return Err(format!(
            "the plugin host `{}` isn't there: `kavach build` puts it beside the program",
            path.display()
        ));
    }
    system_start(path, memory, extra)
}

#[cfg(windows)]
fn system_start(path: &Path, memory: u64, extra: &[String]) -> Result<Started, String> {
    crate::plugins_windows::start(path, memory, crate::sandbox::MARGIN, extra)
}

/// On Linux the host locks itself in, before it reads anything.
#[cfg(target_os = "linux")]
fn system_start(path: &Path, memory: u64, extra: &[String]) -> Result<Started, String> {
    let mut child = std::process::Command::new(path)
        .arg("--memory")
        .arg(memory.to_string())
        .args(extra)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .env_clear()
        .spawn()
        .map_err(|e| format!("the plugin host couldn't start: {e}"))?;
    let (Some(input), Some(output), Some(errors)) =
        (child.stdin.take(), child.stdout.take(), child.stderr.take())
    else {
        let _ = child.kill();
        return Err("the plugin host has no pipes".into());
    };
    Ok(Started {
        input: Box::new(input),
        output: Box::new(output),
        errors: Box::new(errors),
        process: Box::new(child),
    })
}

#[cfg(target_os = "linux")]
impl Running for std::process::Child {
    fn kill(&mut self) {
        let _ = std::process::Child::kill(self);
    }

    fn wait(&mut self) -> Option<String> {
        use std::os::unix::process::ExitStatusExt;
        match std::process::Child::wait(self) {
            Ok(s) if s.signal() == Some(libc::SIGSYS) => None,
            Ok(s) => Some(s.to_string()),
            Err(e) => Some(e.to_string()),
        }
    }
}

#[cfg(not(any(windows, target_os = "linux")))]
fn system_start(_: &Path, _: u64, _: &[String]) -> Result<Started, String> {
    Err("this system can't sandbox a plugin yet (spec 8.10)".to_string())
}

/// For the tests: the host at `host` started sandboxed to try `file` and
/// the port `port` on this machine; what it printed, and how it ended.
pub fn probe(host: &Path, file: &Path, port: u16) -> Result<(String, Option<String>), String> {
    let extra = [
        "--probe-sandbox".to_string(),
        file.display().to_string(),
        port.to_string(),
    ];
    let mut started = start_at(host, 64 << 20, &extra)?;
    drop(started.input);
    let mut out = String::new();
    let _ = started.output.read_to_string(&mut out);
    Ok((out, started.process.wait()))
}

/// Sends a line to plugin `id`. A process that ended is started again
/// first, with its first line: a plugin keeps no state (spec 8.10).
pub fn send(id: i64, line: &str) {
    let mut all = hosts();
    let Some(host) = all.get_mut(&id) else { return };
    if host.child.is_none() && host.why.is_some() && line != host.load {
        launch(host);
        let load = host.load.clone();
        write(host, &load);
        let first = host
            .lines
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .recv_timeout(Duration::from_secs(60));
        if first.as_deref() != Ok("\"Loaded\"") {
            host.input = None;
            if let Some(mut child) = host.child.take() {
                child.kill();
                child.wait();
            }
            host.why = Some("it couldn't be started again".to_string());
            return;
        }
    }
    write(host, line);
}

fn write(host: &mut Host, line: &str) {
    let Some(input) = host.input.as_mut() else {
        return;
    };
    let sent = input
        .write_all(line.as_bytes())
        .and_then(|()| input.write_all(b"\n"))
        .and_then(|()| input.flush());
    if sent.is_err() {
        host.input = None;
    }
}

/// The next line plugin `id` printed, waiting at most `wait_ms`
/// milliseconds; `None` once it has ended, or when it took longer, which
/// ends it.
pub fn next(id: i64, wait_ms: i64) -> Option<String> {
    let lines = hosts().get(&id)?.lines.clone();
    let wait = Duration::from_millis(wait_ms.max(1) as u64);
    let got = lines
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .recv_timeout(wait);
    match got {
        Ok(line) => Some(line),
        Err(RecvTimeoutError::Timeout) => {
            end(id, Some(format!("it took longer than {wait_ms} ms")));
            None
        }
        Err(RecvTimeoutError::Disconnected) => {
            end(id, None);
            None
        }
    }
}

/// Why plugin `id` ended: what the game says in `Denied`.
pub fn why(id: i64) -> String {
    hosts()
        .get(&id)
        .and_then(|h| h.why.clone())
        .unwrap_or_else(|| "its process ended".to_string())
}

/// Ends plugin `id`'s process and forgets it.
pub fn close(id: i64) {
    end(id, Some("it was closed".to_string()));
    hosts().remove(&id);
}

/// Ends the process, once, and keeps why: `reason`, or how it ended and
/// the last line of its standard error.
fn end(id: i64, reason: Option<String>) {
    let mut all = hosts();
    let Some(host) = all.get_mut(&id) else { return };
    host.input = None;
    let Some(mut child) = host.child.take() else {
        return;
    };
    if reason.is_some() {
        child.kill();
    }
    let status = child.wait();
    let said = host
        .errors
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone();
    let last = said
        .lines()
        .rev()
        .find(|l| !l.trim().is_empty() && !l.starts_with("note: "))
        .unwrap_or("");
    host.why = Some(match (reason, status) {
        (Some(r), _) => r,
        (None, None) => "it broke a rule of its sandbox".to_string(),
        (None, Some(s)) => ended(&s, last),
    });
}

fn ended(status: &str, last: &str) -> String {
    // Rust's own last words, the same on every run and system.
    if last.contains("has overflowed its stack") || last.contains("stack overflow") {
        return "its calls nested too deep".to_string();
    }
    let memory = ["memory allocation of", "capacity overflow", "out of memory"];
    if memory.iter().any(|m| last.contains(m)) || status.contains("0xc0000017") {
        return "it ran out of memory".to_string();
    }
    match last.strip_prefix("panic: ") {
        Some(p) => format!("panicked: {p}"),
        None if last.is_empty() => format!("its process ended ({status})"),
        None => format!("its process ended: {last}"),
    }
}
