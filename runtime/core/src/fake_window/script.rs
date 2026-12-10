// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What a `test` block scripts for its fake window (spec 11.8): its
//! events frame by frame, and the gamepads they move. `kavach test` hands
//! a native test its script as text (spec 11.2), as the interpreter made
//! it from the test's `with`.

use super::*;
use crate::input::BUTTONS;

/// A `test` block's script: the events of each frame, which its first
/// window gets one frame at each `events()` or `poll()`, and the clicks
/// of its first tray icon, by number (spec 14.30).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Script {
    pub frames: Vec<Vec<Raw>>,
    pub tray: Vec<i64>,
}

impl Script {
    /// The script as lines of text: `frame` starts a frame, `event` gives
    /// an event's five numbers and its text, `tray` a click.
    pub fn to_text(&self) -> String {
        let mut out = String::new();
        for frame in &self.frames {
            out.push_str("frame\n");
            for e in frame {
                out.push_str("event");
                for n in e.numbers {
                    out.push_str(&format!(" {n}"));
                }
                let text = e.text.replace('\\', "\\\\").replace('\n', "\\n");
                out.push_str(&format!(" {}\n", text.replace('\r', "\\r")));
            }
        }
        for click in &self.tray {
            out.push_str(&format!("tray {click}\n"));
        }
        out
    }

    /// The script `to_text` wrote.
    pub fn from_text(text: &str) -> Script {
        let mut script = Script::default();
        for line in text.lines() {
            let mut parts = line.splitn(7, ' ');
            match parts.next() {
                Some("frame") => script.frames.push(Vec::new()),
                Some("tray") => {
                    let click = parts.next().and_then(|c| c.parse::<i64>().ok());
                    script.tray.extend(click);
                }
                Some("event") => {
                    let mut numbers = [0.0; 5];
                    for n in &mut numbers {
                        *n = parts.next().and_then(|v| v.parse().ok()).unwrap_or(0.0);
                    }
                    let text = unescape(parts.next().unwrap_or(""));
                    if let Some(frame) = script.frames.last_mut() {
                        frame.push(Raw { numbers, text });
                    }
                }
                _ => {}
            }
        }
        script
    }
}

/// `text` with `\\`, `\n` and `\r` read back.
fn unescape(text: &str) -> String {
    let mut out = String::new();
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        match (c, c == '\\') {
            (_, true) => match chars.next() {
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some(other) => out.push(other),
                None => out.push('\\'),
            },
            _ => out.push(c),
        }
    }
    out
}

impl Windows {
    /// The script's next frame for a window that is `listening` or not,
    /// into `out`. Input before `listen_input()` is lost, as on a system,
    /// and a frame that held only lost input gives way to the next. Every
    /// pad event moves the pads `input.pads()` reads, lost or not: the
    /// pad moved whether or not a window listened.
    pub(super) fn next_frame(&mut self, listening: bool, out: &mut Vec<Raw>) {
        while let Some(frame) = self.script.as_mut().and_then(VecDeque::pop_front) {
            let lost_all = !frame.is_empty() && !listening && frame.iter().all(Raw::is_input);
            for e in frame {
                self.follow_pad(&e);
                if listening || !e.is_input() {
                    out.push(e);
                }
            }
            if !lost_all {
                return;
            }
        }
    }

