// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `app.open(target)` (spec 14.30): a link or a file handed to the
//! program the person chose for it. Windows asks its shell
//! (`ShellExecuteW`, `open_windows.rs`); macOS starts `open` and Linux
//! `xdg-open`, as programs, with no shell. Which targets may be handed on
//! is checked here, apart from the calls, so it is tested on every
//! system without opening anything.

use kavach_runtime_core::fs_scope::{Scope, may_run};

#[cfg(windows)]
#[path = "open_windows.rs"]
mod system;

/// The schemes of the links handed on; any other could start any program
/// installed for it.
const SCHEMES: [&str; 3] = ["http", "https", "mailto"];

/// The scheme `target` starts with, in lower case (`https` of
/// `HTTPS://…`), or `None` for a path. A scheme is a letter, then
/// letters, digits, `+`, `-` and `.`, then `:`; one letter alone is a
/// Windows drive (`C:\notes.txt`), so a path.
pub fn scheme(target: &str) -> Option<String> {
    let (head, _) = target.split_once(':')?;
    let mut chars = head.chars();
    let first = chars.next()?;
    let named = head.len() > 1
        && first.is_ascii_alphabetic()
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'));
    named.then(|| head.to_ascii_lowercase())
}

/// Why `target` may not be opened, or `None` when it may: nothing to
/// open, a NUL in it, a scheme other than `http`, `https` and `mailto`,
/// or `scopes` that allow only some programs (`uses Process("git")`, spec
/// 14.23), as the system's program may be any.
pub fn refused(target: &str, scopes: &[Scope]) -> Option<String> {
    if target.is_empty() {
        return Some("there is nothing to open".to_string());
    }
    if target.contains('\0') {
        return Some("a link or path can't hold a NUL".to_string());
    }
    if let Some(s) = scheme(target)
        && !SCHEMES.contains(&s.as_str())
    {
        return Some(format!(
            "`{s}:` isn't opened: only http, https, mailto and files are"
        ));
    }
    // No program is named "", so any `Process("name")` refuses it.
    if !may_run(scopes, "") {
        return Some(
            "the system's program may be any, but `Process` here allows only some programs"
                .to_string(),
        );
    }
    None
}

/// What the system is given: a link as it is, a path made full, so one
/// that starts with `-` is never read as an option.
fn handed(target: &str) -> String {
    if scheme(target).is_some() {
        return target.to_string();
    }
    std::path::absolute(target)
        .map_or_else(|_| target.to_string(), |p| p.to_string_lossy().into_owned())
}

/// The program that opens `target` on Linux and macOS, and its one
/// argument.
#[cfg(any(unix, test))]
fn command(target: &str) -> (&'static str, String) {
    let program = if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    (program, handed(target))
}

/// Hands `target`, which `refused` allowed, to the system's program for
/// it. Gives back once the system was asked: it doesn't wait for the
/// program, nor say whether it opened the file.
#[cfg(windows)]
pub fn open(target: &str) -> Result<(), String> {
    system::open(&handed(target))
}

/// Hands `target`, which `refused` allowed, to `open` or `xdg-open`,
/// which runs on in a process group of its own, so a Ctrl+C that ends
/// this program doesn't reach what it opened; a thread reaps it.
#[cfg(unix)]
pub fn open(target: &str) -> Result<(), String> {
    use std::os::unix::process::CommandExt;
    use std::process::{Command, Stdio};
    let (program, arg) = command(target);
    let mut c = Command::new(program);
    c.arg(arg)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    match crate::system::unblocked(c.process_group(0)).spawn() {
        Ok(mut child) => {
            let _ = std::thread::spawn(move || child.wait());
            Ok(())
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            Err(format!("there is no `{program}` to open it with"))
        }
        Err(e) => Err(format!("`{program}` didn't start: {e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each target, and whether it is handed on: links of three schemes,
    /// in any case, and paths; nothing else.
    #[test]
    fn only_web_and_mail_links_and_paths_are_handed_on() {
        let cases = [
            ("https://kavachlang.com/docs", None),
            ("HTTP://example.com", None),
            ("mailto:someone@example.com", None),
            ("notes.txt", None),
            ("docs/a b.pdf", None),
            ("/home/a/report.pdf", None),
            (r"C:\Users\a\notes.txt", None),
            ("./notes:1", None),
            ("-notes.txt", None),
            ("ftp://example.com", Some("`ftp:`")),
            ("JavaScript:alert(1)", Some("`javascript:`")),
            ("file:///etc/passwd", Some("`file:`")),
            ("ms-settings:privacy", Some("`ms-settings:`")),
            ("steam://run/1", Some("`steam:`")),
            ("notes:1", Some("`notes:`")),
            ("", Some("nothing to open")),
            ("a\0b", Some("NUL")),
        ];
        for (target, want) in cases {
            let got = refused(target, &[]);
            match want {
                None => assert_eq!(got, None, "{target:?}"),
                Some(part) => {
                    let why = got.unwrap_or_else(|| panic!("{target:?} was allowed"));
                    assert!(why.contains(part), "{target:?}: {why}");
                }
            }
        }
    }

    /// Inside `uses Process("git")` nothing is opened; a folder scope
    /// doesn't matter.
    #[test]
    fn a_narrowed_process_opens_nothing() {
        let git = [Scope::Program("git".to_string())];
        let why = refused("https://example.com", &git).expect("refused");
        assert!(why.contains("`Process`"), "{why}");
        let folder = [Scope::Folder("data".into())];
        assert_eq!(refused("https://example.com", &folder), None);
    }

    /// The command Linux and macOS would run, never run here: a link as
    /// it is, a path made full, so `-notes.txt` is no option.
    #[test]
    fn the_opener_gets_the_link_or_a_full_path() {
        let opener = if cfg!(target_os = "macos") {
            "open"
        } else {
            "xdg-open"
        };
        let link = "https://example.com/a b?q=1&r=2";
        assert_eq!(command(link), (opener, link.to_string()));
        let (program, path) = command("-notes.txt");
        assert_eq!(program, opener);
        assert!(std::path::Path::new(&path).is_absolute(), "{path}");
        assert!(path.ends_with("-notes.txt"), "{path}");
    }
}
