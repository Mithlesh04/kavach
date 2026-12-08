// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The desktop's preferences for `window.preferences()` (spec 14.22.4,
//! decision 0155): dark or light, the accent colour, high contrast,
//! reduced motion, the text scale, the caret's blink, the wheel's step
//! and the double click; and the system's own fonts for `font.system_ui()`
//! and `font.fixed_width()` (spec 14.31.2). It only reads them, and never
//! writes a setting: each system call here asks.
//!
//! Windows reads the registry, `SystemParametersInfoW` and a few more
//! calls (`desktop_windows.rs`); Linux reads the desktop portal over
//! D-Bus (`portal.rs`), then GTK's settings; elsewhere,
//! and where a system doesn't say, a value is its default. How the
//! systems' values are read into numbers is here, apart from the calls,
//! so it is tested on every system.

#[cfg(windows)]
#[path = "desktop_windows.rs"]
pub(crate) mod system;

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
    /// How long the caret stays shown, then hidden, in milliseconds: half
    /// of one blink; 0 when it doesn't blink.
    pub caret_blink_ms: u32,
    /// How many lines a notch of the wheel scrolls; 0 for a page.
    pub wheel_lines: u32,
    /// The most milliseconds between the presses of a double click.
    pub double_click_ms: u32,
    /// The most pixels, across and down apart, between them.
    pub double_click_distance: u32,
}

/// Windows' default accent, `#0078D4`.
pub const DEFAULT_ACCENT: [f64; 3] = [0.0, 120.0 / 255.0, 212.0 / 255.0];

impl Default for Preferences {
    fn default() -> Preferences {
        Preferences {
            dark: false,
            accent: DEFAULT_ACCENT,
            high_contrast: false,
            reduced_motion: false,
            text_scale: 1.0,
            caret_blink_ms: 530,
            wheel_lines: 3,
            double_click_ms: 500,
            double_click_distance: 4,
        }
    }
}

impl Preferences {
    /// The numbers `std.window` reads, in order: 1 for dark, the accent's
    /// three parts, 1 for high contrast, 1 for reduced motion, the text
    /// scale, the caret's blink, the wheel's step, and the double click's
    /// time and distance.
    pub fn numbers(&self) -> [f64; 11] {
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
            f64::from(self.caret_blink_ms),
            f64::from(self.wheel_lines),
            f64::from(self.double_click_ms),
            f64::from(self.double_click_distance),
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

/// The text of the first `settings.ini` of GTK 4 and 3 that is there;
/// `""` with none.
#[cfg(target_os = "linux")]
pub(crate) fn gtk_ini() -> String {
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| std::path::Path::new(&h).join(".config")));
    (config.iter())
        .flat_map(|c| ["gtk-4.0", "gtk-3.0"].map(|v| c.join(v).join("settings.ini")))
        .find_map(|p| std::fs::read_to_string(p).ok())
        .unwrap_or_default()
}

/// The desktop portal's settings (`portal.rs`), then GTK's: the
/// `GTK_THEME` variable, then its `settings.ini`.
#[cfg(target_os = "linux")]
fn linux() -> Preferences {
    let ini = gtk_ini();
    let theme = std::env::var("GTK_THEME").ok();
    let (dark, still) = gtk(theme.as_deref(), &ini);
    let [
        caret_blink_ms,
        wheel_lines,
        double_click_ms,
        double_click_distance,
    ] = gtk_input(&ini);
    let gtk = Preferences {
        dark: dark.unwrap_or(false),
        reduced_motion: still.unwrap_or(false),
        caret_blink_ms,
        wheel_lines,
        double_click_ms,
        double_click_distance,
        ..Preferences::default()
    };
    crate::portal::read().over(gtk)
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

/// The caret's blink, the wheel's step and the double click's time and
/// distance from Windows' calls (`desktop_windows.rs`): `blink` from
/// `GetCaretBlinkTime` (0 where it failed, `u32::MAX` when the caret
/// doesn't blink), `lines` from `SPI_GETWHEELSCROLLLINES` (`None` where
/// it failed, `u32::MAX` for a page), `click_ms` from
/// `GetDoubleClickTime`, and `click_width` from `SM_CXDOUBLECLK` (0 where
/// it failed): the rectangle is centred on the first press, so the
/// distance is half its width, rounded up.
pub fn windows_input(blink: u32, lines: Option<u32>, click_ms: u32, click_width: i32) -> [u32; 4] {
    let d = Preferences::default();
    let blink = match blink {
        0 => d.caret_blink_ms,
        u32::MAX => 0,
        ms => ms,
    };
    let lines = match lines {
        None => d.wheel_lines,
        Some(u32::MAX) => 0,
        Some(n) => n,
    };
    let click_ms = match click_ms {
        0 => d.double_click_ms,
        ms => ms,
    };
    let distance = match u32::try_from(click_width) {
        Ok(w) if w > 0 => w.div_ceil(2),
        _ => d.double_click_distance,
    };
    [blink, lines, click_ms, distance]
}

/// Whether a GTK setting's value is on.
fn truth(v: &str) -> bool {
    matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "true")
}

/// The `key = value` lines of a GTK `settings.ini`'s `[Settings]` group,
/// each part trimmed.
pub(crate) fn settings(ini: &str) -> impl Iterator<Item = (&str, &str)> {
    let mut in_settings = false;
    ini.lines().map(str::trim).filter_map(move |line| {
        if line.starts_with('[') {
            in_settings = line.eq_ignore_ascii_case("[settings]");
            return None;
        }
        let (key, value) = line.split_once('=').filter(|_| in_settings)?;
        Some((key.trim(), value.trim()))
    })
}

