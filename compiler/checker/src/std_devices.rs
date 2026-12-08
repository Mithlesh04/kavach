// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The signatures of the built-in functions of `std.clipboard` (spec
//! 14.17): text, pictures through `std.image`'s kept ones, HTML and
//! lists of files.
//! `std.devices`' serial ports (14.18) are in the built-in catalog.

use crate::checker::Checker;
use crate::ty::{Prim, Ty};

type Signature = (Vec<(String, Ty, bool)>, Ty);

impl Checker<'_> {
    /// The parameters and result of `clipboard.<name>`, or `None`.
    pub(crate) fn clipboard_signature(&mut self, name: &str) -> Option<Signature> {
        let (int, string) = (Ty::Prim(Prim::Int), Ty::Prim(Prim::String));
        let p = |n: &str, t: &Ty| (n.to_string(), t.clone(), false);
        let e = self.builtin_ty("ClipboardError");
        let fails = |t: Ty| Ty::Result(Box::new(t), Box::new(e.clone()));
        Some(match name {
            "read_text" => (vec![], fails(string)),
            "write_text" => (vec![p("text", &string)], fails(Ty::Unit)),
            // The picture's number in `std.image`, or -1 for none.
            "read_image_id" => (vec![], fails(int)),
            "write_image_id" => {
                let pixels = Ty::Prim(Prim::Bytes);
                let params = vec![p("width", &int), p("height", &int), p("pixels", &pixels)];
                (params, fails(Ty::Unit))
            }
            // The HTML, or "" for none.
            "read_html_id" => (vec![], fails(string)),
            "write_html" => (
                vec![p("html", &string), p("text", &string)],
                fails(Ty::Unit),
            ),
            // The files' paths, or none at all for none.
            "read_files_id" => (vec![], fails(Ty::List(Box::new(string)))),
            _ => return None,
        })
    }
}
