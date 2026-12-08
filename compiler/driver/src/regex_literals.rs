// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A pattern written as a literal, `regex.new("…")` or
//! `regex.advanced("…")`, or a `const` set to one, is compiled while the
//! program compiles, so a bad one is a compile error instead of an error
//! while it runs (spec 14.8).

use kavach_ast::visit::{VisitMut, walk_expr, walk_file, walk_stmt};
use kavach_ast::*;
use kavach_resolver::{DefId, Resolution};
use std::collections::HashMap;

/// What a call's pattern is: text written there, or a name.
enum Given {
    Text(String),
    Name(u32),
}

struct Patterns<'r> {
    resolution: &'r Resolution,
    /// The names `use std.regex` brings in.
    regex: Vec<DefId>,
    /// Each `const` set to text, by where its name is declared.
    consts: HashMap<u32, String>,
    calls: Vec<(Span, Given, bool)>,
}

/// The text of a string literal with no `{…}` in it.
fn text_of(e: &Expr) -> Option<String> {
    let ExprKind::Str(parts) = &e.kind else {
        return None;
    };
    (parts.iter())
        .map(|p| match p {
            StrPart::Text(t) => Some(t.as_str()),
            StrPart::Expr(_) => None,
        })
        .collect()
}

impl VisitMut for Patterns<'_> {
    fn stmt(&mut self, s: &mut Stmt) {
        walk_stmt(self, s);
        if let StmtKind::Let {
            mutable: false,
            pattern,
            value,
            ..
        } = &s.kind
            && let (PatternKind::Binding(name), Some(text)) = (&pattern.kind, text_of(value))
        {
            self.consts.insert(name.span.start, text);
        }
    }

    fn expr(&mut self, e: &mut Expr) {
        walk_expr(self, e);
        let ExprKind::Call { callee, args, .. } = &e.kind else {
            return;
        };
        let ExprKind::Field { base, name, .. } = &callee.kind else {
            return;
        };
        let advanced = match name.name.as_str() {
            "new" => false,
            "advanced" => true,
            _ => return,
        };
        let regex = match &base.kind {
            ExprKind::Name(m) => {
                (self.resolution.uses.get(&m.span.start)).is_some_and(|d| self.regex.contains(d))
            }
            _ => false,
        };
        let ([arg], true) = (args.as_slice(), regex) else {
            return;
        };
        let given = match (&arg.value.kind, text_of(&arg.value)) {
            (_, Some(text)) => Given::Text(text),
            (ExprKind::Name(n), None) => Given::Name(n.span.start),
            _ => return,
        };
        self.calls.push((arg.value.span, given, advanced));
    }
}

/// Each known pattern that doesn't compile: where, and why.
pub(crate) fn problems(file: &mut File, resolution: &Resolution) -> Vec<(Span, String)> {
    let regex: Vec<DefId> = (file.items.iter())
        .filter_map(|item| {
            let ItemKind::Use(u) = &item.kind else {
                return None;
            };
            let segs = &u.path.segments;
            if segs.len() != 2 || segs[0].name != "std" || segs[1].name != "regex" {
                return None;
            }
            let name = u.alias.as_ref().unwrap_or(&segs[1]);
            (resolution.defs.iter())
                .position(|d| d.span.is_some_and(|s| s.start == name.span.start))
        })
        .collect();
    if regex.is_empty() {
        return Vec::new();
    }
    let mut patterns = Patterns {
        resolution,
        regex,
        consts: HashMap::new(),
        calls: Vec::new(),
    };
    walk_file(&mut patterns, file);
    let declared = |at: u32| {
        let def = *resolution.uses.get(&at)?;
        let start = resolution.defs[def].span?.start;
        patterns.consts.get(&start).cloned()
    };
    let mut found = Vec::new();
    for (span, given, advanced) in &patterns.calls {
        let text = match given {
            Given::Text(t) => Some(t.clone()),
            Given::Name(at) => declared(*at),
        };
        if let Some(text) = text
            && let Err(why) = kavach_runtime_core::regex::Pattern::new(&text, *advanced)
        {
            found.push((*span, format!("{why} (spec 14.8)")));
        }
    }
    found
}
