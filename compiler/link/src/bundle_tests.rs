// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The files of a bundle for each system (spec 10.17), checked here on
//! any system.

use super::*;

/// The header of a PNG of `w` × `h` pixels, as much as `check_icon` reads.
fn png(w: u32, h: u32) -> Vec<u8> {
    let mut b = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 13];
    b.extend_from_slice(b"IHDR");
    b.extend_from_slice(&w.to_be_bytes());
    b.extend_from_slice(&h.to_be_bytes());
    b.extend_from_slice(&[8, 6, 0, 0, 0]);
    b
}

/// The app of spec 10.17's example.
fn notes() -> AppInfo {
    AppInfo {
        name: "notes".into(),
        display_name: "Notes".into(),
        version: "1.2.0".into(),
        description: "Write and find notes".into(),
        company: "Example Ltd".into(),
        copyright: "Copyright 2026 Example Ltd".into(),
        categories: vec!["Office".into(), "Utility".into()],
        identifier: "com.example.notes".into(),
        console: false,
        icon: Some(png(128, 128)),
        url_schemes: vec![],
        file_types: vec![],
    }
}

#[test]
fn the_desktop_entry_is_the_one_the_spec_shows() {
    assert_eq!(
        desktop_entry(&notes()),
        "[Desktop Entry]
Type=Application
Name=Notes
Comment=Write and find notes
Exec=notes
Icon=notes
Terminal=false
Categories=Office;Utility;
"
    );
    // No description, icon or category: no line for them; a console
    // program opens in a terminal.
    let plain = AppInfo {
        name: "my tool".into(),
        display_name: "Tab\tand \\ back".into(),
        description: String::new(),
        categories: vec![],
        icon: None,
        console: true,
        ..notes()
    };
    assert_eq!(
        desktop_entry(&plain),
        "[Desktop Entry]
Type=Application
Name=Tab\\tand \\\\ back
Exec=\"my tool\"
Terminal=true
"
    );
    assert_eq!(exec_word("50%"), "50%%");
    assert_eq!(exec_word("a\"$b"), "\"a\\\"\\$b\"");
}

#[test]
fn the_info_plist_names_the_app() {
    let app = AppInfo {
        copyright: "© 2026 A & B <ab>".into(),
        version: "1.2.0-beta".into(),
        ..notes()
    };
    let plist = info_plist(&app);
    assert!(plist.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist"));
    assert!(plist.ends_with("</dict>\n</plist>\n"));
    for pair in [
        "<key>CFBundleDisplayName</key>\n\t<string>Notes</string>",
        "<key>CFBundleExecutable</key>\n\t<string>notes</string>",
        "<key>CFBundleIconFile</key>\n\t<string>notes.icns</string>",
        "<key>CFBundleIdentifier</key>\n\t<string>com.example.notes</string>",
        "<key>CFBundleName</key>\n\t<string>Notes</string>",
        "<key>CFBundlePackageType</key>\n\t<string>APPL</string>",
        "<key>CFBundleShortVersionString</key>\n\t<string>1.2.0</string>",
        "<key>CFBundleVersion</key>\n\t<string>1.2.0</string>",
        "<key>NSHighResolutionCapable</key>\n\t<true/>",
        "<key>NSHumanReadableCopyright</key>\n\t<string>© 2026 A &amp; B &lt;ab&gt;</string>",
    ] {
        assert!(plist.contains(pair), "{pair}\n{plist}");
    }
    // With no icon, version or copyright, no key for them.
    let bare = info_plist(&AppInfo {
        icon: None,
        version: String::new(),
        copyright: String::new(),
        ..notes()
    });
    for key in [
        "CFBundleIconFile",
        "CFBundleVersion",
        "NSHumanReadableCopyright",
    ] {
        assert!(!bare.contains(key), "{key}");
    }
}

#[test]
fn an_icns_holds_the_png_under_its_sizes_type() {
    let icon = png(256, 256);
    let file = icns(&icon).unwrap();
    assert_eq!(&file[..4], b"icns");
    assert_eq!(
        u32::from_be_bytes(file[4..8].try_into().unwrap()) as usize,
        file.len()
    );
    assert_eq!(&file[8..12], b"ic08");
    assert_eq!(
        u32::from_be_bytes(file[12..16].try_into().unwrap()) as usize,
        8 + icon.len()
    );
    assert_eq!(&file[16..], &icon[..]);
    assert_eq!(&icns(&png(16, 16)).unwrap()[8..12], b"icp4");
    let err = icns(&png(100, 100)).unwrap_err();
    assert!(err.contains("16, 32, 64, 128 or 256"), "{err}");
    assert!(icns(&png(128, 64)).is_err());
}

/// The files under `dir`, as `/`-separated paths, sorted.
fn listed(dir: &Path) -> Vec<String> {
    let mut out = Vec::new();
    let mut todo = vec![dir.to_path_buf()];
    while let Some(d) = todo.pop() {
        for entry in std::fs::read_dir(&d).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                todo.push(path);
            } else {
                let rel = path.strip_prefix(dir).unwrap().to_string_lossy();
                out.push(rel.replace('\\', "/"));
            }
        }
    }
    out.sort();
    out
}

