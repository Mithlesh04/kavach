// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach count --kinds` (spec 13.13): how many functions, types, tests
//! and contracts a file has, and what it uses.

use crate::files::SourceFile;
use crate::places::{Place, What, places};
use crate::read::BROKEN;
use kavach_ast::{AgentMember, FnDecl, Item, ItemKind, TypeBody};
use kavach_lsp::declared_in;
use std::collections::BTreeSet;

/// What is counted, in the order of the answer: one of it, and several.
const KINDS: [(&str, &str); 19] = [
    ("fn", "fns"),
    ("method", "methods"),
    ("type", "types"),
    ("field", "fields"),
    ("variant", "variants"),
    ("interface", "interfaces"),
    ("capability", "capabilities"),
    ("agent", "agents"),
    ("on", "on handlers"),
    ("const", "consts"),
    ("literal", "literals"),
    ("test", "tests"),
    ("example", "examples"),
    ("require", "require"),
    ("ensure", "ensure"),
    ("invariant", "invariants"),
    ("top-level statement", "top-level statements"),
    ("module used", "modules used"),
    ("pub", "pub"),
];

#[derive(Default)]
struct Counts {
    of: [usize; KINDS.len()],
    /// The capabilities its functions use.
    uses: BTreeSet<String>,
}

impl Counts {
    fn add(&mut self, kind: &str, n: usize) {
        if let Some(i) = KINDS.iter().position(|(one, _)| *one == kind) {
            self.of[i] += n;
        }
    }

    fn function(&mut self, f: &FnDecl) {
        self.add("example", f.examples.len());
        self.add("require", f.requires.len());
        self.add("ensure", f.ensures.len());
        for path in &f.uses {
            let names: Vec<&str> = path.segments.iter().map(|s| s.name.as_str()).collect();
            self.uses.insert(names.join("."));
        }
    }

    /// Adds what `declared_in` doesn't tell of the items in `place`.
    fn items(&mut self, items: &[Item], place: &Place) {
        for item in items {
            let (from, to) = (item.span.start as usize, item.span.end as usize);
            let inside = place.from <= from && to <= place.to;
            let within: &[Item] = match &item.kind {
                ItemKind::Type(t) => match &t.body {
                    TypeBody::Record(r) => {
                        if inside {
                            self.add("invariant", r.invariants.len());
                        }
                        &r.methods
                    }
                    _ => &[],
                },
                ItemKind::Interface(i) => &i.methods,
                ItemKind::Extend(e) => &e.methods,
                ItemKind::Capability(c) => &c.methods,
                _ => &[],
            };
            self.items(within, place);
            if !inside {
                continue;
            }
            self.add("pub", usize::from(item.is_pub));
            match &item.kind {
                ItemKind::Fn(f) => self.function(f),
                ItemKind::Agent(a) => {
                    for member in &a.members {
                        if let AgentMember::On(f) = member {
                            self.function(f);
                        }
                    }
                }
                ItemKind::Use(_) => self.add("module used", 1),
                ItemKind::Test(_) => self.add("test", 1),
                ItemKind::Stmt(s) if kavach_resolver::module_const(s).is_none() => {
                    self.add("top-level statement", 1);
                }
                _ => {}
            }
        }
    }

    fn shown(&self) -> String {
        let counted = KINDS.iter().zip(self.of).filter(|(_, n)| *n > 0);
        let mut parts: Vec<String> = counted
            .map(|((one, many), n)| format!("{n} {}", if n == 1 { one } else { many }))
            .collect();
        if !self.uses.is_empty() {
            let uses: Vec<&str> = self.uses.iter().map(String::as_str).collect();
            parts.push(format!("uses {}", uses.join(" ")));
        }
        match parts.is_empty() {
            true => "nothing".to_string(),
            false => parts.join(", "),
        }
    }
}

/// `kavach count <place>… --kinds`: a line for each place, and one for all
/// of several.
pub fn kinds(files: &[SourceFile], asked: &[&str]) -> Result<String, String> {
    let (mut out, mut all, mut several) = (String::new(), Counts::default(), 0);
    let mut broken = false;
    for a in asked {
        for place in places(files, a)? {
            if !place.path.ends_with(".kav") {
                return Err(format!("--kinds counts in `.kav` files, and {a} is none"));
            }
            let parsed = kavach_parser::parse(&place.text);
            broken |= !parsed.errors.is_empty();
            let counts = of(&place, &parsed.file.items);
            let name = match &place.what {
                What::Named { full, .. } => full.clone(),
                What::File => place.file.clone(),
                _ => place.shown(),
            };
            out += &format!("{name}: {}\n", counts.shown());
            for (sum, n) in all.of.iter_mut().zip(counts.of) {
                *sum += n;
            }
            all.uses.extend(counts.uses);
            several += 1;
        }
    }
    if several > 1 {
        out += &format!("total: {}\n", all.shown());
    }
    if broken {
        out += BROKEN;
    }
    Ok(out)
}

fn of(place: &Place, items: &[Item]) -> Counts {
    let mut counts = Counts::default();
    for d in declared_in(items, "") {
        let (from, to) = (d.name.start as usize, d.name.end as usize);
        // Some are made, not written: a `distinct` type's `value`.
        let written = place.text.get(from..to);
        let written = written.is_some_and(|w| crate::places::is_end(w, d.simple()));
        if written && place.from <= from && to <= place.to {
            counts.add(d.kind, 1);
        }
    }
    counts.items(items, place);
    counts
}
