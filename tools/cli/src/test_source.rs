// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The native test program's source (spec 11.2): the program's own files
//! as they are, without `main` and top-level statements (blanked, so
//! every line keeps its number), and for each test that reaches C two
//! functions at the end of its file, in its module, so it sees what the
//! test sees: a body, whose `uses` the compiler works out, and a `pub`
//! wrapper that prints how it ended. A new `main` runs the test its
//! argument names.

use crate::native_tests::{ALWAYS, fakes, freezes, implemented};
use kavach_ast::{ItemKind, Span};
use kavach_driver::{Compiled, Source};
use kavach_interp::{NativeKind, NativeTest};

/// The last thing a native test prints: how it ended.
pub(crate) const MARK: &str = "kavach-native-test: ";

/// The program's own files, with their modules, and where each starts
/// in `c.src`; `main` and top-level statements blanked out.
pub(crate) fn own_sources(c: &Compiled) -> Vec<(Source, u32)> {
    let mut gone: Vec<Span> = Vec::new();
    for item in c.own_items() {
        match &item.kind {
            ItemKind::Fn(f) if f.name.name == "main" => gone.push(item.span),
            // Module constants stay: tests may read them (spec 1.13).
            ItemKind::Stmt(s) if !is_module_const(c, s.span) => gone.push(item.span),
            _ => {}
        }
    }
    let mut out = Vec::new();
    for (k, f) in c.files.iter().enumerate() {
        if c.in_std(f.start) || f.only_counted {
            continue;
        }
        let end = c.files.get(k + 1).map_or(c.src.len(), |n| n.start as usize);
        let mut text = String::new();
        for (at, ch) in c.src[f.start as usize..end].char_indices() {
            let at = f.start + at as u32;
            let blank = ch != '\n' && gone.iter().any(|s| s.start <= at && at < s.end);
            text.push(if blank { ' ' } else { ch });
        }
        let m = c.resolution.module_at(f.start);
        let module = &c.resolution.modules[m];
        // The new `main` writes it in a `use`: a story's can't be (11.8),
        // nor can one of a file named as no module can be.
        let usable = module.name.split('.').all(kavach_driver::is_name);
        let source = Source {
            path: f.path.clone(),
            module: match usable {
                true => module.name.clone(),
                false => format!("kavach_native_module_{m}"),
            },
            text,
            package: module.package.clone(),
        };
        out.push((source, f.start));
    }
    out
}

/// The files' texts with the bodies of tests `todo`, and when `whole`
/// their wrappers and `main` too. The first source is the entry file.
pub(crate) fn texts(
    c: &Compiled,
    sources: &[(Source, u32)],
    tests: &[NativeTest],
    todo: &[usize],
    whole: bool,
) -> Vec<String> {
    let mut texts: Vec<String> = sources.iter().map(|(s, _)| s.text.clone()).collect();
    let entry = c.resolution.module_at(c.files[0].start);
    let mut imports: Vec<(String, Vec<usize>)> = Vec::new();
    for &i in todo {
        let t = &tests[i];
        let at = match &t.kind {
            NativeKind::Example { expr, .. } => expr.start,
            NativeKind::Block { body, .. } => body.start,
        };
        // The file it is written in: its functions see what it sees.
        let f = sources
            .iter()
            .rposition(|(_, start)| *start <= at)
            .unwrap_or(0);
        texts[f].push_str(&body(c, i, t));
        if !whole {
            continue;
        }
        let module = c.resolution.module_at(sources[f].1);
        let own = &c.resolution.modules[module].name;
        texts[f].push_str(&wrapper(i, t, freezes(c, t), own));
        if module != entry {
            let name = &sources[f].0.module;
            match imports.iter_mut().find(|(m, _)| m == name) {
                Some((_, ids)) => ids.push(i),
                None => imports.push((name.clone(), vec![i])),
            }
        }
    }
    if whole {
        texts[0].push_str(&main(todo, &imports, uses_cli(c, entry)));
    }
    texts
}

/// Whether the top-level statement at `span` declares a module constant.
fn is_module_const(c: &Compiled, span: Span) -> bool {
    let defs = &c.resolution.defs;
    (c.resolution.module_consts.iter())
        .filter_map(|d| defs.get(*d)?.span)
        .any(|s| span.start <= s.start && s.end <= span.end)
}

/// The text of `span` in `c`.
fn text(c: &Compiled, span: Span) -> &str {
    &c.src[span.start as usize..span.end as usize]
}

