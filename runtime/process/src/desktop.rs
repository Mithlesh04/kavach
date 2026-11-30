// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The desktop's preferences for `window.preferences()` (spec 14.22.4,
//! decision 0155): dark or light, the accent colour, high contrast,
//! reduced motion and the text scale. It only reads them, and never
//! writes a setting: each system call here asks.
//!
//! Windows reads the registry and `SystemParametersInfoW`
//! (`desktop_windows.rs`); Linux reads GTK's settings; elsewhere, and
//! where a system doesn't say, a value is its default. How the systems'
//! values are read into numbers is here, apart from the calls, so it is
//! tested on every system.

#[cfg(windows)]
#[path = "desktop_windows.rs"]
mod system;

/// What the person chose for their desktop.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Preferences {
    pub dark: bool,
    /// Red, green and blue, each from 0 to 1.
    pub accent: [f64; 3],
    pub high_contrast: bool,
    pub reduced_motion: bool,
    /// How much larger than usual to draw text: 1 or more.
    pub text_scale: f64,
}

/// Windows' default accent, `#0078D4`.
pub const DEFAULT_ACCENT: [f64; 3] = [0.0, 0.47, 0.84];

impl Default for Preferences {
    fn default() -> Preferences {
        Preferences {
            dark: false,
            accent: DEFAULT_ACCENT,
            high_contrast: false,
            reduced_motion: false,
            text_scale: 1.0,
        }
    }
}

impl Preferences {
    /// The numbers `std.window` reads, in order: 1 for dark, the accent's
    /// three parts, 1 for high contrast, 1 for reduced motion, and the
    /// text scale.
    pub fn numbers(&self) -> [f64; 7] {
        let flag = |on: bool| if on { 1.0 } else { 0.0 };
        let [r, g, b] = self.accent;
        [
            flag(self.dark),
            r,
            g,
            b,
            flag(self.high_contrast),
            flag(self.reduced_motion),
            self.text_scale,
        ]
    }
}

/// The desktop's preferences now.
pub fn read() -> Preferences {
    #[cfg(windows)]
    {
        system::read()
    }
    #[cfg(target_os = "linux")]
    {
        linux()
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        Preferences::default()
    }
}

/// GTK's settings: the `GTK_THEME` variable, then the first
/// `settings.ini` of GTK 4 and 3 that is there.
#[cfg(target_os = "linux")]
fn linux() -> Preferences {
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| std::path::Path::new(&h).join(".config")));
    let ini = (config.iter())
        .flat_map(|c| ["gtk-4.0", "gtk-3.0"].map(|v| c.join(v).join("settings.ini")))
        .find_map(|p| std::fs::read_to_string(p).ok())
        .unwrap_or_default();
    let theme = std::env::var("GTK_THEME").ok();
    let (dark, still) = gtk(theme.as_deref(), &ini);
    Preferences {
        dark: dark.unwrap_or(false),
        reduced_motion: still.unwrap_or(false),
        ..Preferences::default()
    }
}

/// Red, green and blue from a Windows colour stored as `0xAABBGGRR`,
/// as `AccentColorMenu` and `DWM\AccentColor` are.
pub fn from_abgr(value: u32) -> [f64; 3] {
    let part = |shift: u32| f64::from((value >> shift) & 0xFF) / 255.0;
    [part(0), part(8), part(16)]
}

/// The text scale from Windows' `TextScaleFactor`, in per cent: 100 to
/// 225, and 1 where it is missing or out of that range.
pub fn text_scale(percent: Option<u32>) -> f64 {
    match percent {
        Some(p @ 100..=225) => f64::from(p) / 100.0,
        _ => 1.0,
    }
}