    /// What pad event `e` does to the pads, as a system's pads follow
    /// what happens to them (spec 14.26): a pad connects or goes, a
    /// button goes down or up, a stick or trigger moves. A button or axis
    /// of a pad not connected connects it, with no name.
    fn follow_pad(&mut self, e: &Raw) {
        let kind = e.kind();
        if !(PAD_CONNECTED..=PAD_AXIS).contains(&kind) {
            return;
        }
        let (numbers, names) = self.pads.get_or_insert_with(Default::default);
        let id = e.numbers[1];
        let at = (0..names.len()).find(|k| numbers[k * 12] == id);
        let at = match (kind, at) {
            (PAD_GONE, Some(k)) => {
                numbers.drain(k * 12..k * 12 + 12).for_each(drop);
                names.remove(k);
                return;
            }
            (PAD_GONE, None) => return,
            (_, Some(k)) => k,
            (_, None) => {
                // In the order of their numbers, as a system gives them.
                let k = (0..names.len())
                    .find(|k| numbers[k * 12] > id)
                    .unwrap_or(names.len());
                let mut pad = [0.0; 12];
                pad[0] = id;
                numbers.splice(k * 12..k * 12, pad).for_each(drop);
                names.insert(k, String::new());
                k
            }
        };
        let pad = &mut numbers[at * 12..at * 12 + 12];
        let v = e.numbers[2];
        match kind {
            PAD_CONNECTED => names[at] = e.text.clone(),
            PAD_BUTTON => {
                if let Some(k) = BUTTONS.iter().position(|b| *b == e.text) {
                    let bits = pad[1] as u32;
                    let bits = if v > 0.0 {
                        bits | (1 << k)
                    } else {
                        bits & !(1 << k)
                    };
                    pad[1] = f64::from(bits);
                }
            }
            _ => {
                let v = v.clamp(-1.0, 1.0);
                match e.text.as_str() {
                    "LeftX" => pad[2] = v,
                    "LeftY" => pad[3] = v,
                    "RightX" => pad[4] = v,
                    "RightY" => pad[5] = v,
                    "LeftTrigger" => pad[6] = v.max(0.0),
                    "RightTrigger" => pad[7] = v.max(0.0),
                    _ => {}
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn open(w: &mut Windows) -> i64 {
        w.open(&[640, 480, 1, 0, 0, 0, 0, 0, 0, 0])
    }

    #[test]
    fn a_frame_comes_whole_and_one_of_lost_input_gives_way() {
        let moved = |x: f64| Raw::new(MOUSE_MOVED, x, 1.0, [0.0, 0.0], "");
        let frames = vec![
            vec![moved(1.0)],
            vec![Raw::of(REDRAW), moved(2.0)],
            vec![moved(3.0), moved(4.0)],
            vec![],
            vec![Raw::of(CLOSED)],
        ];
        let mut w = Windows::scripted(frames);
        let n = open(&mut w);
        // The first frame, all lost input, gives way to the second.
        assert_eq!(w.events(n, true), vec![Raw::of(REDRAW)]);
        w.listen(n);
        assert_eq!(w.events(n, true), vec![moved(3.0), moved(4.0)]);
        assert!(w.events(n, false).is_empty(), "an empty frame");
        assert_eq!(w.events(n, true), vec![Raw::of(CLOSED)]);
        assert!(w.events(n, true).is_empty(), "after the last");
    }

    #[test]
    fn pads_follow_the_pad_events_lost_or_not() {
        let pad = |kind, id: f64, v: f64, text: &str| Raw::new(kind, id, v, [0.0, 0.0], text);
        let frames = vec![
            vec![pad(PAD_CONNECTED, 3.0, 0.0, "Pad three")],
            vec![
                pad(PAD_BUTTON, 3.0, 1.0, "South"),
                pad(PAD_AXIS, 3.0, 0.5, "LeftX"),
                pad(PAD_AXIS, 3.0, -2.0, "RightY"),
                pad(PAD_AXIS, 3.0, -1.0, "LeftTrigger"),
                pad(PAD_BUTTON, 1.0, 1.0, "DPadUp"),
                Raw::of(REDRAW),
            ],
            vec![
                pad(PAD_BUTTON, 3.0, 0.0, "South"),
                pad(PAD_GONE, 1.0, 0.0, ""),
            ],
        ];
        let mut w = Windows::scripted(frames);
        let n = open(&mut w);
        assert_eq!(w.pads(), (Vec::new(), Vec::new()), "none yet");
        // Not listening: the pad events are lost, but the pads move.
        assert_eq!(w.events(n, true), vec![Raw::of(REDRAW)]);
        let (numbers, names) = w.pads();
        assert_eq!(names, vec!["".to_string(), "Pad three".to_string()]);
        let up = f64::from(1u32 << 13);
        assert_eq!(numbers[..2], [1.0, up]);
        assert_eq!(numbers[12..20], [3.0, 1.0, 0.5, 0.0, 0.0, -1.0, 0.0, 0.0]);
        assert!(w.events(n, true).is_empty());
        assert_eq!(w.pads().1, vec!["Pad three".to_string()]);
        assert_eq!(w.pads().0[1], 0.0, "South is up");
    }

    #[test]
    fn a_script_reads_back_from_its_text() {
        let script = Script {
            frames: vec![
                vec![
                    Raw::new(KEY, 1.0, 0.0, [8.0, 0.0], "KeyA\ta"),
                    Raw::new(TEXT, 0.0, 0.0, [0.0, 0.0], "a \\ b\nc\r"),
                ],
                vec![],
                vec![Raw::new(WHEEL, -0.25, 1e300, [1.0, 2.0], "")],
            ],
            tray: vec![1, 3],
        };
        assert_eq!(Script::from_text(&script.to_text()), script);
        assert_eq!(Script::from_text(""), Script::default());
    }
}
