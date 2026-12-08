// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What `kavach.toml` says about an app (spec 10.17, decision 0156): its
//! names, version, company and icon. A Windows executable carries them
//! as its version information (`version_resource`), and a bundle
//! (`bundle.rs`) writes them beside the program, with the links and files
//! the app opens (`opens.rs`).

/// An app's settings, with their defaults filled in.
#[derive(Clone, Debug)]
pub struct AppInfo {
    /// The package's `name`, or the source file's: names the files.
    pub name: String,
    /// `[build] display_name`, or `name`: the name people see.
    pub display_name: String,
    /// `[package] version`, as written; `""` when there is none.
    pub version: String,
    pub description: String,
    pub company: String,
    pub copyright: String,
    /// Freedesktop menu categories, for a Linux `.desktop` file.
    pub categories: Vec<String>,
    /// The macOS bundle identifier: `[build] identifier`, or
    /// `local.<name>`.
    pub identifier: String,
    /// `[build] console`.
    pub console: bool,
    /// The PNG `[build] icon` names.
    pub icon: Option<Vec<u8>>,
    /// `[build] url_schemes`: the links the app opens (`opens.rs`).
    pub url_schemes: Vec<String>,
    /// `[build] file_types`: the kinds of file the app opens.
    pub file_types: Vec<crate::opens::FileType>,
}

impl Default for AppInfo {
    fn default() -> Self {
        AppInfo {
            name: String::new(),
            display_name: String::new(),
            version: String::new(),
            description: String::new(),
            company: String::new(),
            copyright: String::new(),
            categories: Vec::new(),
            identifier: String::new(),
            console: true,
            icon: None,
            url_schemes: Vec::new(),
            file_types: Vec::new(),
        }
    }
}

impl AppInfo {
    /// The default identifier for the app `name`: `local.<name>`, with
    /// each character an identifier can't hold made `-`.
    pub fn default_identifier(name: &str) -> String {
        let name: String = (name.chars())
            .map(
                |c| match c.is_ascii_alphanumeric() || c == '-' || c == '.' {
                    true => c,
                    false => '-',
                },
            )
            .collect();
        format!("local.{}", name.trim_matches('.'))
    }

    /// Checks what every system needs, on every system, so a project that
    /// builds on one builds on the others (spec 10.17).
    pub fn check(&self) -> Result<(), String> {
        if let Some(png) = &self.icon {
            crate::resources::check_icon(png)?;
        }
        numbers(&self.version)?;
        let name = &self.display_name;
        if name.is_empty()
            || name
                .chars()
                .any(|c| c == '/' || c == '\\' || c.is_control())
        {
            return Err(format!(
                "`display_name = {name:?}` in `[build]`: it names a folder on macOS, so it can't be empty or hold `/`, `\\` or a control character"
            ));
        }
        for category in &self.categories {
            let ok = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
            if category.is_empty() || !category.chars().all(ok) {
                return Err(format!(
                    "the category {category:?} in `[build] categories`: a category is letters, digits, `-` and `_`, such as \"Game\" or \"Office\""
                ));
            }
        }
        let id = &self.identifier;
        let ok = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '.';
        if id.is_empty() || !id.chars().all(ok) || id.starts_with('.') || id.ends_with('.') {
            return Err(format!(
                "`identifier = {id:?}` in `[build]`: an identifier is letters, digits, `-` and `.`, such as \"com.example.notes\""
            ));
        }
        crate::opens::check(self)
    }
}

/// The four numbers Windows keeps of `version`: its leading numbers,
/// split by `.`, up to four, and 0 for the rest. `1.2.0-beta` is
/// `[1, 2, 0, 0]`.
pub fn numbers(version: &str) -> Result<[u16; 4], String> {
    let lead = version
        .find(|c: char| !c.is_ascii_digit() && c != '.')
        .map_or(version, |end| &version[..end]);
    let mut out = [0u16; 4];
    let parts = lead.split('.').take_while(|p| !p.is_empty()).take(4);
    for (slot, part) in out.iter_mut().zip(parts) {
        *slot = part.parse().map_err(|_| {
            format!(
                "the version `{version}`: Windows keeps each of its numbers in 16 bits, so `{part}` must be at most 65535"
            )
        })?;
    }
    Ok(out)
}

