// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach edit replace|before|after|delete <place>` (spec 13.13).

use crate::files::SourceFile;
use crate::parts::after_docs;
use crate::places::{Part, Place, What, places};
use kavach_lsp::{NewText, declares, indented};
use std::path::Path;

/// What a change does with its place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Op {
    Replace,
    Before,
    After,
    Delete,
}

/// One change: `code` is empty for `Op::Delete`.
#[derive(Clone, Debug)]
pub struct Change {
    pub op: Op,
    pub place: String,
    pub code: String,
}

impl Op {
    pub fn named(name: &str) -> Option<Op> {
        Some(match name {
            "replace" => Op::Replace,
            "before" => Op::Before,
            "after" => Op::After,
            "delete" => Op::Delete,
            _ => return None,
        })
    }
}

/// New text for the bytes `from..to` of a file's text, whose lines end in
/// `\n`; the new code itself is `code` of it.
struct Edit {
    from: usize,
    to: usize,
    text: String,
    code: (usize, usize),
    /// Which change it is of.
    of: usize,
}

/// A file and its changes.
struct File {
    path: String,
    /// How answers name it.
    name: String,
    /// `None` for a new one.
    raw: Option<String>,
    text: String,
    edits: Vec<Edit>,
}

/// `kavach edit -`: the changes in `input`, each after a line
/// `>>> replace orders.total_paid`, and `>>> end` after the last.
pub fn changes(input: &str) -> Result<Vec<Change>, String> {
    let mut out: Vec<Change> = Vec::new();
    for line in input.split_inclusive('\n') {
        let head = line.strip_prefix(">>> ").and_then(|l| {
            let (op, place) = l.trim().split_once(' ')?;
            Some((Op::named(op)?, place.trim().to_string()))
        });
        match (head, out.last_mut()) {
            (Some((op, place)), _) => out.push(Change {
                op,
                place,
                code: String::new(),
            }),
            (None, Some(last)) => last.code += line,
            (None, None) if line.trim().is_empty() => {}
            (None, None) => {
                return Err(format!(
                    "`{}` is before any change: start each with a line such as `>>> replace orders.total_paid`",
                    line.trim()
                ));
            }
        }
    }
    let Some(last) = out.last_mut() else {
        return Err(
            "no changes: start each with a line such as `>>> replace orders.total_paid`".into(),
        );
    };
    // Input cut off half way must not pass for the whole of it.
    match last.code.trim_end().strip_suffix(">>> end") {
        Some(code) if code.is_empty() || code.ends_with('\n') => last.code = code.to_string(),
        _ => {
            return Err(
                "the last line must be `>>> end`: without it, the input may be cut off".into(),
            );
        }
    }
    Ok(out)
}

/// Makes `changes`, all or none, in the program of `file` or of the
/// current folder: a line for each with its new place. With `save` false
/// they are only shown.
pub fn edit(
    all: &[SourceFile],
    file: Option<&str>,
    changes: &[Change],
    save: bool,
) -> Result<String, String> {
    let (texts, mut out) = plan(all, changes, save)?;
    let left = kavach_lsp::write(file, &texts, save).map_err(|r| r.shown())?;
    if left > 0 {
        let s = if left == 1 { "" } else { "s" };
        out += &format!("{left} error{s} left in the program\n");
    }
    Ok(out)
}