/// Whether a dark theme is chosen, and whether animations are off, from
/// `GTK_THEME` (as `Adwaita:dark`) and the text of a GTK `settings.ini`;
/// `None` where neither says.
pub fn gtk(theme: Option<&str>, ini: &str) -> (Option<bool>, Option<bool>) {
    let truth = |v: &str| matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "true");
    let dark_name = |name: &str| {
        let name = name.trim().to_ascii_lowercase();
        name.ends_with(":dark") || name.ends_with("-dark") || name.ends_with("_dark")
    };
    let mut dark = theme.filter(|t| !t.trim().is_empty()).map(dark_name);
    let mut still = None;
    let mut in_settings = false;
    for line in ini.lines().map(str::trim) {
        if line.starts_with('[') {
            in_settings = line.eq_ignore_ascii_case("[settings]");
            continue;
        }
        let Some((key, value)) = line.split_once('=').filter(|_| in_settings) else {
            continue;
        };
        match key.trim() {
            "gtk-application-prefer-dark-theme" if truth(value) => dark = dark.or(Some(true)),
            "gtk-application-prefer-dark-theme" => dark = dark.or(Some(false)),
            "gtk-theme-name" if dark_name(value) => dark = dark.or(Some(true)),
            "gtk-enable-animations" => still = Some(!truth(value)),
            _ => {}
        }
    }
    (dark, still)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_colours_are_read_red_first() {
        // `#0078D4`, stored as `0xFFD47800`.
        let [r, g, b] = from_abgr(0xFFD4_7800);
        assert_eq!((r, g, b), (0.0, 120.0 / 255.0, 212.0 / 255.0));
        assert_eq!(from_abgr(0), [0.0, 0.0, 0.0]);
        assert_eq!(from_abgr(0x00FF_FFFF), [1.0, 1.0, 1.0]);
    }

    #[test]
    fn the_text_scale_is_one_or_more() {
        let table = [
            (None, 1.0),
            (Some(100), 1.0),
            (Some(150), 1.5),
            (Some(225), 2.25),
            (Some(99), 1.0),
            (Some(0), 1.0),
            (Some(226), 1.0),
            (Some(u32::MAX), 1.0),
        ];
        for (percent, want) in table {
            assert_eq!(text_scale(percent), want, "{percent:?}");
        }
    }

    /// Whether dark, and whether still, as `gtk` says them.
    type Said = (Option<bool>, Option<bool>);

    #[test]
    fn gtk_settings_say_dark_and_still() {
        let table: [(Option<&str>, &str, Said); 9] = [
            (None, "", (None, None)),
            (Some("Adwaita:dark"), "", (Some(true), None)),
            (Some("Adwaita"), "", (Some(false), None)),
            (Some(""), "", (None, None)),
            (
                None,
                "[Settings]\ngtk-application-prefer-dark-theme=1\n",
                (Some(true), None),
            ),
            (
                None,
                "[Settings]\ngtk-application-prefer-dark-theme = false\n",
                (Some(false), None),
            ),
            (
                None,
                "[Settings]\ngtk-theme-name=Arc-Dark\ngtk-enable-animations=0\n",
                (Some(true), Some(true)),
            ),
            (
                None,
                "[Settings]\ngtk-enable-animations=true\n",
                (None, Some(false)),
            ),
            // Only the `[Settings]` group counts.
            (
                None,
                "[Other]\ngtk-application-prefer-dark-theme=1\n",
                (None, None),
            ),
        ];
        for (theme, ini, want) in table {
            assert_eq!(gtk(theme, ini), want, "{theme:?} {ini:?}");
        }
        // The variable comes before the file.
        let ini = "[Settings]\ngtk-application-prefer-dark-theme=1\n";
        assert_eq!(gtk(Some("Adwaita:light"), ini).0, Some(false));
    }

    #[test]
    fn preferences_are_numbered_as_std_window_reads_them() {
        let p = Preferences {
            dark: true,
            accent: [0.25, 0.5, 0.75],
            high_contrast: false,
            reduced_motion: true,
            text_scale: 1.5,
        };
        assert_eq!(p.numbers(), [1.0, 0.25, 0.5, 0.75, 0.0, 1.0, 1.5]);
        let d = Preferences::default().numbers();
        assert_eq!(d, [0.0, 0.0, 0.47, 0.84, 0.0, 0.0, 1.0]);
    }

    /// The machine's own values, checked only for their range: never
    /// printed (spec 14.22.4).
    #[test]
    fn the_machine_s_preferences_are_in_range() {
        let p = read();
        assert!(p.accent.iter().all(|c| (0.0..=1.0).contains(c)));
        assert!(p.text_scale >= 1.0 && p.text_scale <= 2.25);
    }
}
