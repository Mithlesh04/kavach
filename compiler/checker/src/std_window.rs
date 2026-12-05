// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The signatures of `std.input`'s built-in functions (spec 14.26),
//! under `input.pads()` and `pad.rumble`, and `std.font`'s (14.31).
//! `std.window`'s, `std.audio`'s and `std.image`'s, which their Kavach
//! code is built on by number, are in the built-in catalog.

use crate::checker::Checker;
use crate::ty::{Prim, Ty};

type Signature = (Vec<(String, Ty, bool)>, Ty);

impl Checker<'_> {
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