/// The new texts `changes` make, not checked yet, and what to answer once
/// they are saved.
pub fn plan(
    all: &[SourceFile],
    changes: &[Change],
    save: bool,
) -> Result<(Vec<NewText>, String), String> {
    let mut files: Vec<File> = Vec::new();
    for (of, change) in changes.iter().enumerate() {
        let code = change.code.replace("\r\n", "\n");
        if change.op != Op::Delete && code.trim().is_empty() {
            return Err(format!(
                "error: no code to put there for `{}`: give it on standard input\n",
                change.place
            ));
        }
        one(all, change, &code, of, &mut files).map_err(|e| format!("error: {e}\n"))?;
    }
    let mut texts = Vec::new();
    let mut shown = vec![String::new(); changes.len()];
    for f in &mut files {
        // Those at one place stay in the order they were given.
        f.edits.sort_by_key(|e| (e.from, e.to));
        for pair in f.edits.windows(2) {
            if pair[1].from < pair[0].to {
                return Err(format!(
                    "error: `{}` and `{}` change the same lines: make them one change\n",
                    changes[pair[0].of].place, changes[pair[1].of].place
                ));
            }
        }
        texts.push(NewText {
            path: f.path.clone(),
            before: f.raw.clone(),
            text: new_raw(f),
        });
        for (of, line) in saved(f, save) {
            shown[of] = line;
        }
    }
    Ok((texts, shown.concat()))
}

/// Adds the edit `change` asks for to its file in `files`.
fn one(
    all: &[SourceFile],
    change: &Change,
    code: &str,
    of: usize,
    files: &mut Vec<File>,
) -> Result<(), String> {
    let asked = &change.place;
    if change.op == Op::Replace && asked.ends_with(".kav") && !Path::new(asked).exists() {
        if files.iter().any(|f| f.path == *asked) {
            return Err(format!("`{asked}` is made twice"));
        }
        let text = ended(code);
        files.push(File {
            path: asked.clone(),
            name: asked.clone(),
            raw: None,
            text: String::new(),
            edits: vec![Edit {
                from: 0,
                to: 0,
                code: (0, text.len()),
                text,
                of,
            }],
        });
        return Ok(());
    }
    let mut found = places(all, asked)?;
    let place = match (found.len(), Path::new(asked).is_dir()) {
        (1, false) => found.remove(0),
        _ => {
            return Err(format!(
                "`{asked}` is a folder: name one file, or a part of one"
            ));
        }
    };
    let mut edit = match &place.what {
        What::File => for_file(change.op, &place, code)?,
        What::Lines => {
            marked(asked, &place)?;
            for_lines(change.op, &place, code)
        }
        What::Named {
            full,
            part,
            inner,
            shares,
        } => {
            if *shares && matches!(part, Part::Whole | Part::Doc) {
                return Err(format!(
                    "`{full}` has other code on its line: change what holds it, or the line itself"
                ));
            }
            match part {
                Part::Whole => for_whole(change.op, &place, full, *inner, code)?,
                _ => for_part(change.op, &place, *part, code)?,
            }
        }
    };
    edit.of = of;
    match files.iter_mut().find(|f| f.path == place.path) {
        Some(f) => f.edits.push(edit),
        None => files.push(File {
            raw: Some(
                std::fs::read_to_string(&place.path)
                    .map_err(|e| format!("can't read {}: {e}", place.path))?,
            ),
            path: place.path,
            name: place.file,
            text: place.text.to_string(),
            edits: vec![edit],
        }),
    }
    Ok(())
}

/// Refused when the lines aren't those that were read: their mark says so.
fn marked(asked: &str, place: &Place) -> Result<(), String> {
    let now = place.shown();
    let mark = asked.split_once('#').map(|(_, m)| m);
    if mark.is_some_and(|m| now.ends_with(&format!("#{m}"))) {
        return Ok(());
    }
    let why = match mark {
        Some(_) => "these lines changed since they were read",
        None => "lines need the mark `kavach read` gives, so that no others are changed",
    };
    Err(format!(
        "{why}; now:\n{now}\n{}",
        place.code().trim_end_matches('\n')
    ))
}

/// `text` with a line end at its end.
fn ended(text: &str) -> String {
    match text.ends_with('\n') || text.is_empty() {
        true => text.to_string(),
        false => format!("{text}\n"),
    }
}

/// An edit whose text is `before`, `code` and `after`.
fn put(from: usize, to: usize, before: &str, code: &str, after: &str) -> Edit {
    Edit {
        from,
        to,
        code: (before.len(), before.len() + code.len()),
        text: format!("{before}{code}{after}"),
        of: 0,
    }
}

