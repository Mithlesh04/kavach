// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The fonts the system draws its own text in, for `font.system_ui()`
//! and `font.fixed_width()` (spec 14.31.2): machine facts 9 and 10
//! (`machine.rs`). It only reads them.
//!
//! Windows gives the font of its message boxes (`desktop_windows.rs`);
//! Linux the font of GTK's `gtk-font-name`; elsewhere, and where Linux
//! doesn't say, GTK's own default, `Sans` at 10 points. Windows has no
//! fixed-width setting, and Linux's isn't read yet: it is `Consolas` or
//! `Monospace`, at the interface font's size. How the systems' values
//! are read is here, apart from the calls, so it is tested on every
//! system.

/// The words a Pango font name may hold between its family and its size,
/// in lower case: its style, weight and stretch.
const STYLES: [&str; 23] = [
    "normal",
    "roman",
    "italic",
    "oblique",
    "regular",
    "thin",
    "light",
    "book",
    "medium",
    "bold",
    "heavy",
    "black",
    "semi-bold",
    "semibold",
    "demi-bold",
    "extra-bold",
    "ultra-bold",
    "extra-light",
    "ultra-light",
    "condensed",
    "semi-condensed",
    "expanded",
    "small-caps",
];

/// The interface font (`fixed` false) or the fixed-width one, as facts
/// 9 and 10 give it: the family, a line break, and the size in points.
pub fn text(fixed: bool) -> String {
    let (family, size) = interface();
    let family = match fixed {
        false => family,
        true if cfg!(windows) => "Consolas".to_string(),
        true => "Monospace".to_string(),
    };
    format!("{family}\n{size:?}")
}

/// The interface font's family and size in points.
fn interface() -> (String, f64) {
    #[cfg(windows)]
    let found = crate::desktop::system::message_font()
        .and_then(|(height, face)| windows_font(height, &face));
    #[cfg(target_os = "linux")]
    let found = gtk_font(&crate::desktop::gtk_ini());
    #[cfg(not(any(windows, target_os = "linux")))]
    let found = None;
    let (family, size) = if cfg!(windows) {
        ("Segoe UI", 9.0)
    } else {
        ("Sans", 10.0)
    };
    found.unwrap_or_else(|| (family.to_string(), size))
}

/// The family and size in points of a Windows `LOGFONTW` read at 96 dots
/// per inch: its face name, up to its first 0, and its height in pixels,
/// of the letters (negative) or of their cell (positive), 3/4 of a point
/// each. `None` without a name or a height.
pub fn windows_font(height: i32, face: &[u16]) -> Option<(String, f64)> {
    let end = face.iter().position(|c| *c == 0).unwrap_or(face.len());
    let family = String::from_utf16_lossy(&face[..end]).trim().to_string();
    let size = f64::from(height.unsigned_abs()) * 0.75;
    (!family.is_empty() && size > 0.0).then_some((family, size))
}

/// The font of `gtk-font-name` in the text of a GTK `settings.ini`.
pub fn gtk_font(ini: &str) -> Option<(String, f64)> {
    let (_, name) = crate::desktop::settings(ini).find(|(key, _)| *key == "gtk-font-name")?;
    pango_font(name)
}

/// The family and size in points of a Pango font name (`Cantarell 11`,
/// `Noto Sans, Bold 10`, `Ubuntu 14px`): its first family, without the
/// style words after it, and the size at its end, a size in pixels made
/// points. `None` without both.
pub fn pango_font(name: &str) -> Option<(String, f64)> {
    let name = name.trim().trim_matches('"');
    let (rest, last) = name.rsplit_once(char::is_whitespace)?;
    let size = match last.strip_suffix("px") {
        Some(px) => px.parse::<f64>().ok()? * 0.75,
        None => last.parse::<f64>().ok()?,
    };
    let mut words: Vec<&str> = rest.split_whitespace().collect();
    while (words.last()).is_some_and(|w| STYLES.contains(&w.to_ascii_lowercase().as_str())) {
        words.pop();
    }
    let families = words.join(" ");
    let family = families.split(',').map(str::trim).find(|f| !f.is_empty())?;
    (size > 0.0 && size.is_finite()).then(|| (family.to_string(), size))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_fonts_are_read_in_points() {
        let face = |name: &str| {
            let mut out = [0u16; 32];
            for (slot, c) in out.iter_mut().zip(name.encode_utf16()) {
                *slot = c;
            }
            out
        };
        let segoe = Some(("Segoe UI".to_string(), 9.0));
        assert_eq!(windows_font(-12, &face("Segoe UI")), segoe);
        assert_eq!(windows_font(12, &face("Segoe UI")), segoe);
        let larger = Some(("Segoe UI".to_string(), 11.25));
        assert_eq!(windows_font(-15, &face("Segoe UI")), larger);
        assert_eq!(windows_font(0, &face("Segoe UI")), None);
        assert_eq!(windows_font(-12, &face("")), None);
        // A name filling all 32 places has no 0 after it.
        let long = "A".repeat(32);
        assert_eq!(windows_font(-16, &face(&long)), Some((long, 12.0)));
    }

    #[test]
    fn pango_font_names_give_a_family_and_points() {
        let table = [
            ("Cantarell 11", Some(("Cantarell", 11.0))),
            ("Ubuntu Sans 10.5", Some(("Ubuntu Sans", 10.5))),
            ("Noto Sans, Bold 10", Some(("Noto Sans", 10.0))),
            ("DejaVu Sans Bold Italic 12", Some(("DejaVu Sans", 12.0))),
            ("Inter,Cantarell 11", Some(("Inter", 11.0))),
            ("\"Sans 9\"", Some(("Sans", 9.0))),
            ("Ubuntu 16px", Some(("Ubuntu", 12.0))),
            // No size, or nothing but a size or a style.
            ("Cantarell", None),
            ("11", None),
            ("Bold 11", None),
            ("Sans 0", None),
            ("", None),
        ];
        for (name, want) in table {
            let want = want.map(|(f, s)| (f.to_string(), s));
            assert_eq!(pango_font(name), want, "{name:?}");
        }
    }

    #[test]
    fn gtk_settings_say_the_interface_font() {
        let ini = "[Settings]\ngtk-theme-name=Adwaita\ngtk-font-name = Cantarell 11\n";
        assert_eq!(gtk_font(ini), Some(("Cantarell".to_string(), 11.0)));
        assert_eq!(gtk_font("[Settings]\ngtk-theme-name=Adwaita\n"), None);
        assert_eq!(gtk_font("[Other]\ngtk-font-name=Cantarell 11\n"), None);
    }

    /// The machine's own fonts, checked only for their form: never
    /// printed (spec 14.31.2).
    #[test]
    fn the_machine_s_fonts_have_a_family_and_a_size() {
        for fixed in [false, true] {
            let text = text(fixed);
            let (family, size) = text.split_once('\n').expect("two lines");
            assert!(!family.trim().is_empty());
            let size: f64 = size.parse().expect("a number");
            assert!(size > 0.0 && size < 1000.0);
        }
    }
}
