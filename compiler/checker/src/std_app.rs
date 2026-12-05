// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The signatures of the built-in functions `std.app` (spec 14.30) is
//! built on: folders, crash reports and dialogs.

use crate::checker::Checker;
use crate::ty::{Prim, Ty};

type Signature = (Vec<(String, Ty, bool)>, Ty);

impl Checker<'_> {
    /// The parameters and result of `app.<name>` (spec 14.30), or `None`.
    pub(crate) fn app_signature(&mut self, name: &str) -> Option<Signature> {
        let (int, string) = (Ty::Prim(Prim::Int), Ty::Prim(Prim::String));
        let p = |n: &str, t: Ty| (n.to_string(), t, false);
        let e = self.builtin_ty("AppError");
        let fails = |t: Ty| Ty::Result(Box::new(t), Box::new(e.clone()));
        Some(match name {
            // The kind (0 data, 1 settings, 2 cache) and the program's name.
            "dir_id" => (
                vec![p("kind", int), p("name", string.clone())],
                fails(string),
            ),
            "crash_id" => (vec![p("folder", string)], fails(Ty::Unit)),
            // Which dialog, its title and its text: the path chosen, or "".
            "dialog_id" => (
                vec![
                    p("which", int),
                    p("title", string.clone()),
                    p("text", string.clone()),
                ],
                string,
            ),
            _ => return None,
        })
    }
}
