// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach audit` (spec 10.5): list unsafe code and the dependencies
//! allowed it, revealed secrets, calls of `audited fn`s (spec 10.15),
//! capability use and each package's default capabilities (spec 8.1)
//! across the program and everything it pulls in, and each file with a
//! length limit of its own (spec 12.1), so a review sees every place the
//! promises are loosened.

use kavach_ast::visit::{VisitMut, walk_expr, walk_file};
use kavach_ast::{Expr, ExprKind, ItemKind, Span};
use kavach_driver::Compiled;
use std::process::ExitCode;

/// What `kavach audit` found, list by list.
struct Report {
    /// One JSON line for each thing (spec 10.5), not text under headings.
    json: bool,
    list: &'static str,
}

impl Report {
    /// Starts the list named `name`.
    fn start(&mut self, name: &'static str) {
        self.list = name;
        if !self.json {
            println!("{name}:");
        }
    }

    /// One thing in the list, at the `place` it is, when it has one.
    fn say(&self, place: Option<(&str, usize)>, what: &str) {
        match (self.json, place) {
            (true, _) => print!("{}", kavach_ai::audit_json(self.list, place, what)),
            (false, Some((path, line))) => println!("  {path}:{line}  {what}"),
            (false, None) => println!("  {what}"),
        }
    }

    /// An empty list, which text says and JSON shows by having no line.
    fn nothing(&self) {
        if !self.json {
            println!("  nothing");
        }
    }
}

/// `kavach audit [--fail-on-unsafe] [--format json] <file>`: with the first
/// flag, exit code 1 when any unsafe code is listed, so CI can refuse it.
pub(crate) fn audit(args: &[&str]) -> ExitCode {
    let mut report = Report {
        json: false,
        list: "",
    };
    let (mut fail_on_unsafe, mut panics, mut rest) = (false, false, args);
    loop {
        rest = match rest {
            ["--fail-on-unsafe", more @ ..] => {
                fail_on_unsafe = true;
                more
            }
            ["--panics", more @ ..] => {
                panics = true;
                more
            }
            ["--format", "json", more @ ..] => {
                report.json = true;
                more
            }
            _ => break,
        };
    }
    let path = match rest {
        [path] if !path.starts_with('-') && !(panics && fail_on_unsafe) => *path,
        [] => {
            eprintln!("error: give a file (`kavach audit app.kav`) or run it inside a project");
            return ExitCode::from(2);
        }
        _ => {
            eprintln!(
                "error: usage: kavach audit [--panics | --fail-on-unsafe] [--format json] [file.kav]"
            );
            return ExitCode::from(2);
        }
    };
    let c = match crate::load(path) {
        Ok(c) => c,
        Err(code) => return code,
    };
    if panics {
        return crate::audit_panics::audit_panics(path, &c, report.json);
    }
    let mut found = Finder::default();
    let mut file = c.file.clone();
    walk_file(&mut found, &mut file);

    report.start("unsafe code");
    let mut lines = Vec::new();
    for item in &c.file.items {
        if let ItemKind::Fn(f) = &item.kind
            && let Some(lib) = &f.c_library
        {
            lines.push((
                f.name.span,
                format!("extern c \"{lib}\" fn {}", f.name.name),
            ));
        }
        // A kernel run in groups (spec 15.9).
        if let ItemKind::Fn(f) = &item.kind
            && f.is_unsafe
        {
            let name = &f.name.name;
            lines.push((f.name.span, format!("unsafe gpu kernel fn {name}")));
        }
        // A library loaded while running (spec 10.7).
        if let ItemKind::Type(t) = &item.kind
            && let kavach_ast::TypeBody::Record(r) = &t.body
            && r.fields.first().is_some_and(|f| f.name.name.contains('-'))
        {
            lines.push((t.name.span, format!("extern c library {}", t.name.name)));
        }
    }
    for span in &found.unsafes {
        lines.push((*span, "unsafe block".to_string()));
    }
    // Each dependency allowed `unsafe`, at any depth, said plainly: its
    // `can` is no limit (spec 10.12).
    let mut anything = c.config.options().unsafe_packages;
    anything.sort();
    let any_unsafe = !lines.is_empty() || !anything.is_empty();
    if anything.is_empty() || !lines.is_empty() {
        list(&c, &report, lines);
    }
    for name in &anything {
        report.say(None, &may_do_anything(name));
    }

    report.start("revealed secrets");
    let lines = found
        .reveals
        .iter()
        .map(|span| (*span, "reveal(…)".to_string()))
        .collect();
    list(&c, &report, lines);

    // Text made into a tagged literal's type while the program runs.
    report.start("audited calls");
    let audited: std::collections::HashMap<usize, &str> = c
        .file
        .items
        .iter()
        .filter_map(|item| match &item.kind {
            ItemKind::Fn(f) if f.is_audited => Some(&f.name),
            _ => None,
        })
        .filter_map(|name| {
            let def = c
                .resolution
                .defs
                .iter()
                .position(|d| d.span == Some(name.span))?;
            Some((def, name.name.as_str()))
        })
        .collect();
    let lines = found
        .calls
        .iter()
        .filter_map(|(callee, span)| {
            let def = c.resolution.uses.get(callee)?;
            audited.get(def).map(|name| (*span, format!("{name}(…)")))
        })
        .collect();
    list(&c, &report, lines);

    // The program's functions and its dependencies'. A standard library
    // function isn't listed: what it uses shows on the functions that
    // call it, as their `uses` include it (spec 8.1).
    report.start("capability use");
    let mut lines = Vec::new();
    for (def, uses) in &c.uses {
        if uses.is_empty() {
            continue;
        }
        let d = &c.resolution.defs[*def];
        let Some(span) = d.span else { continue };
        let module = &c.resolution.modules[c.resolution.module_at(span.start)];
        if module.name == "std" || module.name.starts_with("std.") {
            continue;
        }
        lines.push((span, format!("fn {}: {}", d.name, uses.join(", "))));
    }
    list(&c, &report, lines);
    default_capabilities(&c, &mut report);
    own_limits(&c, &mut report);
    if fail_on_unsafe && any_unsafe {
        eprintln!("error: the program has unsafe code (`--fail-on-unsafe`)");
        return ExitCode::from(1);
    }
    ExitCode::SUCCESS
}

