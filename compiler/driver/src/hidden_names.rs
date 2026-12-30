// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What a name means, under an error about it (spec 1.15): after `use
//! std.math` and `let math = 5`, the error for `math.sqrt(4.0)` also says
//! "`math` here is the variable from line 3, not the module `std.math`".
//! A type of the program's own named like a built-in one (`type Task`)
//! gets the line only where the two can be confused.

use crate::{Message, Severity, SourceFile};
use kavach_ast::{Code, ItemKind, Span, TypeBody};
use kavach_resolver::{DefId, DefKind, Resolution};
use std::collections::HashMap;
use std::sync::OnceLock;

/// The kinds of error (spec 13.6) that can come from taking one name for
/// another.
const ABOUT_NAMES: [Code; 12] = [
    Code::UnknownName,
    Code::NoField,
    Code::NoMethod,
    Code::NotKavach,
    Code::TypeMismatch,
    Code::Arguments,
    Code::CannotChange,
    Code::Operators,
    Code::NoValue,
    Code::WrongPlace,
    Code::CanFail,
    Code::Check,
];

/// What the built-in type of a name is, for a program with its own.
fn known_for(name: &str) -> &'static str {
    match name {
        "Task" => " that `spawn` gives",
        "Range" => " that `0..n` gives",
        "Number" => " that a bound `T: Number` names",
        "ParseError" => " that `Int(text)` fails with",
        "Error" => " that any error fits",
        "List" => ", written `[T]`",
        "Dict" => ", written `{K: V}`",
        "Shared" | "Channel" => ": make the built-in one in a file that doesn't declare its own",
        _ => "",
    }
}

/// Built-in types a program makes with a call, `Regex("…")`.
const CALLED: [&str; 8] = [
    "Channel",
    "Error",
    "Regex",
    "Ring",
    "Shared",
    "TextBuilder",
    "Weak",
    "ParseError",
];

/// Whether error `text` about the program's own type `name` may come from
/// taking it for the built-in one: it shows the built-in one too, gives
/// the type arguments it hasn't, makes it as the built-in one is made,
/// bounds a type by it, or asks for a member the built-in one has.
fn confused(text: &str, code: &str, name: &str, at_name: bool, res: &Resolution) -> bool {
    if text.contains(&format!("built-in {name}")) {
        return true;
    }
    // Kavach's `Error` takes any error, where the program's takes only its own.
    if name == "Error" && (text.contains("expected `Error`") || text.contains("`! Error`")) {
        return true;
    }
    if !text.contains(&format!("`{name}")) && !at_name {
        return false;
    }
    if code == Code::NoMethod.as_str() || code == Code::NoField.as_str() {
        let words: Vec<&str> = text.split('`').skip(1).step_by(2).collect();
        let members = kavach_checker::type_member_lines(name, res).unwrap_or_default();
        return members.iter().any(|m| {
            let member = m.split(['(', ':']).next().unwrap_or(m);
            words.contains(&member)
        });
    }
    if code == Code::Arguments.as_str() {
        return text.contains("type argument") || CALLED.contains(&name);
    }
    // `Shared(0)` where the program's is a union or an interface.
    if CALLED.contains(&name) && (text.contains("create one") || text.contains(", not a value: ")) {
        return true;
    }
    at_name && text.contains("a bound names")
}

