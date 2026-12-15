// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach test --keep` (spec 11.4): found cases that now pass become
//! `example` clauses on their functions, and leave `tests/found/`.

use kavach_ast::{FnDecl, Item, ItemKind, TypeBody};
use std::process::ExitCode;

/// Every function of `items`, methods too.
fn functions(items: &[Item]) -> Vec<&FnDecl> {
    let mut out = Vec::new();
    for item in items {
        match &item.kind {
            ItemKind::Fn(f) => out.push(f),
            ItemKind::Type(t) => {
                if let TypeBody::Record(r) = &t.body {
                    out.extend(functions(&r.methods));
                }
            }
            _ => {}
        }
    }
    out
}

/// `src` with `clauses` added to the function whose name starts at
/// `name`, before its body: on their own lines, indented one level more
/// than the function, with its `{` moved to a line of its own.
fn add_clauses(src: &str, brace: usize, name: usize, clauses: &[String]) -> String {
    let line_of = |at: usize| src[..at].rfind('\n').map_or(0, |i| i + 1);
    let fn_line = line_of(name);
    let indent: String = src[fn_line..].chars().take_while(|c| *c == ' ').collect();
    let lines: String = clauses
        .iter()
        .map(|c| format!("{indent}    {c}\n"))
        .collect();
    let brace_line = line_of(brace);
    if src[brace_line..brace].trim().is_empty() {
        return format!("{}{lines}{}", &src[..brace_line], &src[brace_line..]);
    }
    let sig_end = src[..brace].trim_end().len();
    format!("{}\n{lines}{indent}{}", &src[..sig_end], &src[brace..])
}

pub(crate) fn keep(path: &str, opts: &kavach_interp::TestOptions) -> ExitCode {
    let compiled = match crate::load(path) {
        Ok(c) => c,
        Err(code) => return code,
    };
    let kept = kavach_interp::keep(&compiled, opts);
    // A case that still fails is a failing test (spec 11.4, 10.5).
    let done = ExitCode::from(u8::from(kept.failing));
    for note in &kept.notes {
        eprintln!("note: kept as a found case: {note}");
    }
    if kept.examples.is_empty() {
        eprintln!("no found case passes yet: nothing to keep");
        return done;
    }
    let changed = match with_examples(path, &compiled, &kept.examples) {
        Ok(files) => files,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::from(1);
        }
    };
    let write = |text: fn(&Changed) -> &str| {
        (changed.iter()).try_for_each(|c| {
            std::fs::write(&c.path, text(c)).map_err(|e| format!("can't write {}: {e}", c.path))
        })
    };
    // Checked as the program it is now, then put back if it has errors.
    let check = write(|c| &c.new).and_then(|()| match kavach_pipeline::check_file(path, false) {
        Ok(c) if !c.has_errors() => Ok(()),
        Ok(c) => Err(c.render()),
        Err(e) => Err(e),
    });
    if let Err(why) = check {
        let back = write(|c| &c.old).map_or_else(|e| e, |()| "nothing was changed".into());
        eprintln!("error: the new examples can't be added ({back}):\n{why}");
        return ExitCode::from(1);
    }
    for (found, stay) in kept.remaining.iter().filter(|(found, _)| found.is_file()) {
        let mut text = String::from(
            "// Found by `kavach test` (spec 11.4). Generated: commit it, never edit it.\n",
        );
        for line in stay {
            text.push_str(line);
            text.push('\n');
        }
        let written = if stay.is_empty() {
            std::fs::remove_file(found)
        } else {
            std::fs::write(found, text)
        };
        if let Err(e) = written {
            eprintln!("error: can't update {}: {e}", found.display());
        }
    }
    for (_, clause) in &kept.examples {
        eprintln!("kept: {clause}");
    }
    done
}

/// One file before and after its functions get their examples.
struct Changed {
    path: String,
    old: String,
    new: String,
}

/// The program's files, as `examples` (each by the start of its
/// function's name) change them; the entry file is at `path`.
fn with_examples(
    path: &str,
    compiled: &kavach_driver::Compiled,
    examples: &[(u32, String)],
) -> Result<Vec<Changed>, String> {
    let mut out = Vec::new();
    for (k, file) in compiled.files.iter().enumerate() {
        let start = file.start;
        let end = (compiled.files.get(k + 1)).map_or(u32::MAX, |next| next.start);
        // Each function's body, from the last in the file to the first, so
        // earlier positions stay right.
        let mut targets: Vec<(usize, usize, Vec<String>)> = Vec::new();
        for f in functions(compiled.own_items()) {
            let name = f.name.span.start;
            let clauses: Vec<String> = (examples.iter())
                .filter(|(at, _)| *at == name && start <= name && name < end)
                .map(|(_, c)| c.clone())
                .collect();
            if let (false, Some(body)) = (clauses.is_empty(), &f.body) {
                let brace = (body.span.start - start) as usize;
                targets.push((brace, (name - start) as usize, clauses));
            }
        }
        if targets.is_empty() {
            continue;
        }
        targets.sort_by_key(|a| std::cmp::Reverse(a.0));
        let path = if k == 0 { path } else { &file.path };
        let old = std::fs::read_to_string(path).map_err(|e| format!("can't read {path}: {e}"))?;
        let mut new = old.clone();
        for (brace, name, clauses) in &targets {
            new = add_clauses(&new, *brace, *name, clauses);
        }
        out.push(Changed {
            path: path.to_string(),
            old,
            new: kavach_fmt::format(&new).unwrap_or(new),
        });
    }
    Ok(out)
}
