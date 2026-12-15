// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach build --bundle` (spec 10.17, decision 0156): the app's
//! settings, which `kavach_pipeline::app_info` checks, written beside
//! the program.

use kavach_link::AppInfo;
use kavach_link::bundle::{self, System};
use std::path::{Path, PathBuf};

/// Takes `--bundle` out of `build`'s arguments (it comes before the
/// file, as `--compress` does): the arguments left, and whether it was
/// there.
pub(crate) fn take_flag(mut args: Vec<String>) -> (Vec<String>, bool) {
    if args.first().map(String::as_str) != Some("build") {
        return (args, false);
    }
    let at = (args.iter().skip(1))
        .take_while(|a| a.starts_with("--"))
        .position(|a| a == "--bundle");
    match at {
        Some(at) => {
            args.remove(at + 1);
            (args, true)
        }
        None => (args, false),
    }
}

/// Where the program goes, and what `kavach build` names as built: the
/// executable `out` (or one named after `file` here), or with `--bundle`
/// the program in its bundle, whose other files are written now, in the
/// folder `out` (or here).
pub(crate) fn place(
    app: &AppInfo,
    file: &str,
    out: Option<&str>,
    bundle: bool,
) -> Result<(PathBuf, PathBuf), String> {
    if bundle {
        let dir = PathBuf::from(out.unwrap_or("."));
        let b = bundle::bundle(app, System::host())?;
        bundle::write(&dir, &b)?;
        return Ok((dir.join(&b.program), dir.join(&b.shown)));
    }
    let out = match out {
        Some(o) => PathBuf::from(with_suffix(o, std::env::consts::EXE_SUFFIX)),
        None => {
            let stem = Path::new(file)
                .file_stem()
                .map_or("program".into(), |s| s.to_string_lossy().to_string());
            PathBuf::from(format!("{stem}{}", std::env::consts::EXE_SUFFIX))
        }
    };
    Ok((out.clone(), out))
}

/// `out`, the name `-o` gave, ending in this system's `suffix` for a
/// program, `.exe` on Windows, which can't start one without it (spec 10.9).
fn with_suffix(out: &str, suffix: &str) -> String {
    match out.to_lowercase().ends_with(suffix) {
        true => out.to_string(),
        false => format!("{out}{suffix}"),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_flag_is_taken_only_before_the_file() {
        let args = |list: &[&str]| list.iter().map(|a| a.to_string()).collect::<Vec<_>>();
        let cases: [(&[&str], &[&str], bool); 3] = [
            (&["build", "--bundle", "a.kav"], &["build", "a.kav"], true),
            (
                &["build", "--compress", "--bundle", "a.kav"],
                &["build", "--compress", "a.kav"],
                true,
            ),
            (
                &["build", "a.kav", "--bundle"],
                &["build", "a.kav", "--bundle"],
                false,
            ),
        ];
        for (given, left, found) in cases {
            assert_eq!(super::take_flag(args(given)), (args(left), found));
        }
    }
}
