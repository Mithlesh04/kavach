// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What a person might do to a fake window, generated from the case
//! (spec 11.5): its events, and the case's gamepads. The same seed gives
//! the same again, when a case is shrunk or replayed.

use super::*;

impl Windows {
    /// A number from 0 to `n - 1`, the next of the case's.
    pub(super) fn pick(&mut self, n: u64) -> u64 {
        // splitmix64: the same seed gives the same numbers.
        self.rng = self.rng.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.rng;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        (z ^ (z >> 31)) % n.max(1)
    }

    pub(super) fn pick_of<T: Copy>(&mut self, items: &[T]) -> T {
        items[self.pick(items.len() as u64) as usize]
    }

    /// One generated event for window `n`, as a person might cause.
    pub(super) fn generate(&mut self, n: i64) -> Raw {
        let (size, resizable, listening) = {
            let w = &self.windows[&n];
            (w.size, w.resizable, w.listening)
        };
        let mut kinds = vec![FOCUSED, REDRAW, MOVED, DROPPED, PREFERENCES_CHANGED];
        if resizable {
            kinds.push(RESIZED);
        }
        if listening {
            kinds.extend([KEY, KEY, TEXT, MOUSE_MOVED, BUTTON, WHEEL, MOTION, TOUCH]);
            kinds.extend([ENTERED, LEFT, PAD_BUTTON]);
        }
        let mods = self.pick(16) as f64;
        let bit = |me: &mut Self| me.pick(2) as f64;
        match self.pick_of(&kinds) {
            RESIZED => {
                let w = self.pick_of(&[1, 320, 800, 1920, 3840]);
                let h = self.pick_of(&[1, 240, 600, 1080, 2160]);
                let (w, h) = self.windows[&n].fit((w, h));
                Raw::new(RESIZED, w as f64, h as f64, [0.0, 0.0], "")
            }
            FOCUSED => Raw::new(FOCUSED, bit(self), 0.0, [0.0, 0.0], ""),
            MOVED => {
                let x = self.pick_of(&[-1920.0, 0.0, 100.0, 2560.0]);
                let y = self.pick_of(&[0.0, 40.0, 1080.0]);
                Raw::new(MOVED, x, y, [0.0, 0.0], "")
            }
            DROPPED => {
                let path = self.pick_of(&["notes.txt", "/fake/drop/picture.png", "नमस्ते.txt"]);
                Raw::new(DROPPED, 0.0, 0.0, [0.0, 0.0], path)
            }
            KEY => {
                let keys = [
                    "KeyW\tw",
                    "KeyZ\tz",
                    "Escape\tEscape",
                    "Enter\tEnter",
                    "Space\t ",
                    "ArrowLeft\tArrowLeft",
                    "Backspace\tBackspace",
                ];
                let key = self.pick_of(&keys);
                let down = bit(self);
                let repeat = down * bit(self);
                Raw::new(KEY, down, repeat, [mods, 0.0], key)
            }
            TEXT => {
                let text = self.pick_of(&["a", "Z", " ", "नमस्ते", "😀"]);
                Raw::new(TEXT, 0.0, 0.0, [0.0, 0.0], text)
            }
            MOUSE_MOVED | TOUCH => {
                let x = self.pick(size.0.max(1) as u64) as f64 + 0.5;
                let y = self.pick(size.1.max(1) as u64) as f64 + 0.5;
                if self.pick(2) == 0 {
                    return Raw::new(MOUSE_MOVED, x, y, [mods, 0.0], "");
                }
                let phase = self.pick_of(&["Began", "Moved", "Ended", "Cancelled"]);
                Raw::new(TOUCH, x, y, [0.0, 0.0], &format!("{phase} 1 0.5"))
            }
            BUTTON => {
                let button = self.pick(5) as f64;
                let clicks = 1.0 + self.pick(3) as f64;
                Raw::new(BUTTON, button, bit(self), [clicks, mods], "")
            }
            WHEEL => {
                let y = self.pick_of(&[-3.0, -1.0, 1.0, 3.0, 12.5]);
                Raw::new(WHEEL, 0.0, y, [bit(self), mods], "Moved")
            }
            MOTION => {
                let dx = self.pick_of(&[-5.0, 0.0, 5.0, 100.0]);
                Raw::new(MOTION, dx, -dx, [0.0, 0.0], "")
            }
            PAD_BUTTON => {
                let button = self.pick_of(&["South", "Start", "DPadUp"]);
                Raw::new(PAD_BUTTON, 0.0, bit(self), [0.0, 0.0], button)
            }
            PREFERENCES_CHANGED => {
                self.preferences = Some(self.chosen_preferences());
                Raw::of(PREFERENCES_CHANGED)
            }
            kind => Raw::of(kind),
        }
    }

    /// The case's desktop preferences, as eleven numbers (spec 11.5):
    /// the same at every look, until a generated `PreferencesChanged`.
    pub(crate) fn preferences(&mut self) -> [f64; 11] {
        if let Some(p) = self.preferences {
            return p;
        }
        let p = self.chosen_preferences();
        self.preferences = Some(p);
        p
    }

    /// Preferences chosen from the case: either theme, one of four
    /// accents, each flag, a text scale from 1 to 2, a caret that blinks
    /// or not, a wheel step of a page or some lines, and a double click.
    fn chosen_preferences(&mut self) -> [f64; 11] {
        let accents = [
            [0.0, 120.0 / 255.0, 212.0 / 255.0],
            [0.91, 0.07, 0.14],
            [0.0, 0.6, 0.32],
            [1.0, 1.0, 1.0],
        ];
        let [r, g, b] = self.pick_of(&accents);
        let (dark, contrast, still) = (self.pick(2), self.pick(2), self.pick(2));
        let scale = self.pick_of(&[1.0, 1.25, 1.5, 2.0]);
        let [dark, contrast, still] = [dark, contrast, still].map(|v| v as f64);
        let caret = self.pick_of(&[0.0, 530.0, 600.0]);
        let wheel = self.pick_of(&[0.0, 1.0, 3.0, 5.0]);
        let click_ms = self.pick_of(&[200.0, 500.0, 900.0]);
        let click_distance = self.pick_of(&[1.0, 4.0, 10.0]);
        [
            dark,
            r,
            g,
            b,
            contrast,
            still,
            scale,
            caret,
            wheel,
            click_ms,
            click_distance,
        ]
    }

    /// The case's gamepads: none, or one with generated state; the same
    /// at every look.
    pub(crate) fn pads(&mut self) -> (Vec<f64>, Vec<String>) {
        if let Some(p) = &self.pads {
            return p.clone();
        }
        let mut numbers = Vec::new();
        let mut names = Vec::new();
        if self.pick(2) == 1 {
            let stick = [-1.0, -0.5, 0.0, 0.5, 1.0];
            let buttons = self.pick(1 << 17) as f64;
            numbers.extend([0.0, buttons]);
            for _ in 0..4 {
                numbers.push(self.pick_of(&stick));
            }
            for _ in 0..2 {
                numbers.push(self.pick_of(&[0.0, 0.5, 1.0]));
            }
            let gyro = self.pick(2) as f64;
            numbers.push(gyro);
            for _ in 0..3 {
                numbers.push(gyro * self.pick_of(&stick));
            }
            names.push("Fake pad".to_string());
        }
        self.pads = Some((numbers, names));
        self.pads.clone().unwrap_or_default()
    }
}
