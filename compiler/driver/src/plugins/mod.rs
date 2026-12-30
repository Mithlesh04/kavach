// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `plugin.load<T>(name, source, Cap: implementation, …)` (spec 8.10,
//! decision 0219), made into Kavach code before a program is checked, so
//! the interpreter and both backends run it with nothing of their own.
//! Each call becomes a call of a function written for it (`glue.rs`),
//! named to fill the same place in the text, so every later line and
//! column stays where it was; that function and the types it uses are
//! added at the end of the call's file. What the plugin's host program
//! checks and runs is `child.rs`.

mod child;
mod glue;
#[cfg(test)]
mod tests;

pub use child::{Load, child_sources, rejected, reply_text};

use crate::project::{Source, SourceFile};
use crate::{Message, Severity};
use kavach_ast::visit::{VisitMut, walk_expr};
use kavach_ast::{Code, Expr, ExprKind, Item, ItemKind, Span};

/// A problem with a `plugin.load` call: the source it is in, where in
/// that source's text, and what is wrong.
pub(crate) struct Problem {
    pub source: usize,
    pub at: u32,
    pub code: Code,
    pub text: String,
}

/// What `expand` did: the problems it found, and where, in each source's
/// text, the code made for a call is, and the calls it couldn't make.
#[derive(Default)]
pub(crate) struct Expanded {
    pub problems: Vec<Problem>,
    /// The code made for a call: its source, the range of its text, and
    /// where the call is.
    made: Vec<(usize, u32, u32, u32)>,
    /// A call that couldn't be made: its source and its callee's range.
    failed: Vec<(usize, u32, u32)>,
}

/// One `plugin.load<T>(…)` call, as found in its file.
struct Site {
    /// From the start of `plugin` to just after the `>`.
    callee: (usize, usize),
    interface: String,
    /// Whether type arguments follow the interface's name.
    generic: bool,
    /// The granted capabilities' names, as written, and where each
    /// argument's name is.
    caps: Vec<(String, usize)>,
}

#[derive(Default)]
struct Finder {
    sites: Vec<Site>,
    text: String,
}

impl VisitMut for Finder {
    fn expr(&mut self, e: &mut Expr) {
        if let ExprKind::Call {
            callee,
            generics,
            args,
        } = &e.kind
            && let ExprKind::Field { base, name, .. } = &callee.kind
            && let ExprKind::Name(m) = &base.kind
            && m.name == "plugin"
            && name.name == "load"
            && let [t] = generics.as_slice()
        {
            let end = t.span.end as usize;
            let close = self.text[end..].find('>').map_or(end, |i| end + i + 1);
            // The interface's name, without type arguments: a generic one
            // is refused by its name (`Greeter<String>` is `Greeter`).
            let generic =
                matches!(&t.kind, kavach_ast::TypeKind::Named { args, .. } if !args.is_empty());
            let interface = match &t.kind {
                kavach_ast::TypeKind::Named { path, .. } => (path.segments.iter())
                    .map(|s| s.name.as_str())
                    .collect::<Vec<_>>()
                    .join("."),
                _ => t.span.text(&self.text).trim().to_string(),
            };
            let caps = (args.iter())
                .filter_map(|a| a.name.as_ref())
                .filter(|n| n.name.starts_with(|c: char| c.is_ascii_uppercase()))
                .map(|n| (n.name.clone(), n.span.start as usize))
                .collect();
            self.sites.push(Site {
                callee: (callee.span.start as usize, close),
                interface,
                generic,
                caps,
            });
        }
        walk_expr(self, e);
    }
}