/// The data of the version resource (`RT_VERSION`) of an executable
/// named `file`: `VS_VERSIONINFO`, its fixed part and its text, in US
/// English and UTF-16. `app` has been checked.
pub fn version_resource(app: &AppInfo, file: &str) -> Vec<u8> {
    let [a, b, c, d] = numbers(&app.version).unwrap_or_default();
    let high = (u32::from(a) << 16) | u32::from(b);
    let low = (u32::from(c) << 16) | u32::from(d);
    let mut fixed = Vec::new();
    // The signature, the structure's version, the file's and the
    // product's version, which flags are meant (all), none set, for
    // 32-bit Windows NT and later, an application, no subtype or date.
    for word in [
        0xFEEF_04BD,
        0x0001_0000,
        high,
        low,
        high,
        low,
        0x3F,
        0,
        0x0004_0004,
        1,
        0,
        0,
        0,
    ] {
        fixed.extend_from_slice(&u32::to_le_bytes(word));
    }
    let description = match app.description.as_str() {
        "" => &app.display_name,
        d => d,
    };
    let fields = [
        ("CompanyName", app.company.as_str()),
        ("FileDescription", description),
        ("FileVersion", &app.version),
        ("InternalName", &app.name),
        ("LegalCopyright", &app.copyright),
        ("OriginalFilename", file),
        ("ProductName", &app.display_name),
        ("ProductVersion", &app.version),
    ];
    let strings: Vec<Vec<u8>> = (fields.iter())
        .filter(|(_, value)| !value.is_empty())
        .map(|(key, value)| {
            let text = utf16(value);
            block(key, &text, (text.len() / 2) as u16, true, &[])
        })
        .collect();
    // US English (0x0409) in Unicode (1200 = 0x04B0).
    let table = block("040904B0", &[], 0, true, &strings);
    let string_info = block("StringFileInfo", &[], 0, true, &[table]);
    let translation = block("Translation", &[0x09, 0x04, 0xB0, 0x04], 4, false, &[]);
    let var_info = block("VarFileInfo", &[], 0, true, &[translation]);
    block(
        "VS_VERSION_INFO",
        &fixed,
        fixed.len() as u16,
        false,
        &[string_info, var_info],
    )
}

/// `text` in UTF-16, ending in a zero.
fn utf16(text: &str) -> Vec<u8> {
    (text.encode_utf16().chain([0]))
        .flat_map(u16::to_le_bytes)
        .collect()
}

