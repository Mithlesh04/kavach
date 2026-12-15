// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A variable, constant or parameter may have a built-in function's name
//! (`let env = "prod"`) only when it can't be called (spec 1.15): with a
//! function in it, `print(x)` would silently call that function.

use crate::checker::Checker;
use crate::ty::Ty;
use kavach_ast::Code;
use kavach_resolver::{DefKind, PRELUDE_FUNCTIONS};

impl Checker<'_> {
    pub(crate) fn check_callable_names(&mut self) {
        let mut found: Vec<_> = (self.locals.iter())
            .filter(|(d, _)| {
                let def = &self.res.defs[**d];
                matches!(def.kind, DefKind::Local { .. } | DefKind::Param)
                    && PRELUDE_FUNCTIONS.contains(&def.name.as_str())
            })
            .filter(|(_, t)| holds_function(&self.inf.resolve(t)))
            .filter_map(|(d, _)| Some((self.res.defs[*d].span?, self.def_name(*d).to_string())))
            .collect();
        found.sort_by_key(|(span, _)| span.start);
        for (span, name) in found {
            self.error(
                span,
                Code::Duplicate,
                format!(
                    "`{name}` is built into Kavach, so a name that holds a function can't be `{name}`: the call `{name}(…)` would mean something else; choose another name, such as `on_{name}` (spec 1.15)"
                ),
            );
        }
    }
}

/// Whether a value of type `t` is a function, or holds one once checked
/// for `none` or for its type.
fn holds_function(t: &Ty) -> bool {
    match t {
        Ty::Fn(..) => true,
        Ty::Optional(t) | Ty::Frozen(t, ..) => holds_function(t),
        Ty::Union(members) => members.iter().any(holds_function),
        _ => false,
    }
}
