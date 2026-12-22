// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The standard library modules written in Kavach (spec 14), and which of
//! them a program gets: only the ones it uses (decision 0024). A module is
//! used when the program, or a module already in, writes `std.<name>`, or
//! names one of the module's public types, variants or interfaces, which every file
//! sees (spec 14), or uses a built-in that gives one (`ask`, `5.seconds`).
//! A name that is the program's own brings in none (`used_words`).

use crate::Source;
use kavach_ast::{ItemKind, TypeBody};
use std::collections::HashSet;
use std::sync::OnceLock;
use words::words;

pub(crate) use crate::std_table::BUILTIN;

mod words;

/// Whether `path` is one of the standard library's files.
pub(crate) fn is_builtin(path: &str) -> bool {
    BUILTIN.iter().any(|(p, ..)| *p == path)
}

/// Every standard library module's name (`std.fs`), for editors: those
/// written in Kavach and those built in.
pub fn std_module_names() -> Vec<String> {
    let built_in = kavach_checker::STD_MODULES
        .iter()
        .map(|(m, _)| format!("std.{m}"));
    let written = BUILTIN.iter().map(|(_, m, _)| m.to_string());
    let mut all: Vec<String> = built_in.chain(written).collect();
    all.sort();
    all.dedup();
    all
}

/// Each module's public types and variants: the words that bring it in.
fn names() -> &'static Vec<HashSet<String>> {
    static NAMES: OnceLock<Vec<HashSet<String>>> = OnceLock::new();
    NAMES.get_or_init(|| {
        BUILTIN
            .iter()
            .map(|(_, module, text)| {
                let mut out = HashSet::new();
                for item in kavach_parser::parse(text).file.items {
                    if !item.is_pub {
                        continue;
                    }
                    let t = match &item.kind {
                        ItemKind::Type(t) => t,
                        ItemKind::Interface(i) => {
                            out.insert(i.name.name.clone());
                            continue;
                        }
                        _ => continue,
                    };
                    out.insert(t.name.name.clone());
                    // `std.ai`'s variants (`NotFound`, `Answer`, `Other`)
                    // are common words, and every use of one goes with
                    // `ask` or a type of its own (decision 0140).
                    // So are `std.table`'s (`File`, `Value`, `Unknown`):
                    // a program reading a CSV names `CsvError` or `table`.
                    // `std.reflect`'s `Kind` has one per type (`Int`, `Json`):
                    // they go with `Kind` or `reflect` (spec 14.32).
                    // `std.uuid`'s `Invalid` goes with `uuid` or `UuidError`.
                    // `std.window.menus`' `Item` and `Separator` go with
                    // `MenuItem` (spec 14.22.9).
                    if *module == "std.ai"
                        || *module == "std.reflect"
                        || *module == "std.uuid"
                        || *module == "std.window.menus"
                        || module.starts_with("std.table")
                        // `Status`, `Failed`, `Message`: theirs come only
                        // from code that names `http` or `grpc`.
                        || module.starts_with("std.http")
                        || module.starts_with("std.grpc")
                    {
                        continue;
                    }
                    if let TypeBody::Union(vs) = &t.body {
                        // `CapabilityError`'s `Denied` is a common word too:
                        // it goes with a capability (spec 8.2).
                        let named = vs.iter().map(|v| v.name.name.clone());
                        out.extend(named.filter(|n| *module != "std.agents" || n != "Denied"));
                    }
                }
                // A built-in type's name is that type, not the variant
                // `GrpcReply.Stream` or `Json.Number`.
                out.retain(|n| !kavach_resolver::PRELUDE_TYPES.contains(&n.as_str()));
                out
            })
            .collect()
    })
}

