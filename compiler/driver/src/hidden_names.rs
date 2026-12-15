// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What a name means, under an error about it (spec 1.15): after `use
//! std.math` and `let math = 5`, the error for `math.sqrt(4.0)` also says
//! "`math` here is the variable from line 3, not the module `std.math`".

use crate::{Message, Severity, SourceFile};
use kavach_ast::{Code, Span};
use kavach_resolver::{DefId, DefKind, Resolution};

/// The kinds of error (spec 13.6) that can come from taking one name for
/// another.
const ABOUT_NAMES: [Code; 10] = [
    Code::UnknownName,
    Code::NoField,
    Code::NoMethod,
    Code::TypeMismatch,
    Code::Arguments,
    Code::CannotChange,
    Code::Operators,
    Code::NoValue,
    Code::CanFail,
    Code::Check,
];

/// Adds a help line to each error about a name that hides another.
pub(crate) fn explain(messages: &mut [Message], res: &Resolution, files: &[SourceFile], src: &str) {
    // Each use of a name that hides another: where, and what it names.
    let mut uses: Vec<(usize, DefId)> = (res.uses.iter())
        .filter(|(_, d)| res.hides.contains_key(d))
        .map(|(at, d)| (*at as usize, *d))
        .collect();
    if uses.is_empty() {
        return;
    }
    uses.sort_unstable();
    let place = Place { res, files, src };
    for m in messages {
        if m.severity != Severity::Error || !ABOUT_NAMES.iter().any(|c| c.as_str() == m.code) {
            continue;
        }
        let (start, mut end) = (m.span.start as usize, m.span.end as usize);
        if let Some(line) = src[start..end.max(start)].find('\n') {
            end = start + line;
        }
        // `sqrt` in `math.sqrt(4.0)`: from the first name of its chain.
        let chain = |c: char| c.is_alphanumeric() || matches!(c, '_' | '.' | '?');
        let from = match src[..start].ends_with('.') {
            true => src[..start].trim_end_matches(chain).len(),
            false => start,
        };
        let mut told: Vec<DefId> = Vec::new();
        for &(at, def) in &uses {
            if at < from || at >= end.max(start + 1) || told.contains(&def) {
                continue;
            }
            told.push(def);
            let name = &res.defs[def].name;
            let (here, hidden) = (place.what(def, at), place.what(res.hides[&def], at));
            m.text
                .push_str(&format!("\nhelp: `{name}` here is {here}, not {hidden}"));
        }
    }
}

struct Place<'a> {
    res: &'a Resolution,
    files: &'a [SourceFile],
    src: &'a str,
}

impl Place<'_> {
    /// `the variable from line 3`, `the module `std.math``, said at `at`.
    fn what(&self, def: DefId, at: usize) -> String {
        let d = &self.res.defs[def];
        let module = self.res.module_defs.get(&def);
        let kind = match d.kind {
            DefKind::Builtin => return format!("Kavach's built-in `{}`", d.name),
            DefKind::Module | DefKind::Import => {
                let name = module.map_or(&d.name, |m| &self.res.modules[*m].name);
                return format!("the module `{name}`");
            }
            DefKind::Local { .. } if self.res.module_consts.contains(&def) => "constant",
            DefKind::Local { .. } => "variable",
            DefKind::Param => "parameter",
            DefKind::GenericParam => "type parameter",
            DefKind::Fn => "function",
            DefKind::Literal => "tag",
            DefKind::Interface => "interface",
            DefKind::Capability => "capability",
            DefKind::Agent => "agent",
            DefKind::Type => "type",
            DefKind::Variant { .. } => "variant",
            DefKind::Field => return "the record's own field".to_string(),
            DefKind::Result => return "the value the function returns".to_string(),
        };
        match d.span {
            Some(span) => format!("the {kind} from {}", self.line(span, at)),
            None => format!("the {kind}"),
        }
    }

    /// `line 3`, or `line 3 of src/orders.kav` in another file.
    fn line(&self, span: Span, at: usize) -> String {
        let file = |at: usize| self.files.partition_point(|f| f.start as usize <= at) - 1;
        let f = &self.files[file(span.start as usize)];
        let line = self.src[f.start as usize..span.start as usize]
            .matches('\n')
            .count()
            + 1;
        match file(span.start as usize) == file(at) {
            true => format!("line {line}"),
            false => format!("line {line} of {}", crate::display_path(&f.path)),
        }
    }
}
