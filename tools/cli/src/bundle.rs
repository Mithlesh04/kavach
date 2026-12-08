// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The app's settings, which every `kavach build` checks and gives the
//! linker, and `kavach build --bundle` (spec 10.17, decision 0156).

use kavach_link::bundle::{self, System};
use kavach_link::{AppInfo, FileType};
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

/// The settings of the app built from `file`, with their defaults, and
/// checked as every system needs them (spec 10.17).
pub(crate) fn app_info(file: &Path) -> Result<AppInfo, String> {
    let config = kavach_driver::Config::for_file(file)?;
    let name = match config.package.name.as_str() {
        "" => file
            .file_stem()
            .map_or("program".into(), |s| s.to_string_lossy().into_owned()),
        name => name.to_string(),
    };
    let build = config.build;
    let app = AppInfo {
        display_name: build.display_name.unwrap_or_else(|| name.clone()),
        identifier: (build.identifier).unwrap_or_else(|| AppInfo::default_identifier(&name)),
        version: config.package.version,
        description: config.package.description,
        company: build.company,
        copyright: build.copyright,
        categories: build.categories,
        console: build.console,
        icon: kavach_driver::program_icon(file)?,
        url_schemes: build.url_schemes,
        file_types: (build.file_types.into_iter())
            .map(|t| FileType {
                name: t.name,
                extensions: t.extensions,
            })
            .collect(),
        name,
    };
    app.check()?;
    Ok(app)
}

/// The app's settings checked for `kavach run` too, as `kavach build`
/// checks them (spec 10.17): a project that runs also builds.
pub(crate) fn check_app(file: &str) -> Result<(), std::process::ExitCode> {
    app_info(Path::new(file)).map(drop).map_err(|e| {
        eprintln!("error: {e}");
        std::process::ExitCode::from(2)
    })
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
        Some(o) => PathBuf::from(o),
        None => {
            let stem = Path::new(file)
                .file_stem()
                .map_or("program".into(), |s| s.to_string_lossy().to_string());
            PathBuf::from(format!("{stem}{}", std::env::consts::EXE_SUFFIX))
        }
    };
    Ok((out.clone(), out))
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
