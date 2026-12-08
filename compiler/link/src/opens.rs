// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The links and the files an app opens (spec 10.17): `[build]
//! url_schemes` and `file_types`, checked with the app's other settings,
//! and written into a Linux `.desktop` file and MIME types, or a macOS
//! `Info.plist`. Windows keeps them in the registry, which an installer
//! writes, so nothing is written for it yet.

use crate::app_info::AppInfo;
use crate::bundle::{escaped, string};

/// A kind of file an app opens: one of `[build] file_types`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileType {
    /// The name people see.
    pub name: String,
    /// Its extensions, without the dot.
    pub extensions: Vec<String>,
}

/// Checks `app`'s schemes and file types, as every system needs them.
pub(crate) fn check(app: &AppInfo) -> Result<(), String> {
    for scheme in &app.url_schemes {
        let mut chars = scheme.chars();
        let first = chars.next().is_some_and(|c| c.is_ascii_lowercase());
        let lower = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || "+-.".contains(c);
        if !first || !chars.all(lower) {
            return Err(format!(
                "the scheme {scheme:?} in `[build] url_schemes`: a scheme is a lowercase letter, then lowercase letters, digits, `+`, `-` and `.`, such as \"notes\""
            ));
        }
    }
    let mut seen: Vec<String> = Vec::new();
    for kind in &app.file_types {
        let name = &kind.name;
        if name.is_empty() || name.chars().any(char::is_control) {
            return Err(format!(
                "the file type {name:?} in `[build] file_types`: its `name` is what people see, so it can't be empty or hold a control character"
            ));
        }
        if kind.extensions.is_empty() {
            return Err(format!(
                "the file type {name:?} in `[build] file_types` has no extension: give it one, such as `extensions = [\"note\"]`"
            ));
        }
        for ext in &kind.extensions {
            let ok = |c: char| c.is_ascii_alphanumeric() || "-_.".contains(c);
            let dotted = ext.starts_with('.') || ext.ends_with('.');
            if ext.is_empty() || dotted || !ext.chars().all(ok) {
                return Err(format!(
                    "the extension {ext:?} of the file type {name:?} in `[build] file_types`: an extension is letters, digits, `-`, `_` and `.`, written without the dot before it, such as \"note\" or \"tar.gz\""
                ));
            }
            let lower = ext.to_ascii_lowercase();
            if seen.contains(&lower) {
                return Err(format!(
                    "the extension {ext:?} is in `[build] file_types` twice: a file has one type, so each extension is in one file type"
                ));
            }
            seen.push(lower);
        }
    }
    Ok(())
}

/// The MIME type a Linux desktop gives the files of `kind`: a new type of
/// the app's own, named after its first extension.
pub fn mime_type(app: &AppInfo, kind: &FileType) -> String {
    let first = kind.extensions.first().map_or("", String::as_str);
    format!("application/x-{}-{first}", app.identifier)
}

/// The field code a `.desktop` file's `Exec` ends in: `%u`, one link,
/// when the app opens links, else `%f`, one file, when it opens files.
pub(crate) fn exec_code(app: &AppInfo) -> Option<&'static str> {
    if !app.url_schemes.is_empty() {
        Some("%u")
    } else if !app.file_types.is_empty() {
        Some("%f")
    } else {
        None
    }
}

/// The value of a `.desktop` file's `MimeType`: each scheme's type, then
/// each file type's, each ending in `;`; `None` when there are none.
pub(crate) fn desktop_mime_types(app: &AppInfo) -> Option<String> {
    let schemes = (app.url_schemes.iter()).map(|s| format!("x-scheme-handler/{s};"));
    let files = (app.file_types.iter()).map(|kind| format!("{};", mime_type(app, kind)));
    let types: String = schemes.chain(files).collect();
    (!types.is_empty()).then_some(types)
}

/// The shared MIME info file that tells a Linux desktop which files have
/// each of `app`'s file types, by their extensions; `None` with no file
/// type.
pub fn mime_info(app: &AppInfo) -> Option<String> {
    if app.file_types.is_empty() {
        return None;
    }
    let mut out = String::from(concat!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n",
        "<mime-info xmlns=\"http://www.freedesktop.org/standards/shared-mime-info\">\n",
    ));
    for kind in &app.file_types {
        out += &format!("  <mime-type type=\"{}\">\n", mime_type(app, kind));
        out += &format!("    <comment>{}</comment>\n", escaped(&kind.name));
        for ext in &kind.extensions {
            out += &format!("    <glob pattern=\"*.{ext}\"/>\n");
        }
        out += "  </mime-type>\n";
    }
    Some(out + "</mime-info>\n")
}