/// The modules `sources` use, directly or through each other, as sources
/// to add after them. A file given as the program that is itself a
/// standard library module counts as that module.
pub(crate) fn used(sources: &[Source]) -> Vec<Source> {
    let files: Vec<_> = sources.iter().map(|s| words(&s.text)).collect();
    let mut seen = used_words(&files);
    // Built-ins whose values are the modules' types: `ask` fails with
    // `AiError`; `5.seconds` and `.timeout(d)` are `Duration`s.
    if ["ask", "Model", "AgentSettings"]
        .iter()
        .any(|w| seen.contains(*w))
    {
        seen.insert("std.ai".to_string());
    }
    let units = kavach_checker::DURATION_UNITS.iter().map(|(u, _)| *u);
    if units.chain(["timeout"]).any(|u| seen.contains(u)) {
        seen.insert("std.time".to_string());
    }
    // A channel's `take()` gives `Taken<T>` (spec 9.4).
    if seen.contains("Channel") {
        seen.insert("std.tasks".to_string());
    }
    // `T.members()` gives `std.reflect`'s types (14.32).
    if seen.contains("members") {
        seen.insert("std.reflect".to_string());
    }
    // Grouping and statistics are list methods written in Kavach (14.2).
    for w in &files {
        seen.extend(w.methods.iter().cloned());
    }
    let mut taken = vec![false; BUILTIN.len()];
    for (i, (_, module, _)) in BUILTIN.iter().enumerate() {
        taken[i] = sources.iter().any(|s| s.module == *module);
    }
    let mut out = Vec::new();
    loop {
        let next = BUILTIN.iter().enumerate().position(|(i, (_, module, _))| {
            !taken[i] && (seen.contains(*module) || names()[i].iter().any(|n| seen.contains(n)))
        });
        let Some(i) = next else {
            break;
        };
        taken[i] = true;
        let (path, module, text) = BUILTIN[i];
        // A module brings in only the modules it names (`use std.net`):
        // its own words would match common variant names (`Denied`).
        let own = &words(text).used;
        // Its durations are `std.time`'s, as a program's are.
        let mut units = kavach_checker::DURATION_UNITS.iter().map(|(u, _)| *u);
        if units.any(|u| own.contains(u)) || own.contains("timeout") {
            seen.insert("std.time".to_string());
        }
        if own.contains("Channel") {
            seen.insert("std.tasks".to_string());
        }
        // A provider (`Anthropic`) implements `std.ai`'s `Provider` with
        // its types, so naming one alone brings `std.ai` too.
        if module.starts_with("std.ai.") {
            seen.insert("std.ai".to_string());
        }
        seen.extend(own.iter().filter(|w| w.starts_with("std.")).cloned());
        out.push(Source {
            path: path.to_string(),
            module: module.to_string(),
            text: text.to_string(),
            package: String::new(),
        });
    }
    // In the order of `BUILTIN`, as before.
    out.sort_by_key(|s| BUILTIN.iter().position(|(p, ..)| *p == s.path));
    out
}

/// The names the files use as code, less those that are the program's
/// own, which bring in no module: a name a file declares or brings in with
/// `use` from a module of the project or a package (`use shapes.{Way}`),
/// and one declared in any file that a file writes only after a dot
/// (`shapes.Way`, `Kind.Number`). Written bare in a file that neither
/// declares nor brings it in, a name is the standard library's (spec 14.1),
/// so it still counts.
fn used_words(files: &[std::sync::Arc<words::Words>]) -> HashSet<String> {
    let project: HashSet<&String> = files.iter().flat_map(|w| &w.declared).collect();
    let mut seen = HashSet::new();
    for w in files {
        let mine = |n: &String| {
            w.declared.contains(n)
                || w.imported.contains(n)
                || (project.contains(n) && !w.bare.contains(n))
        };
        seen.extend(w.used.iter().filter(|n| !mine(n)).cloned());
    }
    seen
}

#[cfg(test)]
mod tests {
    use super::*;

    fn modules_for(text: &str) -> Vec<String> {
        let program = Source {
            path: "main.kav".into(),
            module: "main".into(),
            text: text.into(),
            package: String::new(),
        };
        used(&[program]).into_iter().map(|s| s.module).collect()
    }

    /// Every program sees the standard library's public types (10.2), so
    /// one named like a prelude type hides it: std.system's `Display`
    /// once hid the `Display` interface from every program.
    #[test]
    fn no_standard_type_takes_a_prelude_name() {
        for (path, _, text) in BUILTIN.iter() {
            for item in kavach_parser::parse(text).file.items {
                let name = match &item.kind {
                    ItemKind::Type(t) => &t.name.name,
                    ItemKind::Interface(i) => &i.name.name,
                    _ => continue,
                };
                assert!(
                    !item.is_pub || !kavach_resolver::PRELUDE_TYPES.contains(&name.as_str()),
                    "{path} declares `{name}`, a prelude name"
                );
            }
        }
    }

