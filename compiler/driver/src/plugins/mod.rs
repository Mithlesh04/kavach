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

use crate::project::Source;
use kavach_ast::visit::{VisitMut, walk_expr};
use kavach_ast::{Expr, ExprKind, Item, ItemKind};

/// A problem with a `plugin.load` call: the source it is in, where in
/// that source's text, and what is wrong.
pub(crate) struct Problem {
    pub source: usize,
    pub at: u32,
    pub text: String,
}

/// One `plugin.load<T>(…)` call, as found in its file.
struct Site {
    /// From the start of `plugin` to just after the `>`.
    callee: (usize, usize),
    interface: String,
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
            let interface = t.span.text(&self.text).trim().to_string();
            let caps = (args.iter())
                .filter_map(|a| a.name.as_ref())
                .filter(|n| n.name.starts_with(|c: char| c.is_ascii_uppercase()))
                .map(|n| (n.name.clone(), n.span.start as usize))
                .collect();
            self.sites.push(Site {
                callee: (callee.span.start as usize, close),
                interface,
                caps,
            });
        }
        walk_expr(self, e);
    }
}

/// Makes every `plugin.load` call in `sources` into Kavach code; the
/// problems found on the way.
pub(crate) fn expand(sources: &mut [Source]) -> Vec<Problem> {
    let mut problems = Vec::new();
    if !sources.iter().any(|s| s.text.contains("plugin.load")) {
        return problems;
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
        };
        kavach_ast::visit::walk_file(&mut finder, &mut file);
        let mut added = String::new();
        let mut text = sources[i].text.clone();
        for site in finder.sites {
            number += 1;
            let decls = glue::Decls::find(&parsed, sources, &site.interface, &site.caps);
            let made = match decls {
                Ok(d) => glue::write(number, &d),
                Err(why) => Err(why),
            };
            let made = match made {
                Ok(m) => m,
                Err(why) => {
                    problems.push(Problem {
                        source: i,
                        at: site.callee.0 as u32,
                        text: why,
                    });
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
                problems.push(Problem {
                    source: i,
                    at: start as u32,
                    text: "write `plugin.load<T>` on one line, as it is here: `plugin.load<JobScript>(…)` (spec 8.10)".into(),
                });
                continue;
            }
            text.replace_range(start..end, &name);
            // Capabilities' names become the function's parameters.
            for (cap, at) in &site.caps {
                text.replace_range(*at..at + cap.len(), &cap.to_lowercase());
            }
            added.push_str(&made.replace("FUNCTION_NAME", &name));
        }
        if !added.is_empty() {
            if !text.ends_with('\n') {
                text.push('\n');
            }
            text.push_str("\n// Made for each `plugin.load` above (spec 8.10).\n");
            text.push_str(&added);
            sources[i].text = text;
        }
    }
    problems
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