/// Makes every `plugin.load` call in `sources` into Kavach code; the
/// problems found on the way.
pub(crate) fn expand(sources: &mut [Source]) -> Expanded {
    let mut out = Expanded::default();
    if !sources.iter().any(|s| s.text.contains("plugin.load")) {
        return out;
    }
    let parsed: Vec<Vec<Item>> = (sources.iter())
        .map(|s| kavach_parser::parse(&s.text).file.items)
        .collect();
    let mut number = 0;
    for (i, items) in parsed.iter().enumerate() {
        let mut finder = Finder {
            text: sources[i].text.clone(),
            ..Finder::default()
        };
        let mut file = kavach_ast::File {
            items: items.clone(),
            plain_strings: Vec::new(),
            floor_divisions: Vec::new(),
            refusals: Vec::new(),
            tag_names: Vec::new(),
        };
        kavach_ast::visit::walk_file(&mut finder, &mut file);
        let mut added = String::new();
        let mut text = sources[i].text.clone();
        // Each call's made code, by where it starts in `added`.
        let mut made_at = Vec::new();
        for site in finder.sites {
            number += 1;
            let decls = match site.generic {
                true => Err(glue::GENERIC.to_string()),
                false => glue::Decls::find(&parsed, sources, &site.interface, &site.caps),
            };
            let made = match decls {
                Ok(d) => glue::write(number, &d),
                Err(why) => Err(why),
            };
            let made = match made {
                Ok(m) => m,
                Err(why) => {
                    out.problems.push(Problem {
                        source: i,
                        at: site.callee.0 as u32,
                        // `T` or a capability isn't what a plugin needs.
                        code: Code::TypeMismatch,
                        text: why,
                    });
                    out.failed
                        .push((i, site.callee.0 as u32, site.callee.1 as u32));
                    continue;
                }
            };
            // The function's name fills the callee's place exactly.
            let (start, end) = site.callee;
            let mut name = format!("kv_plugin_{number}_");
            while name.len() < end - start {
                name.push('x');
            }
            if name.len() != end - start || text[start..end].contains('\n') {
                out.problems.push(Problem {
                    source: i,
                    at: start as u32,
                    code: Code::Check,
                    text: "write `plugin.load<T>` on one line, as it is here: `plugin.load<JobScript>(…)` (spec 8.10)".into(),
                });
                out.failed.push((i, start as u32, end as u32));
                continue;
            }
            text.replace_range(start..end, &name);
            // Capabilities' names become the function's parameters.
            for (cap, at) in &site.caps {
                text.replace_range(*at..at + cap.len(), &cap.to_lowercase());
            }
            made_at.push((added.len(), start as u32));
            added.push_str(&made.replace("FUNCTION_NAME", &name));
        }
        if !added.is_empty() {
            if !text.ends_with('\n') {
                text.push('\n');
            }
            text.push_str("\n// Made for each `plugin.load` above (spec 8.10).\n");
            let base = text.len();
            text.push_str(&added);
            let ends = made_at
                .iter()
                .skip(1)
                .map(|(at, _)| *at)
                .chain([added.len()]);
            for ((from, call), to) in made_at.iter().zip(ends.collect::<Vec<_>>()) {
                out.made
                    .push((i, (base + from) as u32, (base + to) as u32, *call));
            }
            sources[i].text = text;
        }
    }
    out
}

/// Places the messages of the program's `plugin.load` calls: each
/// problem, at its call, alone there (no "`std.plugin` has no function
/// `load`" after it); and what the checker says of the code made for a
/// call, an error at that call, never past the end of its file, and no
/// warning. `files` are the combined source's; the first `syntax`
/// messages are its syntax errors, which stay in their place.
pub(crate) fn place(
    ex: Expanded,
    files: &[SourceFile],
    messages: &mut Vec<Message>,
    syntax: usize,
) {
    let at = |source: usize, offset: u32| files[source].start + offset;
    let failed: Vec<(u32, u32)> = (ex.failed.iter())
        .map(|(s, from, to)| (at(*s, *from), at(*s, *to)))
        .collect();
    let made: Vec<(u32, u32, u32)> = (ex.made.iter())
        .map(|(s, from, to, call)| (at(*s, *from), at(*s, *to), at(*s, *call)))
        .collect();
    let mut n = 0;
    messages.retain_mut(|m| {
        n += 1;
        let start = m.span.start;
        if let Some((.., call)) = made
            .iter()
            .find(|(from, to, _)| (*from..*to).contains(&start))
        {
            if m.severity == Severity::Warning && n > syntax {
                return false;
            }
            m.text = format!(
                "in the code made for this `plugin.load` (spec 8.10): {}",
                m.text
            );
            m.span = Span::new(*call as usize, *call as usize);
        }
        n <= syntax
            || !failed
                .iter()
                .any(|(from, to)| (*from..*to).contains(&start))
    });
    for p in ex.problems {
        let at = at(p.source, p.at) as usize;
        messages.push(Message {
            severity: Severity::Error,
            code: p.code.as_str(),
            text: p.text,
            span: Span::new(at, at),
        });
    }
}

/// The declaration named `name` in any of the files, with its file.
fn declared<'p>(parsed: &'p [Vec<Item>], name: &str) -> Option<(usize, &'p Item)> {
    for (i, items) in parsed.iter().enumerate() {
        for item in items {
            let found = match &item.kind {
                ItemKind::Type(t) => t.name.name == name,
                ItemKind::Interface(t) => t.name.name == name,
                ItemKind::Capability(t) => t.name.name == name,
                _ => false,
            };
            if found {
                return Some((i, item));
            }
        }
    }
    None
}