/// Each package's default capabilities (spec 8.1, rule 7), each with
/// the functions that use it: `  app: Console (used by main)`, or
/// `  app: none` for `default = []`. The program comes first, then its
/// dependencies by name; the standard library has no defaults.
fn default_capabilities(c: &Compiled, report: &mut Report) {
    report.start("default capabilities");
    let res = &c.resolution;
    let mut packages = vec![String::new()];
    for m in &res.modules {
        let std = m.name == "std" || m.name.starts_with("std.");
        if !std && !packages.contains(&m.package) {
            packages.push(m.package.clone());
        }
    }
    packages[1..].sort();
    let defaults = c.config.options().defaults;
    // An agent's handlers get no defaults: they use what its `can` lists.
    let agents: Vec<Span> = (c.file.items.iter())
        .filter(|item| matches!(item.kind, ItemKind::Agent(_)))
        .map(|item| item.span)
        .collect();
    // Each function's place, name, package and what it uses.
    let mut used: Vec<(u32, &str, &str, &Vec<String>)> = Vec::new();
    for (def, uses) in &c.uses {
        let d = &res.defs[*def];
        let Some(span) = d.span else { continue };
        let Some(m) = res.modules.get(res.module_at(span.start)) else {
            continue;
        };
        let std = m.name == "std" || m.name.starts_with("std.");
        let agent = agents
            .iter()
            .any(|a| a.start <= span.start && span.start < a.end);
        if !std && !agent {
            used.push((span.start, d.name.as_str(), m.package.as_str(), uses));
        }
    }
    used.sort();
    for package in &packages {
        let caps = match defaults.iter().find(|(p, _)| p == package) {
            Some((_, caps)) => caps.clone(),
            None => vec!["Console".to_string()],
        };
        let name = match package.as_str() {
            "" if c.config.package.name.is_empty() => "the program",
            "" => c.config.package.name.as_str(),
            name => name,
        };
        if caps.is_empty() {
            report.say(None, &format!("{name}: none"));
            continue;
        }
        let each = caps.iter().map(|cap| {
            let covers = |u: &String| u == cap || u.starts_with(&format!("{cap}."));
            let users: Vec<&str> = (used.iter())
                .filter(|(_, _, p, uses)| *p == package.as_str() && uses.iter().any(covers))
                .map(|(_, f, _, _)| *f)
                .collect();
            match users.as_slice() {
                [] => format!("{cap} (unused)"),
                _ => format!("{cap} (used by {})", users.join(", ")),
            }
        });
        let each = each.collect::<Vec<_>>().join(", ");
        report.say(None, &format!("{name}: {each}"));
    }
}

/// Each file with a length limit of its own (spec 12.1), from
/// `[limits.files]`, with how long it is now: `  src/tax.kav: limit 3000,
/// not 500 (has 2804 lines)`. A dependency's are its own package's.
fn own_limits(c: &Compiled, report: &mut Report) {
    report.start("length limits");
    let limits = &c.config.limits;
    let mut files: Vec<(&String, &usize)> = limits.files.iter().collect();
    files.sort();
    if files.is_empty() {
        report.nothing();
    }
    for (file, most) in files {
        let text = (limits.root.as_ref()).map(|root| std::fs::read_to_string(root.join(file)));
        let now = match text {
            Some(Ok(text)) => format!("has {} lines", text.lines().count()),
            _ => "there is no such file".to_string(),
        };
        let usual = limits.file_lines;
        report.say(None, &format!("{file}: limit {most}, not {usual} ({now})"));
    }
}

/// What allowing `unsafe` in the entry of the dependency `name` grants,
/// in plain words, as `kavach add` and `kavach audit` say it (spec 10.12).
pub(crate) fn may_do_anything(name: &str) -> String {
    format!("{name}: unsafe = true: may do anything, its unsafe code and C are not checked")
}

/// Reports `lines` sorted by place, as `  path:line  what`.
fn list(c: &Compiled, report: &Report, mut lines: Vec<(Span, String)>) {
    if lines.is_empty() {
        report.nothing();
    }
    lines.sort_by_key(|(span, _)| span.start);
    for (span, what) in lines {
        let (path, line) = c.location(span.start);
        // Relative to where `kavach` runs, so the list is the same on
        // every machine.
        let path = kavach_driver::relative_path(std::path::Path::new(&path));
        report.say(Some((&path, line)), &what);
    }
}

#[derive(Default)]
struct Finder {
    unsafes: Vec<Span>,
    reveals: Vec<Span>,
    /// Each call: where its callee's name starts, and the call.
    calls: Vec<(u32, Span)>,
}

impl VisitMut for Finder {
    fn expr(&mut self, e: &mut Expr) {
        match &e.kind {
            ExprKind::Unsafe(_) => self.unsafes.push(e.span),
            ExprKind::Call { callee, .. } => {
                if matches!(&callee.kind, ExprKind::Name(n) if n.name == "reveal") {
                    self.reveals.push(e.span);
                }
                match &callee.kind {
                    ExprKind::Name(n) | ExprKind::Field { name: n, .. } => {
                        self.calls.push((n.span.start, e.span));
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        walk_expr(self, e);
    }
}
