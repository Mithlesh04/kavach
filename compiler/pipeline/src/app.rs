// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The app's settings in `kavach.toml` and its icon (spec 10.17, decision
//! 0156), checked by every command that reads the project, on every
//! system, so a project that builds on one system builds on the others.
//! A wrong one names its line in `kavach.toml`.

use kavach_link::{AppInfo, FileType};
use std::path::Path;

/// The settings of the app built from `file`, with their defaults, and
/// checked as every system needs them (spec 10.17).
pub fn app_info(file: &Path) -> Result<AppInfo, String> {
    let config = kavach_driver::Config::for_file(file)?;
    let toml = config.root.as_ref().map(|r| r.join("kavach.toml"));
    let at = |e: String| match &toml {
        Some(path) => located(e, path),
        None => e,
    };
    let name = match config.package.name.as_str() {
        "" => file
            .file_stem()
            .map_or("program".into(), |s| s.to_string_lossy().into_owned()),
        name => name.to_string(),
    };
    let build = config.build;
    let icon = build.icon.clone().unwrap_or_default();
    let app = AppInfo {
        display_name: build.display_name.unwrap_or_else(|| name.clone()),
        identifier: (build.identifier).unwrap_or_else(|| AppInfo::default_identifier(&name)),
        version: config.package.version,
        description: config.package.description,
        company: build.company,
        copyright: build.copyright,
        categories: build.categories,
        console: build.console,
        icon: kavach_driver::program_icon(file).map_err(at)?,
        url_schemes: build.url_schemes,
        file_types: (build.file_types.into_iter())
            .map(|t| FileType {
                name: t.name,
                extensions: t.extensions,
            })
            .collect(),
        name,
    };
    app.check().map_err(|e| match e.starts_with("the icon ") {
        true => at(format!("`icon = {icon:?}` in `[build]`: {e}")),
        false => at(e),
    })?;
    Ok(app)
}

/// `error` with the line of `kavach.toml` (at `path`) that holds the
/// setting it is about, as other setting errors name it (spec 13.6).
fn located(error: String, path: &Path) -> String {
    let keys = [
        ("icon", "icon"),
        ("the version", "version"),
        ("display_name", "display_name"),
        ("categor", "categories"),
        ("identifier", "identifier"),
        ("scheme", "url_schemes"),
        ("file type", "file_types"),
        ("extension", "file_types"),
    ];
    let key = keys.iter().find(|(says, _)| error.contains(says));
    let text = std::fs::read_to_string(path).unwrap_or_default();
    let line = key.and_then(|(_, key)| {
        (text.lines()).position(|l| {
            let l = l.trim_start().trim_start_matches("[[build.");
            l.strip_prefix(key)
                .is_some_and(|rest| rest.trim_start().starts_with(['=', ']']))
        })
    });
    let shown = kavach_driver::relative_path(path);
    match line {
        Some(n) => format!("{error}\n  --> {shown}:{}", n + 1),
        None => format!("{error}\n  --> {shown}"),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_setting_error_names_its_line() {
        let dir = std::env::temp_dir().join(format!("kavach-app-info-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("assets")).unwrap();
        let toml = "[package]\nname = \"notes\"\nversion = \"1.2.0\"\n\n[build]\nicon = \"assets/icon.png\"\n";
        std::fs::write(dir.join("kavach.toml"), toml).unwrap();
        std::fs::write(dir.join("assets/icon.png"), "not a picture").unwrap();
        let e = super::app_info(&dir.join("main.kav")).unwrap_err();
        let _ = std::fs::remove_dir_all(&dir);
        let want = "`icon = \"assets/icon.png\"` in `[build]`: the icon must be a PNG file";
        assert!(e.starts_with(want), "{e}");
        assert!(e.ends_with("kavach.toml:6"), "{e}");
    }
}
