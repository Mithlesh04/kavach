// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Running one program of a case with a time limit. Its output goes to
//! files outside the case's folder, so a program that lists its folder
//! sees only its own files, and a full pipe can never stop it. On Linux
//! and macOS the program leads a process group of its own, so a time
//! limit ends everything it started.

use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// The most bytes a program may print.
const MOST_PRINTED: u64 = 256_000_000;

/// What a finished program gave.
pub(super) struct Ran {
    pub(super) stdout: String,
    pub(super) stderr: String,
    /// The exit code; none when a signal ended it.
    pub(super) code: Option<i32>,
    pub(super) timed_out: bool,
}

impl Ran {
    /// The exit code as the conformance runner reads it: -1 for a signal.
    pub(super) fn exit(&self) -> i32 {
        self.code.unwrap_or(-1)
    }
}

/// Runs `cmd` in `dir`, with `stdin` as its input (none: empty), its
/// output in `io`, for at most `limit`.
pub(super) fn run(
    mut cmd: Command,
    dir: &Path,
    io: &Path,
    stdin: Option<&str>,
    limit: Duration,
) -> Ran {
    let failed = |why: String| Ran {
        stdout: String::new(),
        stderr: why,
        code: Some(-1),
        timed_out: false,
    };
    let (out_path, err_path, in_path) = (io.join("stdout"), io.join("stderr"), io.join("stdin"));
    let files = (|| -> std::io::Result<(File, File, Stdio)> {
        let input = match stdin {
            Some(text) => {
                std::fs::write(&in_path, text)?;
                Stdio::from(File::open(&in_path)?)
            }
            None => Stdio::null(),
        };
        Ok((File::create(&out_path)?, File::create(&err_path)?, input))
    })();
    let (out, err, input) = match files {
        Ok(f) => f,
        Err(e) => return failed(format!("can't make the run's files: {e}")),
    };
    cmd.current_dir(dir).stdin(input).stdout(out).stderr(err);
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut cmd, 0);
    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => return failed(format!("can't start {:?}: {e}", cmd.get_program())),
    };
    // A program that prints without end is stopped as one that runs
    // without end is.
    let printed = || {
        let size = |p: &Path| std::fs::metadata(p).map_or(0, |m| m.len());
        size(&out_path).max(size(&err_path))
    };
    let start = Instant::now();
    let mut timed_out = false;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) if start.elapsed() > limit || printed() > MOST_PRINTED => {
                timed_out = true;
                stop(&mut child);
                break child.wait().ok();
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(10)),
            Err(_) => break None,
        }
    };
    let read = |p: &Path| {
        let bytes = std::fs::read(p).unwrap_or_default();
        String::from_utf8_lossy(&bytes).replace("\r\n", "\n")
    };
    Ran {
        stdout: read(&out_path),
        stderr: read(&err_path),
        code: status.and_then(|s| s.code()),
        timed_out,
    }
}

/// Gives a program its temporary folder, and finds the C libraries in
/// `libs`: for the linker, and for the program it makes.
pub(super) fn surround(cmd: &mut Command, temp: Option<&Path>, libs: &[PathBuf]) {
    if let Some(dir) = temp {
        let _ = std::fs::create_dir_all(dir);
        for name in ["TMPDIR", "TMP", "TEMP"] {
            cmd.env(name, dir);
        }
    }
    let names = match std::env::consts::OS {
        "windows" => ["LIB", "PATH"],
        "macos" => ["LIBRARY_PATH", "DYLD_LIBRARY_PATH"],
        _ => ["LIBRARY_PATH", "LD_LIBRARY_PATH"],
    };
    for name in names.into_iter().filter(|_| !libs.is_empty()) {
        let before = std::env::var_os(name).unwrap_or_default();
        let before = std::env::split_paths(&before).filter(|p| !p.as_os_str().is_empty());
        if let Ok(paths) = std::env::join_paths(libs.iter().cloned().chain(before)) {
            cmd.env(name, paths);
        }
    }
}

/// Ends a program and, on Linux and macOS, its whole process group.
fn stop(child: &mut std::process::Child) {
    #[cfg(unix)]
    {
        let _ = Command::new("kill")
            .args(["-KILL", "--", &format!("-{}", child.id())])
            .status();
    }
    let _ = child.kill();
}

/// A command line split into words: `"…"` and `'…'` keep spaces, and
/// `\` in `"…"` takes the next character as it is.
pub(super) fn words(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut word: Option<String> = None;
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        match c {
            ' ' | '\t' => {
                out.extend(word.take());
            }
            '"' => {
                let w = word.get_or_insert_with(String::new);
                while let Some(c) = chars.next() {
                    match c {
                        '"' => break,
                        '\\' => w.extend(chars.next()),
                        c => w.push(c),
                    }
                }
            }
            '\'' => {
                let w = word.get_or_insert_with(String::new);
                w.extend(chars.by_ref().take_while(|&c| c != '\''));
            }
            c => word.get_or_insert_with(String::new).push(c),
        }
    }
    out.extend(word);
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_command_line_splits_as_a_shell_would() {
        for (line, words) in [
            (
                "kavach eval \"1 + 2\" \"3 + 4\"",
                vec!["kavach", "eval", "1 + 2", "3 + 4"],
            ),
            (
                "kavach  fmt --check src/main.kav",
                vec!["kavach", "fmt", "--check", "src/main.kav"],
            ),
            (
                "kavach eval \"say(\\\"hi\\\")\"",
                vec!["kavach", "eval", "say(\"hi\")"],
            ),
            (
                "kv run 'a b' < in.txt",
                vec!["kv", "run", "a b", "<", "in.txt"],
            ),
            ("kavach eval \"\"", vec!["kavach", "eval", ""]),
        ] {
            assert_eq!(super::words(line), words, "{line}");
        }
    }
}