#[test]
fn each_system_lays_its_bundle_out_in_a_folder() {
    let dir = std::env::temp_dir().join(format!("kavach-bundle-{}", std::process::id()));
    let cases: [(System, &[&str], &str); 3] = [
        (System::Windows, &["notes.exe"], "notes.exe"),
        (
            System::Linux,
            &["notes", "notes.desktop", "notes.png"],
            "notes",
        ),
        (
            System::MacOs,
            &[
                "Notes.app/Contents/Info.plist",
                "Notes.app/Contents/MacOS/notes",
                "Notes.app/Contents/Resources/notes.icns",
            ],
            "Notes.app",
        ),
    ];
    for (system, files, shown) in cases {
        let folder = dir.join(format!("{system:?}"));
        let b = bundle(&notes(), system).unwrap();
        write(&folder, &b).unwrap();
        // The program is linked into its place after; here, a stand-in.
        std::fs::write(folder.join(&b.program), b"program").unwrap();
        assert_eq!(listed(&folder), files, "{system:?}");
        assert_eq!(b.shown, Path::new(shown));
        if system == System::Linux {
            let png = std::fs::read(folder.join("notes.png")).unwrap();
            assert_eq!(png, notes().icon.unwrap());
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
    // A macOS icon of a size `.icns` can't hold stops the bundle.
    let odd = AppInfo {
        icon: Some(png(100, 100)),
        ..notes()
    };
    assert!(bundle(&odd, System::MacOs).is_err());
    assert!(bundle(&odd, System::Linux).is_ok());
}

/// The app of spec 10.17's "Links and files the app opens".
fn opener() -> AppInfo {
    AppInfo {
        url_schemes: vec!["notes".into()],
        file_types: vec![opens::FileType {
            name: "Notes document".into(),
            extensions: vec!["note".into()],
        }],
        ..notes()
    }
}

#[test]
fn the_desktop_entry_names_the_links_and_files_the_spec_shows() {
    assert_eq!(
        desktop_entry(&opener()),
        "[Desktop Entry]
Type=Application
Name=Notes
Comment=Write and find notes
Exec=notes %u
Icon=notes
Terminal=false
Categories=Office;Utility;
MimeType=x-scheme-handler/notes;application/x-com.example.notes-note;
"
    );
    assert_eq!(
        opens::mime_info(&opener()).unwrap(),
        r#"<?xml version="1.0" encoding="UTF-8"?>
<mime-info xmlns="http://www.freedesktop.org/standards/shared-mime-info">
  <mime-type type="application/x-com.example.notes-note">
    <comment>Notes document</comment>
    <glob pattern="*.note"/>
  </mime-type>
</mime-info>
"#
    );
    // Files only: `Exec` takes one file's path, not a link.
    let files = AppInfo {
        name: "my tool".into(),
        url_schemes: vec![],
        file_types: vec![opens::FileType {
            name: "A & B".into(),
            extensions: vec!["a".into(), "b".into()],
        }],
        ..notes()
    };
    let entry = desktop_entry(&files);
    assert!(entry.contains("Exec=\"my tool\" %f\n"), "{entry}");
    assert!(
        entry.contains("MimeType=application/x-com.example.notes-a;\n"),
        "{entry}"
    );
    let xml = opens::mime_info(&files).unwrap();
    for line in [
        "  <mime-type type=\"application/x-com.example.notes-a\">\n",
        "    <comment>A &amp; B</comment>\n",
        "    <glob pattern=\"*.a\"/>\n    <glob pattern=\"*.b\"/>\n",
    ] {
        assert!(xml.contains(line), "{line}\n{xml}");
    }
    // The Linux folder holds the types; Windows keeps them in the
    // registry, which an installer writes, so it gets nothing more.
    let linux = bundle(&opener(), System::Linux).unwrap();
    let names: Vec<String> = (linux.files.iter())
        .map(|(p, _)| p.to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, ["notes.desktop", "notes.png", "notes.xml"]);
    assert!(bundle(&opener(), System::Windows).unwrap().files.is_empty());
}

#[test]
fn the_info_plist_names_the_links_and_files() {
    let plist = info_plist(&opener());
    let urls = "\t<key>CFBundleURLTypes</key>
\t<array>
\t\t<dict>
\t\t\t<key>CFBundleURLName</key>
\t\t\t<string>com.example.notes</string>
\t\t\t<key>CFBundleURLSchemes</key>
\t\t\t<array>
\t\t\t\t<string>notes</string>
\t\t\t</array>
\t\t</dict>
\t</array>
";
    let documents = "\t<key>CFBundleDocumentTypes</key>
\t<array>
\t\t<dict>
\t\t\t<key>CFBundleTypeExtensions</key>
\t\t\t<array>
\t\t\t\t<string>note</string>
\t\t\t</array>
\t\t\t<key>CFBundleTypeName</key>
\t\t\t<string>Notes document</string>
\t\t\t<key>CFBundleTypeRole</key>
\t\t\t<string>Editor</string>
\t\t</dict>
\t</array>
";
    assert!(plist.contains(urls), "{plist}");
    assert!(plist.contains(documents), "{plist}");
    // The top keys stay in order, as macOS writes them.
    let at = |key: &str| plist.find(&format!("<key>{key}</key>")).unwrap();
    let order = [
        "CFBundleDisplayName",
        "CFBundleDocumentTypes",
        "CFBundleExecutable",
        "CFBundleShortVersionString",
        "CFBundleURLTypes",
        "CFBundleVersion",
        "NSHighResolutionCapable",
    ];
    for pair in order.windows(2) {
        assert!(at(pair[0]) < at(pair[1]), "{pair:?}\n{plist}");
    }
}