/// The caret's blink, the wheel's step and the double click's time and
/// distance from the text of a GTK `settings.ini`: `gtk-cursor-blink`
/// off gives 0, else half of `gtk-cursor-blink-time` (a whole blink);
/// `gtk-double-click-time` and `gtk-double-click-distance`. GTK has no
/// wheel step; each value it doesn't give is the default.
pub fn gtk_input(ini: &str) -> [u32; 4] {
    let d = Preferences::default();
    let mut out = [
        d.caret_blink_ms,
        d.wheel_lines,
        d.double_click_ms,
        d.double_click_distance,
    ];
    let mut blinks = true;
    for (key, value) in settings(ini) {
        let n = value.parse::<u32>().ok().filter(|n| *n > 0);
        match (key, n) {
            ("gtk-cursor-blink", _) => blinks = truth(value),
            ("gtk-cursor-blink-time", Some(n)) => out[0] = (n / 2).max(1),
            ("gtk-double-click-time", Some(n)) => out[2] = n,
            ("gtk-double-click-distance", Some(n)) => out[3] = n,
            _ => {}
        }
    }
    if !blinks {
        out[0] = 0;
    }
    out
}

/// Whether a dark theme is chosen, and whether animations are off, from
/// `GTK_THEME` (as `Adwaita:dark`) and the text of a GTK `settings.ini`;
/// `None` where neither says.
pub fn gtk(theme: Option<&str>, ini: &str) -> (Option<bool>, Option<bool>) {
    let dark_name = |name: &str| {
        let name = name.trim().to_ascii_lowercase();
        name.ends_with(":dark") || name.ends_with("-dark") || name.ends_with("_dark")
    };
    let mut dark = theme.filter(|t| !t.trim().is_empty()).map(dark_name);
    let mut still = None;
    for (key, value) in settings(ini) {
        match key {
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
    fn windows_input_settings_are_read_with_their_defaults() {
        let table = [
            ((530, Some(3), 500, 4), [530, 3, 500, 2]),
            ((400, Some(5), 700, 7), [400, 5, 700, 4]),
            // No blinking, a page at a time.
            ((u32::MAX, Some(u32::MAX), 500, 4), [0, 0, 500, 2]),
            // Calls that failed give the defaults.
            ((0, None, 0, 0), [530, 3, 500, 4]),
            ((530, Some(1), 500, -1), [530, 1, 500, 4]),
        ];
        for ((blink, lines, click_ms, width), want) in table {
            assert_eq!(windows_input(blink, lines, click_ms, width), want);
        }
    }

    #[test]
    fn gtk_settings_say_the_caret_and_the_double_click() {
        let table = [
            ("", [530, 3, 500, 4]),
            (
                "[Settings]\ngtk-double-click-time=400\ngtk-double-click-distance=5\n",
                [530, 3, 400, 5],
            ),
            // GTK's blink time is a whole blink: half of it is shown.
            ("[Settings]\ngtk-cursor-blink-time=1200\n", [600, 3, 500, 4]),
            ("[Settings]\ngtk-cursor-blink = false\n", [0, 3, 500, 4]),
            (
                "[Settings]\ngtk-cursor-blink=true\ngtk-cursor-blink-time=1000\n",
                [500, 3, 500, 4],
            ),
            // Values that aren't numbers above 0 are left out.
            (
                "[Settings]\ngtk-double-click-time=soon\ngtk-double-click-distance=0\n",
                [530, 3, 500, 4],
            ),
            // Only the `[Settings]` group counts.
            ("[Other]\ngtk-double-click-time=900\n", [530, 3, 500, 4]),
        ];
        for (ini, want) in table {
            assert_eq!(gtk_input(ini), want, "{ini:?}");
        }
    }

    #[test]
    fn preferences_are_numbered_as_std_window_reads_them() {
        let p = Preferences {
            dark: true,
            accent: [0.25, 0.5, 0.75],
            high_contrast: false,
            reduced_motion: true,
            text_scale: 1.5,
            caret_blink_ms: 0,
            wheel_lines: 5,
            double_click_ms: 400,
            double_click_distance: 2,
        };
        let want = [1.0, 0.25, 0.5, 0.75, 0.0, 1.0, 1.5, 0.0, 5.0, 400.0, 2.0];
        assert_eq!(p.numbers(), want);
        let d = Preferences::default().numbers();
        let want = [
            0.0,
            0.0,
            120.0 / 255.0,
            212.0 / 255.0,
            0.0,
            0.0,
            1.0,
            530.0,
            3.0,
            500.0,
            4.0,
        ];
        assert_eq!(d, want);
    }

    /// The machine's own values, checked only for their range: never
    /// printed (spec 14.22.4).
    #[test]
    fn the_machine_s_preferences_are_in_range() {
        let p = read();
        assert!(p.accent.iter().all(|c| (0.0..=1.0).contains(c)));
        assert!(p.text_scale >= 1.0 && p.text_scale <= 2.25);
        assert!(p.double_click_ms > 0 && p.double_click_distance > 0);
        assert!(p.caret_blink_ms < 60_000 && p.double_click_ms <= 60_000);
    }
}
