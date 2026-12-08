// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! An app as each desktop system takes it (spec 10.17, decision 0156):
//! `kavach build --bundle` puts the program and these files in a folder.
//! Plain file writing, so the files of every system are checked on any.

use crate::app_info::{AppInfo, numbers};
use crate::opens;
use std::path::{Path, PathBuf};

/// A system a bundle is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum System {
    Windows,
    Linux,
    MacOs,
}

impl System {
    /// The system this compiler runs on, which it builds programs for.
    pub fn host() -> System {
        match std::env::consts::OS {
            "windows" => System::Windows,
            "macos" => System::MacOs,
            _ => System::Linux,
        }
    }
}

/// A bundle's files, each path relative to the folder it goes in.
#[derive(Debug)]
pub struct Bundle {
    /// Where the program goes.
    pub program: PathBuf,
    /// The other files, with their bytes.
    pub files: Vec<(PathBuf, Vec<u8>)>,
    /// What `kavach build` names as built: the app folder on macOS, the
    /// program elsewhere.
    pub shown: PathBuf,
}

/// The bundle of `app` (checked) for `system`.
pub fn bundle(app: &AppInfo, system: System) -> Result<Bundle, String> {
    let name = &app.name;
    let mut files = Vec::new();
    match system {
        System::Windows => {
            let program = PathBuf::from(format!("{name}.exe"));
            Ok(Bundle {
                shown: program.clone(),
                program,
                files,
            })
        }
        System::Linux => {
            files.push((format!("{name}.desktop").into(), desktop_entry(app).into()));
            if let Some(png) = &app.icon {
                files.push((format!("{name}.png").into(), png.clone()));
            }
            if let Some(types) = opens::mime_info(app) {
                files.push((format!("{name}.xml").into(), types.into()));
            }
            Ok(Bundle {
                program: name.into(),
                shown: name.into(),
                files,
            })
        }
        System::MacOs => {
            let root = PathBuf::from(format!("{}.app", app.display_name));
            let contents = root.join("Contents");
            files.push((contents.join("Info.plist"), info_plist(app).into()));
            if let Some(png) = &app.icon {
                let file = contents.join("Resources").join(format!("{name}.icns"));
                files.push((file, icns(png)?));
            }
            Ok(Bundle {
                program: contents.join("MacOS").join(name),
                shown: root,
                files,
            })
        }
    }
}

/// Makes the folders of `bundle` under `dir`, and writes its files; the
/// program is linked into its place after.
pub fn write(dir: &Path, bundle: &Bundle) -> Result<(), String> {
    let paths = std::iter::once(&bundle.program).chain(bundle.files.iter().map(|(p, _)| p));
    for path in paths {
        let path = dir.join(path);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("can't make {}: {e}", parent.display()))?;
        }
    }
    for (path, bytes) in &bundle.files {
        let path = dir.join(path);
        std::fs::write(&path, bytes).map_err(|e| format!("can't write {}: {e}", path.display()))?;
    }
    Ok(())
}

/// The Linux `.desktop` file that puts `app` in the desktop's menus.
pub fn desktop_entry(app: &AppInfo) -> String {
    let mut out = String::from("[Desktop Entry]\nType=Application\n");
    out += &format!("Name={}\n", desktop_text(&app.display_name));
    if !app.description.is_empty() {
        out += &format!("Comment={}\n", desktop_text(&app.description));
    }
    let mut exec = exec_word(&app.name);
    if let Some(code) = opens::exec_code(app) {
        exec = format!("{exec} {code}");
    }
    out += &format!("Exec={}\n", desktop_text(&exec));
    if app.icon.is_some() {
        out += &format!("Icon={}\n", desktop_text(&app.name));
    }
    out += &format!("Terminal={}\n", app.console);
    if !app.categories.is_empty() {
        out += &format!("Categories={};\n", app.categories.join(";"));
    }
    if let Some(types) = opens::desktop_mime_types(app) {
        out += &format!("MimeType={types}\n");
    }
    out
}

