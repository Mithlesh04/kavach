// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Checking a document, and its errors and warnings as LSP diagnostics.
//! The messages are the compiler's own, so they read the same as in
//! `kavach check`.

use crate::position::position;
use crate::quick::{self, Outline, Outlines};
use kavach_driver::{Compiled, Layout, Message, Options, Severity, Source};
use serde_json::{Value, json};
use std::path::Path;

/// Checks the file at `path` whose text is `text`. In a project, the
/// whole program is checked: the main file first, then every other file of
/// the source folder (spec 10.1–10.3). `open` gives the editor's text of files
/// that are open, which may not be saved. Also returns the error in
/// `kavach.toml`, if there is one. With `quick`, the other files'
/// bodies that can't change this file's messages are left out
/// (`quick.rs`, spec 13.12): only this file's messages are whole.
///
/// As `kavach check` does, tagged literals are then checked by their
/// tags' checkers, and models by their providers (spec 10.15, 8.4). Those
/// run Kavach code from any file, so a quick check that needs them is
/// done again whole.
pub fn check(
    path: &str,
    text: &str,
    open: impl Fn(&str) -> Option<String>,
    quick: Option<&mut Outlines>,
) -> (Compiled, Option<String>) {
    let file = Path::new(path);
    let entry = project(file).map_or_else(|| file.to_path_buf(), |l| l.main);
    let (options, config_error) = match kavach_pipeline::options(&entry) {
        Ok(options) => (options, None),
        Err(e) => (Options::default(), Some(e)),
    };
    // A story in the tests folder brings itself (spec 11.8). A document
    // not on the disk yet has only the rest of its project.
    let sources =
        kavach_driver::project_sources(file).or_else(|| kavach_driver::project_sources(&entry));
    let project = sources.map(|sources| {
        (sources.into_iter())
            .map(|s| Source {
                text: open(&s.path).unwrap_or(s.text),
                ..s
            })
            .collect::<Vec<Source>>()
    });
    let in_project = project.is_some();
    let sources = project.unwrap_or_else(|| vec![Source::single(path, text)]);
    // The front end alone on the light sources: enough unless checking
    // runs Kavach code, which may sit in any file.
    if let Some(outlines) = quick {
        let mut light = sources.clone();
        if in_project {
            lighten(&mut light, path, outlines);
        }
        let compiled = kavach_driver::compile_sources(light, options.clone());
        if !runs_code(&compiled) {
            return (with_method_calls(compiled), config_error);
        }
    }
    let compiled = kavach_pipeline::check_sources(sources, options);
    (with_method_calls(compiled), config_error)
}

/// A document not saved yet (an `untitled:` one) has no folder, so no
/// project and no `kavach.toml`: it is checked alone, as a single file
/// with the default settings, named `name`.
pub fn check_alone(name: &str, text: &str) -> (Compiled, Option<String>) {
    let sources = vec![Source::single(name, text)];
    let compiled = kavach_pipeline::check_sources(sources, Options::default());
    (with_method_calls(compiled), None)
}

/// `c` with each method call the checker followed (`order.label()`) as a
/// use of that method, and each `Shape.Circle` as a use of the variant,
/// and the names of an arm's later patterns as uses of the first one's,
/// beside the uses in `resolution.uses`: so hover, go to definition,
/// references, "N uses", rename and the call hierarchy read them as they
/// read every other use.
pub(crate) fn with_method_calls(mut c: Compiled) -> Compiled {
    let variants = std::mem::take(&mut c.resolution.variant_uses);
    let same = c.resolution.same_names.clone();
    for (&at, &def) in c.method_calls.iter().chain(&variants).chain(&same) {
        c.resolution.uses.entry(at).or_insert(def);
    }
    c
}

/// Whether checking the program runs Kavach code: tags' checkers or
/// models' providers.
fn runs_code(c: &Compiled) -> bool {
    !c.literal_uses.is_empty()
        || !c.ai_written.is_empty()
        || c.resolution.builtin_fn("std.ai", "wire").is_some()
}