/// One block of version information: its length, its value's length
/// (`value_len`, in characters for text), whether it is text, its key,
/// its value and its children, each starting on four bytes. The length
/// leaves out the padding after the last child.
fn block(key: &str, value: &[u8], value_len: u16, text: bool, children: &[Vec<u8>]) -> Vec<u8> {
    let mut out = vec![0, 0];
    out.extend_from_slice(&value_len.to_le_bytes());
    out.extend_from_slice(&u16::from(text).to_le_bytes());
    out.extend_from_slice(&utf16(key));
    out.resize(out.len().next_multiple_of(4), 0);
    out.extend_from_slice(value);
    for child in children {
        out.resize(out.len().next_multiple_of(4), 0);
        out.extend_from_slice(child);
    }
    let len = out.len() as u16;
    out[..2].copy_from_slice(&len.to_le_bytes());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> AppInfo {
        AppInfo {
            name: "notes".into(),
            display_name: "Notes".into(),
            version: "1.2.3-beta".into(),
            identifier: "local.notes".into(),
            ..AppInfo::default()
        }
    }

    #[test]
    fn a_version_gives_its_leading_numbers() {
        let cases: [(&str, [u16; 4]); 6] = [
            ("1.2.3", [1, 2, 3, 0]),
            ("1.2.0-beta", [1, 2, 0, 0]),
            ("2026.12.1.7.9", [2026, 12, 1, 7]),
            ("", [0; 4]),
            ("v1.0", [0; 4]),
            ("65535", [65535, 0, 0, 0]),
        ];
        for (version, expected) in cases {
            assert_eq!(numbers(version), Ok(expected), "{version}");
        }
        assert!(numbers("1.70000").unwrap_err().contains("at most 65535"));
    }

    #[test]
    fn the_settings_are_checked() {
        assert_eq!(app().check(), Ok(()));
        let wrong = [
            AppInfo {
                display_name: "a/b".into(),
                ..app()
            },
            AppInfo {
                display_name: String::new(),
                ..app()
            },
            AppInfo {
                categories: vec!["Game;Office".into()],
                ..app()
            },
            AppInfo {
                identifier: "com.example.".into(),
                ..app()
            },
            AppInfo {
                identifier: "com example".into(),
                ..app()
            },
            AppInfo {
                version: "99999".into(),
                ..app()
            },
        ];
        for a in wrong {
            assert!(a.check().is_err(), "{a:?}");
        }
        assert_eq!(AppInfo::default_identifier("my app"), "local.my-app");
    }

    /// The key, the value and the children of the block at the start of
    /// `data`.
    fn read(data: &[u8]) -> (String, Vec<u8>, Vec<&[u8]>) {
        let word = |at: usize| u16::from_le_bytes([data[at], data[at + 1]]) as usize;
        let (len, value_len, text) = (word(0), word(2), word(4) == 1);
        let mut at = 6;
        let mut key = Vec::new();
        while word(at) != 0 {
            key.push(word(at) as u16);
            at += 2;
        }
        at = (at + 2).next_multiple_of(4);
        let value_bytes = if text { value_len * 2 } else { value_len };
        let value = data[at..at + value_bytes].to_vec();
        at = (at + value_bytes).next_multiple_of(4);
        let mut children = Vec::new();
        while at < len {
            let child_len = word(at);
            children.push(&data[at..at + child_len]);
            at = (at + child_len).next_multiple_of(4);
        }
        (String::from_utf16(&key).unwrap(), value, children)
    }

    #[test]
    fn the_version_resource_reads_back() {
        let data = version_resource(&app(), "notes.exe");
        let (key, fixed, children) = read(&data);
        assert_eq!(key, "VS_VERSION_INFO");
        assert_eq!(data.len(), u16::from_le_bytes([data[0], data[1]]) as usize);
        assert_eq!(&fixed[..4], &0xFEEF_04BDu32.to_le_bytes());
        // 1.2 and 3.0, in the file's version and the product's.
        assert_eq!(&fixed[8..16], &[2, 0, 1, 0, 0, 0, 3, 0]);
        assert_eq!(&fixed[16..24], &fixed[8..16]);
        let (info, _, tables) = read(children[0]);
        assert_eq!(info, "StringFileInfo");
        let (lang, _, strings) = read(tables[0]);
        assert_eq!(lang, "040904B0");
        let fields: Vec<(String, String)> = (strings.iter())
            .map(|s| {
                let (k, v, _) = read(s);
                let units: Vec<u16> = (v.chunks(2))
                    .map(|p| u16::from_le_bytes([p[0], p[1]]))
                    .take_while(|u| *u != 0)
                    .collect();
                (k, String::from_utf16(&units).unwrap())
            })
            .collect();
        let expected = [
            ("FileDescription", "Notes"),
            ("FileVersion", "1.2.3-beta"),
            ("InternalName", "notes"),
            ("OriginalFilename", "notes.exe"),
            ("ProductName", "Notes"),
            ("ProductVersion", "1.2.3-beta"),
        ];
        let expected: Vec<(String, String)> = (expected.iter())
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        assert_eq!(fields, expected, "no company or copyright: left out");
        let (var, _, vars) = read(children[1]);
        assert_eq!(var, "VarFileInfo");
        assert_eq!(
            read(vars[0]),
            ("Translation".into(), vec![9, 4, 0xB0, 4], vec![])
        );
    }
}