/// What must come before new lines at `at`: the last line may lack its end.
fn line_end(text: &str, at: usize) -> &'static str {
    match at > 0 && !text[..at].ends_with('\n') {
        true => "\n",
        false => "",
    }
}

fn for_file(op: Op, place: &Place, code: &str) -> Result<Edit, String> {
    let end = place.text.len();
    Ok(match op {
        Op::Replace => put(0, end, "", &ended(code), ""),
        Op::Before => put(0, 0, "", &ended(code), ""),
        Op::After => put(end, end, line_end(&place.text, end), &ended(code), ""),
        Op::Delete => {
            return Err(format!(
                "`{}` is a whole file: use `kavach delete`",
                place.file
            ));
        }
    })
}

/// Lines take the code as it is given, its indent too.
fn for_lines(op: Op, place: &Place, code: &str) -> Edit {
    let (from, to) = (place.from, place.to);
    match op {
        Op::Replace => put(from, to, "", &ended(code), ""),
        Op::Before => put(from, from, "", &ended(code), ""),
        Op::After => put(to, to, line_end(&place.text, to), &ended(code), ""),
        Op::Delete => put(from, to, "", "", ""),
    }
}

/// A declaration, alone on its lines; the code gets its indent.
fn for_whole(op: Op, place: &Place, full: &str, inner: bool, code: &str) -> Result<Edit, String> {
    let text = &place.text;
    let old = place.code();
    let indent = &old[..old.len() - old.trim_start().len()];
    let start = place.from;
    // After the comment and the line end that follow it.
    let end = text[place.to..]
        .find('\n')
        .map_or(text.len(), |i| place.to + i + 1);
    let new = indented(code, indent);
    let comment = new.lines().all(|l| l.trim_start().starts_with("//"));
    let apart = !comment && !inner && (old.trim().contains('\n') || new.contains('\n'));
    let gap = if apart { "\n" } else { "" };
    Ok(match op {
        Op::Replace => {
            let name = full.rsplit('.').next().unwrap_or(full);
            let has = match inner {
                false => declares(&new, name),
                true => new.contains(name),
            };
            if !has {
                return Err(format!(
                    "the new code doesn't declare `{name}`: to give it another name, use `kavach rename`"
                ));
            }
            let from = start + indent.len();
            // Its doc comment stays, unless the code has one.
            let from = match new.starts_with("///") {
                true => from,
                false => after_docs(text, from, place.to),
            };
            put(from, place.to, "", &new, "")
        }
        Op::Before => {
            let above = text[..start].lines().next_back().unwrap_or("");
            let before = match clear(above) || comment {
                true => indent.to_string(),
                false => format!("{gap}{indent}"),
            };
            put(start, start, &before, &new, &format!("\n{gap}"))
        }
        Op::After => {
            let below = text[end..].lines().next().unwrap_or("");
            let after = if clear(below) {
                "\n"
            } else {
                &format!("\n{gap}")
            };
            let before = format!("{}{gap}{indent}", line_end(text, end));
            put(end, end, &before, &new, after)
        }
        Op::Delete => {
            // One of the blank lines around it goes too.
            let blank_before = start == 0 || text[..start].ends_with("\n\n");
            let next = text[end..].split_inclusive('\n').next().unwrap_or("");
            let (mut from, mut to) = (start, end);
            if blank_before && !next.is_empty() && next.trim().is_empty() {
                to += next.len();
            } else if start > 0 && blank_before && (next.is_empty() || next.trim() == "}") {
                from -= 1;
            }
            // The last variant of several takes the `|` before it along.
            let above = text[..start].trim_end();
            if inner && above.ends_with('|') && !old.trim_end().ends_with('|') {
                from = above.trim_end_matches('|').trim_end().len();
                to = place.to;
            }
            put(from, to, "", "", "")
        }
    })
}