/// The project's files other than the one at `path` (and its module's
/// test file) with the bodies left out that can't change its messages.
pub(crate) fn lighten(sources: &mut [Source], path: &str, outlines: &mut Outlines) {
    let same = |s: &Source| s.path.replace('\\', "/") == path.replace('\\', "/");
    let Some(own) = sources.iter().position(same) else {
        return;
    };
    let module = sources[own].module.clone();
    let others: Vec<usize> = (0..sources.len())
        .filter(|&i| sources[i].package.is_empty() && sources[i].module != module)
        .collect();
    for s in std::iter::once(own).chain(others.iter().copied()) {
        outlines.of(&sources[s].path, &sources[s].text);
    }
    let get = |i: usize| outlines.get(&sources[i].path).expect("found above");
    let list: Vec<(&str, &Outline)> = (others.iter())
        .map(|&i| (sources[i].text.as_str(), get(i)))
        .collect();
    let last = module.rsplit('.').next().unwrap_or(&module);
    let texts = quick::left_out(get(own), last, &list);
    for (i, text) in others.into_iter().zip(texts) {
        sources[i].text = text;
    }
}

/// The layout (spec 10.3) of the project whose source folder holds `file`,
/// when it has a main file, from which the program is checked.
pub(crate) fn project(file: &Path) -> Option<Layout> {
    let root = file.ancestors().find(|d| d.join("kavach.toml").is_file())?;
    let layout = Layout::of(root).ok()?;
    (layout.holds(file) && layout.main.is_file()).then_some(layout)
}

/// The diagnostics of each of the program's own files, by path. A file
/// without messages gets an empty list, which clears what it showed.
pub fn diagnostics(c: &Compiled) -> Vec<(String, Vec<Value>)> {
    let own = c.files.iter().take_while(|f| c.is_own(f.start)).count();
    let mut out: Vec<(String, Vec<Value>)> = c.files[..own]
        .iter()
        .map(|f| (f.path.clone(), Vec::new()))
        .collect();
    if own == 0 {
        return out;
    }
    for m in &c.messages {
        if counted_file(c, m).is_some() {
            continue; // `of_other_files`
        }
        // Text the parser can't close (a string left open) runs on into
        // the standard library; such messages belong to the last own file.
        let i = c
            .files
            .partition_point(|f| f.start <= m.span.start)
            .saturating_sub(1)
            .min(own - 1);
        let start = c.files[i].start as usize;
        let end = c.files.get(i + 1).map_or(c.src.len(), |f| f.start as usize);
        let text = &c.src[start..end];
        let at = |offset: u32| position(text, (offset as usize).saturating_sub(start));
        out[i].1.push(json!({
            "range": {"start": at(m.span.start), "end": at(m.span.end.max(m.span.start))},
            "severity": severity(m),
            "source": "kavach",
            "code": m.code,
            "message": m.text,
        }));
    }
    out
}

/// The path of the file `m` is about, when `[limits]` counts it and it is
/// no file of the program (spec 12.1).
fn counted_file<'c>(c: &'c Compiled, m: &Message) -> Option<&'c str> {
    let i = c.files.partition_point(|f| f.start <= m.span.start);
    let file = &c.files[i.saturating_sub(1)];
    file.only_counted.then_some(&*file.path)
}

/// The messages about files that are no part of the program, such as a
/// long text file, for the first line of the document checked: the editor
/// may never open those files, and then nothing would clear them.
pub fn of_other_files(c: &Compiled) -> Vec<Value> {
    let at = json!({"line": 0, "character": 0});
    (c.messages.iter())
        .filter_map(|m| Some((counted_file(c, m)?, m)))
        .map(|(path, m)| {
            json!({
                "range": {"start": at, "end": at},
                "severity": severity(m),
                "source": "kavach",
                "code": m.code,
                "message": format!("{path}: {}", m.text),
            })
        })
        .collect()
}

fn severity(m: &Message) -> u8 {
    match m.severity {
        Severity::Error => 1,
        Severity::Warning => 2,
    }
}

/// A diagnostic for an error in `kavach.toml`, shown on the first line.
pub fn config_diagnostic(error: &str) -> Value {
    let at = json!({"line": 0, "character": 0});
    json!({
        "range": {"start": at, "end": at},
        "severity": 1,
        "source": "kavach",
        "message": format!("kavach.toml: {error}"),
    })
}

/// The diagnostic for a check that panicked: a bug in Kavach, not in the
/// file. The server keeps running.
pub fn internal_error(panic: &str) -> Value {
    let at = json!({"line": 0, "character": 0});
    json!({
        "range": {"start": at, "end": at},
        "severity": 1,
        "source": "kavach",
        "message": format!(
            "internal error: the check of this file crashed ({panic}). \
             This is a bug in Kavach; please report it with the file."
        ),
    })
}
