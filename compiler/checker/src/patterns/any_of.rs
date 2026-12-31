// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Several patterns in one `match` arm, `1 | 2 => …` (spec 4.3): a name
//! they bind has one type in all of them.

use crate::checker::Checker;
use crate::ty::Ty;
use kavach_ast::{Code, Pattern};
use kavach_resolver::DefId;

impl Checker<'_> {
    pub(crate) fn bind_any_of(&mut self, all: &[Pattern], ty: &Ty) {
        let mut first: Vec<(DefId, Ty)> = Vec::new();
        for (i, p) in all.iter().enumerate() {
            self.bind(p, ty);
            if i == 0 {
                first = (self.bound(p).into_iter())
                    .filter_map(|d| Some((d, self.locals.get(&d)?.clone())))
                    .collect();
                continue;
            }
            for (def, t) in &first {
                let Some(now) = self.locals.get(def).cloned() else {
                    continue;
                };
                let same = self.inf.unify(t, &now);
                let (was, is) = (self.show(t), self.show(&now));
                if !same || was != is {
                    let name = self.def_name(*def).to_string();
                    self.locals.insert(*def, t.clone());
                    self.error(
                        p.span,
                        Code::TypeMismatch,
                        format!(
                            "`{name}` is `{is}` in this pattern, and `{was}` in the arm's first one: a name has one type in all of an arm's patterns (spec 4.3)"
                        ),
                    );
                }
            }
        }
    }
}