/// Adds a help line to each error about a name that hides another, and
/// takes away the warning that the hidden one is never used: the code at
/// the error meant to use it. The first `syntax` messages, about code
/// that couldn't be read, stay as they are.
pub(crate) fn explain(
    messages: &mut Vec<Message>,
    syntax: usize,
    res: &Resolution,
    files: &[SourceFile],
    src: &str,
) {
    for m in messages.iter_mut().skip(syntax) {
        let name = src.get(m.span.start as usize..m.span.end as usize);
        if m.code == Code::UnknownName.as_str()
            && m.text.ends_with("is not defined")
            && let Some(help) = name.and_then(web_variant)
        {
            m.text.push_str(&help);
        }
    }
    // Each use of a name that hides another: where, and what it names.
    // Not the one the parser makes for a `?.`, which nobody wrote.
    let mut uses: Vec<(usize, DefId)> = (res.uses.iter())
        .filter(|(_, d)| res.hides.contains_key(d) && res.defs[**d].name != "?")
        .map(|(at, d)| (*at as usize, *d))
        .collect();
    // The program's own types named like a built-in one.
    let own: Vec<DefId> = (res.hides.iter())
        .filter(|(d, o)| is_type(res, **d) && res.defs[**o].kind == DefKind::Builtin)
        .map(|(d, _)| *d)
        .collect();
    if uses.is_empty() && own.is_empty() {
        return;
    }
    uses.sort_unstable();
    let place = Place { res, files, src };
    let mut meant: Vec<Span> = Vec::new();
    for m in messages.iter_mut().skip(syntax) {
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
            if own.contains(&def) {
                continue;
            }
            let name = &res.defs[def].name;
            let (here, hidden) = (place.what(def, at), place.what(res.hides[&def], at));
            meant.extend(res.defs[res.hides[&def]].span);
            m.text
                .push_str(&format!("\nhelp: `{name}` here is {here}, not {hidden}"));
        }
        // The type the file means: its own before one from elsewhere.
        let mut types: Vec<DefId> = (own.iter().copied())
            .filter(|d| confused(&m.text, m.code, &res.defs[*d].name, told.contains(d), res))
            .collect();
        types.sort_by_key(|d| {
            let elsewhere = |s: Span| res.module_at(s.start) != res.module_at(m.span.start);
            (
                res.defs[*d].name.clone(),
                res.defs[*d].span.is_none_or(elsewhere),
                *d,
            )
        });
        types.dedup_by_key(|d| res.defs[*d].name.clone());
        for d in types {
            let (name, here) = (&res.defs[d].name, place.what(d, start));
            let here = match is_own(res, d) {
                true => here.replacen("the type", "your type", 1),
                false => here,
            };
            let known = known_for(name);
            m.text.push_str(&format!(
                "\nhelp: `{name}` here is {here}, not the built-in `{name}`{known}"
            ));
        }
    }
    let unused = Code::Unused.as_str();
    messages.retain(|m| m.code != unused || !meant.contains(&m.span));
}

/// What to write for `BadUrl`, a variant of a type of HTTP's or gRPC's,
/// which its name alone doesn't bring in (`std_modules.rs`).
fn web_variant(name: &str) -> Option<String> {
    // Each variant with its type and module, read once: a program can have
    // many unknown names.
    static VARIANTS: OnceLock<HashMap<String, (String, &str)>> = OnceLock::new();
    let variants = VARIANTS.get_or_init(|| {
        let mut out: HashMap<String, (String, &str)> = HashMap::new();
        for (_, module, text) in crate::std_modules::BUILTIN.iter() {
            if !module.starts_with("std.http") && !module.starts_with("std.grpc") {
                continue;
            }
            for item in kavach_parser::parse(text).file.items {
                if item.is_pub
                    && let ItemKind::Type(t) = item.kind
                    && let TypeBody::Union(variants) = t.body
                {
                    for v in variants {
                        // `std.http`'s own before a module's inside it.
                        let held = out.get(&v.name.name);
                        if held.is_none_or(|(_, m)| module.len() < m.len()) {
                            out.insert(v.name.name, (t.name.name.clone(), module));
                        }
                    }
                }
            }
        }
        out
    });
    let (t, module) = variants.get(name)?;
    Some(format!(
        "\nhelp: `{name}` is a variant of `{t}`: write `{t}.{name}`, with `use {module}` (decision 0070)"
    ))
}

fn is_type(res: &Resolution, d: DefId) -> bool {
    use DefKind::{Agent, Capability, Interface, Type};
    matches!(res.defs[d].kind, Type | Interface | Agent | Capability)
}

/// Whether `d` is declared in the program's own package.
fn is_own(res: &Resolution, d: DefId) -> bool {
    let module = res.defs[d].span.map(|s| res.module_at(s.start));
    module.is_some_and(|m| res.modules[m].package.is_empty())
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