    #[test]
    fn a_program_gets_only_the_modules_it_uses() {
        for (text, want) in [
            ("print(\"hi\")", vec![]),
            ("use std.json\nprint(json.stringify(1))", vec!["std.json"]),
            // A module's own `use`s come along: http needs json, fs (for
            // `http.file`), net, h2, its forms, its helpers and its server, which needs
            // cli for its stop hold; h2's client takes turns on a channel,
            // which brings `Taken` from tasks.
            (
                "use std.http",
                vec![
                    "std.json",
                    "std.fs",
                    "std.time.digits",
                    "std.time",
                    "std.time.patterns",
                    "std.time.format",
                    "std.time.period",
                    "std.net",
                    "std.http",
                    "std.cli",
                    // Signed cookies, and a boundary no file holds.
                    "std.crypto",
                    // The client's basic auth and decoded bodies (14.11.11).
                    "std.base64",
                    // Compression both ways (spec 14.11.8).
                    "std.compress",
                    "std.tasks",
                    "std.http.upgrade",
                    "std.http.multipart",
                    "std.http.server",
                    "std.http.hpack",
                    // http joins traces (spec 14.12).
                    "std.log",
                    "std.http.message",
                    "std.http.client",
                    "std.http.h2.wire",
                    "std.http.h2.client",
                    "std.http.h2",
                    "std.http.h2.serving",
                    "std.http.h3",
                    "std.http.h3.serving",
                    "std.http.remembering",
                    "std.http.url",
                    "std.http.caching",
                    "std.http.compressing",
                    "std.http.cookies",
                    "std.http.cors",
                    "std.http.files",
                    "std.http.streaming",
                    "std.http.jar",
                    "std.http.progress",
                    "std.http.websocket",
                    "std.http.testing",
                    "std.http.eventsource",
                    "std.http.policy",
                    "std.http.proxying",
                    "std.http.sending",
                ],
            ),
            // Public types and variants are seen everywhere (spec 14).
            ("fn f(e: FsError) {}", vec!["std.fs"]),
            // Only names used as code count: not a comment, a string's
            // text, or a type the program declares itself (S3).
            (
                "// Event
print(1)",
                vec![],
            ),
            ("print(\"Event\")", vec![]),
            (
                "type Event = Start | Stop
print(Event.Start)",
                vec![],
            ),
            (
                "use std.window
fn f(e: Event) {}",
                // Gamepad events come to windows (spec 14.26), and so do
                // the desktop's preferences (spec 14.22.4); every window
                // can be given pixels (spec 14.22.5), has a state (spec
                // 14.22.6), drags data out (spec 14.22.7), tells
                // screen readers what is in it (spec 14.22.8) and has
                // menus (spec 14.22.9).
                vec![
                    "std.window",
                    "std.window.desktop",
                    "std.window.pixels",
                    "std.window.access",
                    "std.window.drag",
                    "std.window.menus",
                    "std.window.state",
                    "std.window.decoding",
                    "std.input",
                ],
            ),
            (
                "const d = 5.seconds",
                vec![
                    "std.time.digits",
                    "std.time",
                    "std.time.patterns",
                    "std.time.format",
                    "std.time.period",
                ],
            ),
            // `std.table`'s variants are common words (`Value`, `File`).
            ("print(Value)", vec![]),
            // `Model`'s `timeout` is a `Duration`.
            (
                "const a = ask<Bool>(\"?\")",
                vec![
                    "std.json",
                    "std.time.digits",
                    "std.time",
                    "std.time.patterns",
                    "std.time.format",
                    "std.time.period",
                    "std.ai",
                    "std.ai.anthropic",
                ],
            ),
            // A provider named alone brings the `std.ai` it is built on.
            (
                "print(Anthropic().price(\"x\"))",
                vec![
                    "std.json",
                    "std.time.digits",
                    "std.time",
                    "std.time.patterns",
                    "std.time.format",
                    "std.time.period",
                    "std.ai",
                    "std.ai.anthropic",
                ],
            ),
        ] {
            assert_eq!(modules_for(text), want, "{text}");
        }
    }

    /// A project's own `Way` and `Kind.Number`, declared in another file,
    /// bring in neither std.http's `Way` nor std.json's `Number`; a
    /// standard type the project doesn't have still brings its module.
    #[test]
    fn a_name_declared_in_another_file_brings_no_module() {
        let shapes = "pub type Way {\n    pub steps: Int\n}\npub type Kind = Number | Word\n";
        let source = |path: &str, text: &str| Source {
            path: path.into(),
            module: path.trim_end_matches(".kav").into(),
            text: text.into(),
            package: String::new(),
        };
        let modules_with_shapes = |main: &str| -> Vec<String> {
            let files = [source("main.kav", main), source("shapes.kav", shapes)];
            used(&files).into_iter().map(|s| s.module).collect()
        };
        for (main, want) in [
            // Brought in by name, or written through its module.
            (
                "use shapes.{Way, Kind}\nfn f(w: Way) -> Kind { Kind.Number }",
                vec![],
            ),
            (
                "use shapes\nfn f(w: shapes.Way) -> shapes.Kind { shapes.Kind.Number }",
                vec![],
            ),
            (
                "use shapes\nfn f(e: FsError, w: shapes.Way) {}",
                vec!["std.fs"],
            ),
        ] {
            assert_eq!(modules_with_shapes(main), want, "{main}");
        }
        // Written bare with no `use`, `Way` is std.http's (spec 14.1).
        let bare = modules_with_shapes("fn f(w: Way) {}");
        assert!(bare.contains(&"std.http".to_string()), "{bare:?}");
    }
}