/// The keys of a macOS `Info.plist` for the links and files `app` opens,
/// each with its value, written as a key of the plist's top `<dict>`:
/// `CFBundleURLTypes` and `CFBundleDocumentTypes`, when there are any.
pub(crate) fn plist_keys(app: &AppInfo) -> Vec<(&'static str, String)> {
    let mut keys = Vec::new();
    if !app.url_schemes.is_empty() {
        let schemes: Vec<String> = app.url_schemes.iter().map(|s| string(s)).collect();
        let url_type = dict(
            &[
                ("CFBundleURLName", string(&app.identifier)),
                ("CFBundleURLSchemes", array(&schemes, 3)),
            ],
            2,
        );
        keys.push(("CFBundleURLTypes", array(&[url_type], 1)));
    }
    if !app.file_types.is_empty() {
        let documents: Vec<String> = (app.file_types.iter())
            .map(|kind| {
                let exts: Vec<String> = kind.extensions.iter().map(|e| string(e)).collect();
                dict(
                    &[
                        ("CFBundleTypeExtensions", array(&exts, 3)),
                        ("CFBundleTypeName", string(&kind.name)),
                        ("CFBundleTypeRole", string("Editor")),
                    ],
                    2,
                )
            })
            .collect();
        keys.push(("CFBundleDocumentTypes", array(&documents, 1)));
    }
    keys
}

/// A plist `<array>` of `items` whose closing line is indented by
/// `depth` tabs and its items by one more; the caller indents its first.
fn array(items: &[String], depth: usize) -> String {
    let tabs = "\t".repeat(depth);
    let mut out = String::from("<array>\n");
    for item in items {
        out += &format!("{tabs}\t{item}\n");
    }
    out + &tabs + "</array>"
}

/// A plist `<dict>` of `keys`, indented as `array` is.
fn dict(keys: &[(&str, String)], depth: usize) -> String {
    let tabs = "\t".repeat(depth);
    let mut out = String::from("<dict>\n");
    for (key, value) in keys {
        out += &format!("{tabs}\t<key>{key}</key>\n{tabs}\t{value}\n");
    }
    out + &tabs + "</dict>"
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(schemes: &[&str], types: &[(&str, &[&str])]) -> AppInfo {
        AppInfo {
            name: "notes".into(),
            display_name: "Notes".into(),
            identifier: "com.example.notes".into(),
            url_schemes: schemes.iter().map(|s| s.to_string()).collect(),
            file_types: (types.iter())
                .map(|(name, exts)| FileType {
                    name: name.to_string(),
                    extensions: exts.iter().map(|e| e.to_string()).collect(),
                })
                .collect(),
            ..AppInfo::default()
        }
    }

    #[test]
    fn schemes_and_file_types_are_checked() {
        let right = [
            app(&["notes", "web+notes", "x-1.a"], &[]),
            app(&[], &[("Notes", &["note", "tar.gz", "my_note-2"])]),
            app(&[], &[("A", &["a"]), ("B", &["b"])]),
        ];
        for a in right {
            assert_eq!(a.check(), Ok(()), "{a:?}");
        }
        let wrong: [(AppInfo, &str); 9] = [
            (app(&["Notes"], &[]), "a lowercase letter"),
            (app(&["1notes"], &[]), "a lowercase letter"),
            (app(&["no tes"], &[]), "a lowercase letter"),
            (app(&[""], &[]), "a lowercase letter"),
            (app(&[], &[("", &["note"])]), "can't be empty"),
            (app(&[], &[("Notes", &[])]), "has no extension"),
            (app(&[], &[("Notes", &[".note"])]), "without the dot"),
            (app(&[], &[("Notes", &["no te"])]), "without the dot"),
            (app(&[], &[("A", &["note"]), ("B", &["NOTE"])]), "twice"),
        ];
        for (a, part) in wrong {
            let err = a.check().unwrap_err();
            assert!(err.contains(part), "{a:?}: {err}");
        }
    }

    #[test]
    fn the_exec_code_says_what_the_desktop_gives() {
        let cases: [(AppInfo, Option<&str>); 4] = [
            (app(&[], &[]), None),
            (app(&["notes"], &[]), Some("%u")),
            (app(&[], &[("Notes", &["note"])]), Some("%f")),
            (app(&["notes"], &[("Notes", &["note"])]), Some("%u")),
        ];
        for (a, code) in cases {
            assert_eq!(exec_code(&a), code, "{a:?}");
        }
        assert_eq!(desktop_mime_types(&app(&[], &[])), None);
        assert_eq!(mime_info(&app(&["notes"], &[])), None);
        assert!(plist_keys(&app(&[], &[])).is_empty());
    }
}