/// The body of test `i`: a function whose `uses` the compiler works out.
pub(crate) fn body(c: &Compiled, i: usize, t: &NativeTest) -> String {
    match &t.kind {
        NativeKind::Example { expr, fails: None } => format!(
            "\nfn kavach_native_body_{i}() -> Bool ! Error {{\n    {}\n}}\n",
            text(c, *expr)
        ),
        NativeKind::Example {
            expr,
            fails: Some(want),
        } => format!(
            "\nfn kavach_native_body_{i}() -> Bool ! Error {{\n    const _ = {} catch e => {{\n        return e == {}\n    }}\n    false\n}}\n",
            text(c, *expr),
            text(c, *want)
        ),
        NativeKind::Block { body, gives, .. } => {
            let gives: Vec<(&str, &str)> = (gives.iter())
                .map(|(cap, value)| (cap.as_str(), value.as_str()))
                .collect();
            given_body(i, &gives, text(c, *body))
        }
    }
}

/// The body of `test` block `i`. Each implementation it gives (spec 11.8)
/// is worked out in order and handed to a function that native code makes
/// give it to the capability (`compiler/lower/src/lower_given.rs`) while
/// the rest runs: the next one, then the block itself.
fn given_body(i: usize, gives: &[(&str, &str)], body: &str) -> String {
    let mut out = String::new();
    let mut name = format!("kavach_native_body_{i}");
    for (k, (cap, value)) in gives.iter().enumerate() {
        let give = kavach_pipeline::given_name(i, cap);
        let next = format!("kavach_native_body_{i}_then_{k}");
        out.push_str(&format!(
            "\nfn {name}() ! Error {{\n    try {give}({value})\n}}\n\nfn {give}<T>(value: T) ! Error {{\n    try {next}()\n}}\n"
        ));
        name = next;
    }
    out.push_str(&format!("\nfn {name}() ! Error {body}\n"));
    out
}

/// The `pub` wrapper of test `i`, which prints how it ended. It uses
/// what every native test has, the fakes it is given, as `Env`, the
/// capabilities it gives an implementation, and the clock when it `freezes` it (14.4).
/// Those are named by key, `pay.Payments`, or by name in their own
/// module, `own`.
pub(crate) fn wrapper(i: usize, t: &NativeTest, freezes: bool, own: &str) -> String {
    let error = format!("print(`{MARK}error {{e}}`)");
    let mut uses = [&ALWAYS[..], &fakes(t)].concat();
    let own = format!("{}.", own.rsplit('.').next().unwrap_or(own));
    uses.extend(implemented(t).map(|k| k.strip_prefix(own.as_str()).unwrap_or(k)));
    if freezes && !uses.contains(&"Clock") {
        uses.push("Clock");
    }
    let uses = uses.join(", ");
    let (call, end) = match t.kind {
        NativeKind::Example { .. } => (
            format!("const ok = kavach_native_body_{i}()"),
            format!("print(if ok {{ \"{MARK}passed\" }} else {{ \"{MARK}false\" }})"),
        ),
        NativeKind::Block { .. } => (
            format!("kavach_native_body_{i}()"),
            format!("print(\"{MARK}passed\")"),
        ),
    };
    format!(
        "\npub fn kavach_native_test_{i}() uses {uses} {{\n    {call} catch e => {{\n        {error}\n        return\n    }}\n    {end}\n}}\n"
    )
}

/// The new `main`, in the entry module: it runs the test its argument
/// names. `imports` are the wrappers from other modules, by module.
pub(crate) fn main(tests: &[usize], imports: &[(String, Vec<usize>)], has_cli: bool) -> String {
    let mut out = String::from("\n");
    if !has_cli {
        out.push_str("use std.cli\n");
    }
    for (module, ids) in imports {
        let names: Vec<String> = ids
            .iter()
            .map(|i| format!("kavach_native_test_{i}"))
            .collect();
        out.push_str(&format!("use {module}.{{{}}}\n", names.join(", ")));
    }
    out.push_str("\nfn main() {\n    const which = cli.args()\n    if which.len() != 1 {\n        return\n    }\n    match which[0] {\n");
    for i in tests {
        out.push_str(&format!("        \"{i}\" => kavach_native_test_{i}(),\n"));
    }
    out.push_str("        _ => {},\n    }\n}\n");
    out
}

/// Whether the entry module already says `use std.cli`.
pub(crate) fn uses_cli(c: &Compiled, entry_module: usize) -> bool {
    c.own_items().iter().any(|item| match &item.kind {
        ItemKind::Use(u) => {
            let path: Vec<&str> = u.path.segments.iter().map(|s| s.name.as_str()).collect();
            c.resolution.module_at(item.span.start) == entry_module
                && path == ["std", "cli"]
                && u.names.is_empty()
                && u.alias.is_none()
        }
        _ => false,
    })
}