/// `text` with the escapes of a `.desktop` file's text.
fn desktop_text(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        match c {
            '\\' => out += "\\\\",
            '\n' => out += "\\n",
            '\t' => out += "\\t",
            '\r' => out += "\\r",
            c => out.push(c),
        }
    }
    out
}

/// The program `name` as `Exec` names it: as it is when it is a plain
/// word, else in quotes, with `"`, `` ` ``, `$` and `\` escaped; a `%`
/// is written `%%` either way.
fn exec_word(name: &str) -> String {
    let plain = |c: char| c.is_ascii_alphanumeric() || "._+-%".contains(c);
    let name = name.replace('%', "%%");
    if name.chars().all(plain) {
        return name;
    }
    let mut out = String::from("\"");
    for c in name.chars() {
        if "\"`$\\".contains(c) {
            out.push('\\');
        }
        out.push(c);
    }
    out + "\""
}

/// The `Info.plist` of `app`'s macOS bundle.
pub fn info_plist(app: &AppInfo) -> String {
    let mut keys: Vec<(&str, String)> = vec![
        ("CFBundleDisplayName", string(&app.display_name)),
        ("CFBundleExecutable", string(&app.name)),
    ];
    if app.icon.is_some() {
        keys.push(("CFBundleIconFile", string(&format!("{}.icns", app.name))));
    }
    keys.push(("CFBundleIdentifier", string(&app.identifier)));
    keys.push(("CFBundleInfoDictionaryVersion", string("6.0")));
    keys.push(("CFBundleName", string(&app.display_name)));
    keys.push(("CFBundlePackageType", string("APPL")));
    if !app.version.is_empty() {
        let [a, b, c, _] = numbers(&app.version).unwrap_or_default();
        let short = format!("{a}.{b}.{c}");
        keys.push(("CFBundleShortVersionString", string(&short)));
        keys.push(("CFBundleVersion", string(&short)));
    }
    keys.push(("NSHighResolutionCapable", "<true/>".into()));
    if !app.copyright.is_empty() {
        keys.push(("NSHumanReadableCopyright", string(&app.copyright)));
    }
    keys.extend(opens::plist_keys(app));
    keys.sort_by_key(|(key, _)| *key);
    let mut out = String::from(concat!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n",
        "<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" ",
        "\"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n",
        "<plist version=\"1.0\">\n<dict>\n",
    ));
    for (key, value) in keys {
        out += &format!("\t<key>{key}</key>\n\t{value}\n");
    }
    out + "</dict>\n</plist>\n"
}

/// `text` as a plist's `<string>`, with XML's escapes.
pub(crate) fn string(text: &str) -> String {
    format!("<string>{}</string>", escaped(text))
}

/// `text` with XML's escapes, as an element's text.
pub(crate) fn escaped(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// The `.icns` file macOS takes an app's icon from, holding the PNG `png`
/// as it is, under the type for its size.
pub fn icns(png: &[u8]) -> Result<Vec<u8>, String> {
    let (width, height) = crate::resources::check_icon(png)?;
    let kind: &[u8; 4] = match (width, height) {
        (16, 16) => b"icp4",
        (32, 32) => b"icp5",
        (64, 64) => b"icp6",
        (128, 128) => b"ic07",
        (256, 256) => b"ic08",
        _ => {
            return Err(format!(
                "the icon is {width} × {height} pixels; for a macOS app it must be square, with a side of 16, 32, 64, 128 or 256 pixels"
            ));
        }
    };
    let mut out = b"icns".to_vec();
    out.extend_from_slice(&(16 + png.len() as u32).to_be_bytes());
    out.extend_from_slice(kind);
    out.extend_from_slice(&(8 + png.len() as u32).to_be_bytes());
    out.extend_from_slice(png);
    Ok(out)
}

#[cfg(test)]
#[path = "bundle_tests.rs"]
mod tests;
