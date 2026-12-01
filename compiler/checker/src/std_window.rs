// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The signatures of `std.window`'s built-in functions (spec 14.22):
//! what `window.open` and the methods of `AppWindow`, written in Kavach,
//! are built on, by the window's number; `std.input`'s (spec 14.26),
//! under `input.pads()` and `pad.rumble`; and `std.audio`'s (14.27).

use crate::checker::Checker;
use crate::ty::{Prim, Ty};

type Signature = (Vec<(String, Ty, bool)>, Ty);

impl Checker<'_> {
    /// The parameters and result of `window.<name>`, or `None` when there
    /// is no such function.
    pub(crate) fn window_signature(&mut self, name: &str) -> Option<Signature> {
        let (int, string) = (Ty::Prim(Prim::Int), Ty::Prim(Prim::String));
        let (boolean, float) = (Ty::Prim(Prim::Bool), Ty::Prim(Prim::Float));
        let p = |n: &str, t: &Ty| (n.to_string(), t.clone(), false);
        let id = p("id", &int);
        let ints = Ty::List(Box::new(int.clone()));
        Some(match name {
            "open_id" => {
                let error = self.builtin_ty("WindowError");
                // The width, the height, and the other settings (14.22.3).
                (
                    vec![p("title", &string), p("settings", &ints)],
                    Ty::Result(Box::new(int), Box::new(error)),
                )
            }
            // A window setting changed: which, and its numbers (14.22.3).
            "set_id" => (vec![id, p("which", &int), p("values", &ints)], Ty::Unit),
            "info_id" => (vec![id, p("which", &int)], ints),
            // Six numbers a screen, and their names (14.22.3).
            "monitors_id" => (vec![], Ty::List(Box::new(float.clone()))),
            "monitor_names_id" => (vec![], Ty::List(Box::new(string.clone()))),
            // The desktop's preferences, seven numbers (14.22.4).
            "preferences_id" => (vec![], Ty::List(Box::new(float.clone()))),
            "events_id" => (vec![id, p("wait", &boolean)], Ty::List(Box::new(float))),
            "texts_id" => (vec![id], Ty::List(Box::new(string))),
            "size_id" => (vec![id], Ty::List(Box::new(int))),
            "scale_id" => (vec![id], float),
            "set_title_id" => (vec![id, p("title", &string)], Ty::Unit),
            "set_fullscreen_id" | "lock_cursor_id" | "text_input_id" => {
                (vec![id, p("on", &boolean)], Ty::Unit)
            }
            // `x`, `y`, width and height (spec 14.22.2).
            "caret_id" => (
                vec![id, p("area", &Ty::List(Box::new(float.clone())))],
                Ty::Unit,
            ),
            "listen_id" | "close_id" | "wake_id" => (vec![id], Ty::Unit),
            // A picture's pixels, and its width and height (14.22.5).
            "present_id" => {
                let error = self.builtin_ty("WindowError");
                let bytes = Ty::List(Box::new(Ty::Prim(Prim::UInt8)));
                (
                    vec![id, p("pixels", &bytes), p("size", &ints)],
                    Ty::Result(Box::new(Ty::Unit), Box::new(error)),
                )
            }
            _ => return None,
        })
    }

    /// The parameters and result of `input.<name>`, or `None`.
    pub(crate) fn input_signature(&mut self, name: &str) -> Option<Signature> {
        let (int, float) = (Ty::Prim(Prim::Int), Ty::Prim(Prim::Float));
        let p = |n: &str, t: &Ty| (n.to_string(), t.clone(), false);
        let list = |t: &Ty| Ty::List(Box::new(t.clone()));
        Some(match name {
            "start_id" => (vec![], Ty::Unit),
            // Eight numbers a pad, and the pads' names.
            "pads_id" => (vec![], list(&float)),
            "names_id" => (vec![], list(&Ty::Prim(Prim::String))),
            // A pad, its two motors' strengths, and milliseconds.
            "rumble_id" => (
                vec![
                    p("pad", &int),
                    p("motors", &list(&float)),
                    p("millis", &int),
                ],
                Ty::Unit,
            ),
            _ => return None,
        })
    }

    /// The parameters and result of `audio.<name>` (spec 14.27), or
    /// `None`: sounds and voices by number.
    pub(crate) fn audio_signature(&mut self, name: &str) -> Option<Signature> {
        let (int, float) = (Ty::Prim(Prim::Int), Ty::Prim(Prim::Float));
        let p = |n: &str, t: &Ty| (n.to_string(), t.clone(), false);
        let list = |t: &Ty| Ty::List(Box::new(t.clone()));
        let failing = |c: &mut Self| {
            let error = c.builtin_ty("AudioError");
            Ty::Result(Box::new(Ty::Prim(Prim::Int)), Box::new(error))
        };
        let id = p("id", &int);
        Some(match name {
            "sound_id" => (
                vec![
                    p("samples", &list(&Ty::Prim(Prim::Float32))),
                    p("rate", &int),
                    p("channels", &int),
                ],
                int.clone(),
            ),
            "decode_id" => (vec![p("bytes", &Ty::Prim(Prim::Bytes))], failing(self)),
            "info_id" => (vec![id], list(&int)),
            "drop_sound_id" | "stop_id" => (vec![id], Ty::Unit),
            // The sound, its volume and pan, and whether it loops.
            "play_id" => (
                vec![
                    id,
                    p("settings", &list(&float)),
                    p("looped", &Ty::Prim(Prim::Bool)),
                ],
                failing(self),
            ),
            // A voice the program fills (14.27): its volume and pan; how
            // many frames it takes now; frames given to it.
            "voice_id" => (vec![p("settings", &list(&float))], failing(self)),
            "voice_room_id" => (vec![id.clone()], int.clone()),
            "voice_feed_id" => (
                vec![id.clone(), p("samples", &list(&Ty::Prim(Prim::Float32)))],
                Ty::Unit,
            ),
            // A file played a piece at a time, as `play_id` plays a sound.
            "stream_id" => (
                vec![
                    p("path", &Ty::Prim(Prim::String)),
                    p("settings", &list(&float)),
                    p("looped", &Ty::Prim(Prim::Bool)),
                ],
                failing(self),
            ),
            // A voice, one value, and which: 0 the volume, 1 the pan.
            "set_id" => (
                vec![id, p("value", &list(&float)), p("which", &int)],
                Ty::Unit,
            ),
            "playing_id" => (vec![id.clone()], Ty::Prim(Prim::Bool)),
            // The microphone (spec 14.27): a recording by number.
            "listen_id" => (vec![], failing(self)),
            "take_id" => (vec![id], int.clone()),
            "stop_listening_id" | "drop_recording_id" => (vec![id], Ty::Unit),
            "record_id" => (vec![p("seconds", &float)], failing(self)),
            _ => return None,
        })
    }

    /// The parameters and result of `image.<name>` (spec 14.29), or `None`.
    pub(crate) fn image_signature(&mut self, name: &str) -> Option<Signature> {
        let (int, bytes) = (Ty::Prim(Prim::Int), Ty::Prim(Prim::Bytes));
        let p = |n: &str, t: &Ty| (n.to_string(), t.clone(), false);
        Some(match name {
            "decode_id" => {
                let error = self.builtin_ty("ImageError");
                (
                    vec![p("bytes", &bytes), p("most", &int)],
                    Ty::Result(Box::new(int), Box::new(error)),
                )
            }
            "size_id" => (vec![p("id", &int)], Ty::List(Box::new(int))),
            "pixels_id" => (vec![p("id", &int)], bytes),
            "png_id" => (
                vec![p("width", &int), p("height", &int), p("pixels", &bytes)],
                bytes,
            ),
            _ => return None,
        })
    }

    /// The parameters and result of `font.<name>` (spec 14.31), or `None`.
    pub(crate) fn font_signature(&mut self, name: &str) -> Option<Signature> {
        let (int, float) = (Ty::Prim(Prim::Int), Ty::Prim(Prim::Float));
        let (bytes, text) = (Ty::Prim(Prim::Bytes), Ty::Prim(Prim::String));
        let p = |n: &str, t: &Ty| (n.to_string(), t.clone(), false);
        let drawn = vec![p("data", &bytes), p("text", &text), p("size", &float)];
        let list = |t: &Ty| Ty::List(Box::new(t.clone()));
        Some(match name {
            "metrics_id" => {
                let error = self.builtin_ty("FontError");
                let floats = Ty::List(Box::new(float));
                (
                    vec![p("bytes", &bytes)],
                    Ty::Result(Box::new(floats), Box::new(error)),
                )
            }
            "shape_id" => (drawn, Ty::List(Box::new(float))),
            // The size, 1 when exact, and the atlas to add to (-1: none).
            "atlas_id" => (
                vec![
                    p("data", &bytes),
                    p("text", &text),
                    p("settings", &list(&float)),
                ],
                int,
            ),
            // An atlas a program holds: its pixels, its width, height and
            // boxes, and its size (spec 14.31).
            "atlas_base_id" => (
                vec![
                    p("pixels", &bytes),
                    p("layout", &list(&int)),
                    p("size", &float),
                ],
                int,
            ),
            // The installed fonts (spec 14.31.1): three texts each.
            "installed_id" => (vec![], list(&text)),
            "fallback_id" => (vec![p("text", &text)], int),
            "file_id" => (vec![p("path", &text)], bytes),
            "atlas_boxes_id" => (vec![p("id", &int)], Ty::List(Box::new(int))),
            "atlas_pixels_id" => (vec![p("id", &int)], bytes),
            _ => return None,
        })
    }
}
