// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Several patterns in one `match` arm, `1 | 2 => …` (spec 4.3): the
//! first declares the names, and each later one binds the same names.

use crate::resolver::Resolver;
use crate::{DefId, DefKind};
use kavach_ast::{Code, Ident, Pattern, PatternKind};

/// The names the first pattern of an arm declares, and those the pattern
/// looked at has bound so far.
pub(crate) struct SameNames {
    first: Vec<(String, DefId)>,
    bound: Vec<String>,
    /// Another message already covers the arm.
    told: bool,
}

impl Resolver {
    pub(crate) fn any_of(&mut self, all: &[Pattern], mutable: bool) {
        let told = all.iter().any(|p| self.takes_all(p));
        let Some((first, rest)) = all.split_first() else {
            return;
        };
        let from = self.res.defs.len();
        self.pattern(first, mutable);
        let names: Vec<(String, DefId)> = (self.res.defs.iter().enumerate().skip(from))
            .filter(|(_, d)| matches!(d.kind, DefKind::Local { .. }))
            .map(|(id, d)| (d.name.clone(), id))
            .collect();
        for p in rest {
            self.same_names = Some(SameNames {
                first: names.clone(),
                bound: Vec::new(),
                told,
            });
            self.pattern(p, mutable);
            let Some(same) = self.same_names.take() else {
                continue;
            };
            let left: Vec<String> = (same.first.iter())
                .filter(|(n, _)| !same.bound.contains(n))
                .map(|(n, _)| format!("`{n}`"))
                .collect();
            if !left.is_empty() && !told {
                self.error(
                    p.span,
                    Code::UnknownName,
                    format!(
                        "this pattern doesn't bind {}, which the arm's first pattern binds: all of an arm's patterns bind the same names (spec 4.3)",
                        left.join(", ")
                    ),
                );
            }
        }
    }

    /// Refuses `p` among an arm's patterns when it takes every value by
    /// itself, so the others beside it say nothing.
    fn takes_all(&mut self, p: &Pattern) -> bool {
        let what = match &p.kind {
            PatternKind::Wildcard => "`_` takes every value".to_string(),
            PatternKind::Binding(id) => format!("the name `{}` takes every value", id.name),
            PatternKind::Err(e) => match &e.kind {
                PatternKind::Binding(id) => format!("`err({})` takes every error", id.name),
                _ => return false,
            },
            _ => return false,
        };
        let message = format!("{what}: write it in an arm of its own (spec 4.3)");
        self.error(p.span, Code::Variant, message);
        true
    }

    /// A name `ident` that a pattern binds.
    pub(crate) fn pattern_name(&mut self, ident: &Ident, mutable: bool) {
        self.check_snake(ident, "variables");
        let Some(same) = &mut self.same_names else {
            self.define(ident, DefKind::Local { mutable });
            return;
        };
        let name = &ident.name;
        let twice = same.bound.contains(name);
        same.bound.push(name.clone());
        let first = same.first.iter().find(|(n, _)| n == name);
        match first.map(|(_, def)| *def) {
            Some(_) if twice && !same.told => {
                let message = format!("`{name}` is already declared in this scope");
                self.error(ident.span, Code::Duplicate, message);
            }
            Some(def) => {
                self.res.same_names.insert(ident.span.start, def);
            }
            None if same.told => {
                self.define(ident, DefKind::Local { mutable });
            }
            None => {
                let message = format!(
                    "the arm's first pattern doesn't bind `{name}`: all of an arm's patterns bind the same names (spec 4.3). Write `_` for a part the arm doesn't need"
                );
                self.error(ident.span, Code::UnknownName, message);
                self.define(ident, DefKind::Local { mutable });
            }
        }
    }
}