/// Whether a declaration needs no blank line on the side of `line`.
fn clear(line: &str) -> bool {
    let line = line.trim();
    line.is_empty() || line == "}" || line.ends_with('{') || line.starts_with("//")
}

/// A doc comment, a signature or a body.
fn for_part(op: Op, place: &Place, part: Part, code: &str) -> Result<Edit, String> {
    let text = &place.text;
    let line = text[..place.from].rfind('\n').map_or(0, |i| i + 1);
    let line = &text[line..];
    let indent = &line[..line.len() - line.trim_start().len()];
    let from = place.from + (place.code().len() - place.code().trim_start().len());
    let new = indented(code, indent);
    match (op, part) {
        (Op::Replace, Part::Doc) if !new.lines().all(|l| l.trim_start().starts_with("///")) => {
            Err("each line of a doc comment starts with `///`".into())
        }
        (Op::Replace, Part::Body) if !new.starts_with('{') => {
            Err("a body starts with its `{`".into())
        }
        (Op::Replace, _) => Ok(put(from, place.to, "", &new, "")),
        (Op::Delete, Part::Doc) => {
            let to = text[place.to..]
                .find('\n')
                .map_or(text.len(), |i| place.to + i + 1);
            Ok(put(place.from, to, "", "", ""))
        }
        _ => Err(
            "only `replace` changes a signature or a body, and `delete` a doc comment too: \
             use the declaration's own name"
                .into(),
        ),
    }
}

/// The file's new text with its own line ends; nothing else in it changes.
fn new_raw(f: &File) -> String {
    let Some(raw) = &f.raw else {
        return f.edits.iter().map(|e| e.text.as_str()).collect();
    };
    // Where in `text` the line ends are that `raw` has a `\r` before.
    let mut returns = Vec::new();
    for (at, _) in raw.match_indices("\r\n") {
        returns.push(at - returns.len());
    }
    let raw_at = |at: usize| at + returns.partition_point(|r| *r < at);
    let mut out = String::new();
    let mut last = 0;
    for e in &f.edits {
        out += &raw[last..raw_at(e.from)];
        match returns.is_empty() {
            true => out += &e.text,
            false => out += &e.text.replace('\n', "\r\n"),
        }
        last = raw_at(e.to);
    }
    out + &raw[last..]
}

/// `saved orders:40-83#91bc` for each edit, by its change; when nothing is
/// saved, the lines that would go and come.
fn saved(f: &File, save: bool) -> Vec<(usize, String)> {
    let mut text = String::new();
    let mut last = 0;
    let mut at = Vec::new();
    for e in &f.edits {
        text += &f.text[last..e.from];
        at.push((text.len() + e.code.0, text.len() + e.code.1));
        text += &e.text;
        last = e.to;
    }
    text += &f.text[last..];
    let text: std::rc::Rc<str> = text.into();
    let line = |(e, (from, to)): (&Edit, (usize, usize))| {
        let start = text[..from].rfind('\n').map_or(0, |i| i + 1);
        let from = match text[start..from].trim().is_empty() {
            true => start,
            false => from,
        };
        let place = Place {
            file: f.name.clone(),
            text: std::rc::Rc::clone(&text),
            from,
            to,
            broken: false,
            path: f.path.clone(),
            what: What::Lines,
        };
        let shown = match e.code.0 == e.code.1 {
            true => f.name.clone(),
            false => place.shown(),
        };
        if save {
            return (e.of, format!("saved {shown}\n"));
        }
        let mut out = format!("would save {shown}\n");
        // The first line of each with the indent it keeps.
        let start = f.text[..e.from].rfind('\n').map_or(0, |i| i + 1);
        let indent = &f.text[start..e.from];
        for (sign, code) in [('-', &f.text[e.from..e.to]), ('+', &e.text)] {
            for (i, l) in code.lines().enumerate() {
                let indent = if i == 0 { indent } else { "" };
                out += &format!("{sign}{indent}{l}\n");
            }
        }
        (e.of, out)
    };
    f.edits.iter().zip(at).map(line).collect()
}
