// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach rename` and `kavach edit` (spec 13.5): changes named by the
//! declaration they change, in every program of the workspace. Each is
//! compiled before it is saved, and one that adds an error is not saved.

mod adders;
mod arguments;
mod arrive;
mod brought;
mod declared;
mod deletes;
mod edits;
mod follow;
mod item_text;
mod locals;
mod moves;
mod own_files;
mod params;
mod programs;
mod related;
mod relocate;
mod saved;
mod shifted;
mod uses;
mod written;

pub(crate) use edits::{field_at, renames};
pub(crate) use related::captured;

use crate::at_once::each;
use crate::navigate::same_file;
pub use declared::{Declared, declared_in};
pub use deletes::delete_files;
pub use edits::{declares, field_end, indented};
use kavach_ast::Span;
use kavach_driver::Compiled;
pub use moves::{Moved, move_files};
pub use params::{add_param, remove_param};
use programs::{Program, compared, programs};
pub use relocate::move_declaration;
pub use saved::undo_interrupted;
use std::collections::BTreeMap;
use std::path::Path;
pub use uses::{Use, Uses, full as full_path, uses};
pub use written::{NewText, top_folder, write};

/// Why nothing was changed.
#[derive(Debug, PartialEq)]
pub enum Refused {
    /// What the caller asked for can't be done.
    Asked(String),
    /// The program with the change in it doesn't compile: its new errors,
    /// rendered for a terminal.
    Breaks(String),
}

/// How many new lines an answer shows.
const MOST_LINES: usize = 50;

/// A change that was saved: each file, and how many places in it changed.
#[derive(Debug, PartialEq)]
pub struct Changed {
    pub files: Vec<(String, usize)>,
    /// For a change that isn't saved: each file's new lines, in the order
    /// of `files`.
    pub lines: Vec<Vec<String>>,
    /// Whether it was saved, not only worked out (`--dry-run`).
    pub saved: bool,
    /// What the change can't see.
    pub notes: Vec<String>,
}

impl Refused {
    /// As the terminal and an AI assistant read it.
    pub fn shown(&self) -> String {
        match self {
            Refused::Asked(why) => format!("error: {why}\n"),
            Refused::Breaks(errors) => {
                format!("{errors}error: nothing was changed: the program would not compile\n")
            }
        }
    }
}

impl Changed {
    /// A line for each file, then the notes.
    pub fn shown(&self) -> String {
        let mut out = String::new();
        let mut left = MOST_LINES;
        for (i, (file, places)) in self.files.iter().enumerate() {
            let s = if *places == 1 { "" } else { "s" };
            let would = if self.saved { "" } else { "would make " };
            out += &format!("{file}: {would}{places} change{s}\n");
            let lines = self.lines.get(i).into_iter().flatten();
            for line in lines.clone().take(left) {
                out += &format!("  {line}\n");
            }
            left = left.saturating_sub(lines.count());
        }
        let all: usize = self.lines.iter().map(Vec::len).sum();
        if all > MOST_LINES {
            out += &format!("{} more lines\n", all - MOST_LINES);
        }
        for note in &self.notes {
            out += &format!("note: {note}\n");
        }
        out
    }
}

/// New text for the bytes `from..to` of a file.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Edit {
    from: usize,
    to: usize,
    text: String,
}

/// The edits of each file, by its path as the messages name it.
type Edits = BTreeMap<String, Vec<Edit>>;

/// The edits of the file at `path`: two programs may write one file's path
/// in two ways.
fn list_of<'e, E>(edits: &'e mut BTreeMap<String, Vec<E>>, path: &str) -> &'e mut Vec<E> {
    let known = edits.keys().find(|known| same_file(known, path)).cloned();
    edits
        .entry(known.unwrap_or_else(|| path.to_string()))
        .or_default()
}

/// `kavach rename <name> <new>`: the declaration `name` and every use of
/// it, in the project's workspace or in the program at `file`.
pub fn rename(file: Option<&str>, name: &str, new: &str, write: bool) -> Result<Changed, Refused> {
    let word = name.rsplit('.').next().unwrap_or(name);
    let word = locals::with_line(word).0;
    let programs = programs::programs_with(file, &[word, new])?;
    let (home, target) = find(&programs, name)?;
    let old = target.simple().to_string();
    if old == new {
        return Err(Refused::Asked(format!("`{name}` is already named `{new}`")));
    }
    if let Some(why) = crate::rename::unfit(new, target.is_type) {
        return Err(Refused::Asked(why));
    }
    unclear(&programs[home].compiled, &target, new)?;
    let (path, at) = place(&programs[home].compiled, target.name);
    let taken = || {
        Refused::Asked(format!(
            "`{new}` is already the name of something else where `{name}` is used: pick another name"
        ))
    };
    let mut edits = Edits::new();
    let mut uses = Vec::new();
    for p in &programs {
        let c = &p.compiled;
        let Some(span) = here(c, &path, at) else {
            uses.push(Vec::new());
            continue;
        };
        if captured(c, span, new) {
            return Err(taken());
        }
        let found = renames(c, span, &old, new);
        for (from, gone, text) in &found {
            let (path, from) = place(c, Span::new(*from as usize, *from as usize));
            let edit = Edit {
                from,
                to: from + gone,
                text: text.clone(),
            };
            list_of(&mut edits, &path).push(edit);
        }
        uses.push(found);
    }
    let after = checked(&programs, &mut edits)?;
    for ((p, now), found) in programs.iter().zip(&after).zip(&uses) {
        let mut changed: Vec<(usize, usize, usize)> = Vec::new();
        for (at, gone, text) in found {
            // In `amount: new` the variable comes after the field's name.
            let field = text.find(&format!(": {new}")).filter(|_| *gone > 0);
            let before = field.map_or(0, |i| i + ": ".len());
            if before > 0 {
                changed.push((*at as usize, 0, before));
            }
            changed.push((*at as usize, *gone, text.len() - before));
        }
        if let Some(now) = now
            && !crate::kept::same_everywhere(&p.compiled, &changed, now)
        {
            return Err(taken());
        }
    }
    let c = &programs[home].compiled;
    let mut changed = save(&programs, edits, write)?;
    changed.notes.extend(programs::left_apart(&programs, &old));
    if target.in_json && c.resolution.modules.iter().any(|m| m.name == "std.json") {
        changed.notes.push(format!(
            "JSON the program reads and writes now has the key `{new}`: write `as \"{old}\"` after its type to keep `{old}` (spec 2.12)"
        ));
    }
    Ok(changed)
}

/// Refused at once, as the program's own errors would be many: something
/// beside `target` is named `new` already, or a type that answers for its
/// interface's method has a field of that method's name.
fn unclear(c: &Compiled, target: &Declared, new: &str) -> Result<(), Refused> {
    let old = target.simple();
    let all = declared::all(c);
    let answers = related::related(c, target.name.start, old).declared;
    let renamed = all.iter().filter(|d| answers.contains(&d.name));
    for one in renamed.chain([target]) {
        let holder = one.full.strip_suffix(one.simple()).unwrap_or("");
        let beside = |d: &&Declared| d.full.strip_prefix(holder) == Some(new);
        if let Some(d) = all.iter().find(beside) {
            return Err(Refused::Asked(format!(
                "`{}` is declared already: pick another name",
                d.full
            )));
        }
        if all.iter().any(|d| d.full == one.full && d.name != one.name) {
            return Err(Refused::Asked(format!(
                "`{}` is a field and a method: rename the field first",
                one.full
            )));
        }
    }
    Ok(())
}

/// `kavach edit add-field <Type> "<field>"`: `field` after the type's
/// other fields.
pub fn add_field(
    file: Option<&str>,
    name: &str,
    field: &str,
    write: bool,
) -> Result<Changed, Refused> {
    let programs = programs(file)?;
    let (home, target) = find(&programs, name)?;
    let c = &programs[home].compiled;
    let edit = edits::new_field(c, &target, field).map_err(Refused::Asked)?;
    one(&programs, c, target.name, edit, write)
}

/// `kavach fix file:line --option N` (spec 11.10): `text` in place of the
/// bytes `from..to` of the file at `file`.
pub fn change(file: &str, from: usize, to: usize, text: &str) -> Result<Changed, Refused> {
    let programs = programs(Some(file))?;
    let mut here = programs.iter().map(|p| &p.compiled);
    let found = here.find_map(|c| Some((c, c.files.iter().find(|f| same_file(&f.path, file))?)));
    let Some((c, f)) = found else {
        return Err(Refused::Asked(format!("{file} is in no program here")));
    };
    let base = f.start as usize;
    let edit = Edit {
        from: base + from,
        to: base + to,
        text: text.to_string(),
    };
    one(
        &programs,
        c,
        Span::new(base + from, base + from),
        edit,
        true,
    )
}

/// Saves `edit`, when `write` says so, whose bytes are the combined source's, in the file that
/// holds `near`.
fn one(
    programs: &[Program],
    c: &Compiled,
    near: Span,
    edit: Edit,
    write: bool,
) -> Result<Changed, Refused> {
    let (path, at) = place(c, near);
    let base = near.start as usize - at;
    // The new lines end as the file's own do.
    let text = match crate::navigate::file_text(c, near.start).0.contains("\r\n") {
        true => edit.text.replace('\n', "\r\n"),
        false => edit.text,
    };
    let edit = Edit {
        from: edit.from - base,
        to: edit.to - base,
        text,
    };
    let mut edits = Edits::from([(path, vec![edit])]);
    checked(programs, &mut edits)?;
    save(programs, edits, write)
}

/// The one declaration `name` names in the programs' own files, and the
/// program it is in.
fn find(programs: &[Program], name: &str) -> Result<(usize, Declared), Refused> {
    let mut found: Vec<(usize, Declared)> = Vec::new();
    for (i, p) in programs.iter().enumerate() {
        let all = declared::all(&p.compiled).into_iter();
        found.extend(
            all.filter(|d| is_called(&p.compiled, d, name))
                .map(|d| (i, d)),
        );
    }
    // A whole name means that one, also when it ends another (spec 13.13).
    if found.iter().any(|(_, d)| d.full == name) {
        found.retain(|(_, d)| d.full == name);
    }
    let many: Vec<String> = found.iter().map(|(_, d)| format!("`{}`", d.full)).collect();
    if found.is_empty() {
        for (i, p) in programs.iter().enumerate() {
            if let Some(variable) = locals::find(&p.compiled, name)? {
                return Ok((i, variable));
            }
        }
    }
    match found.len() {
        1 => Ok(found.remove(0)),
        0 => Err(nothing_named(programs, name)),
        _ => Err(Refused::Asked(format!(
            "`{name}` could be {}: write which",
            many.join(" or ")
        ))),
    }
}

/// Whether `name` is the name of `d`; `orders.test.total` is the one in the
/// test file of `orders`, as `find` writes it.
fn is_called(c: &Compiled, d: &Declared, name: &str) -> bool {
    d.is_named(name)
        || name.contains(".test.")
            && d.is_named(&name.replacen(".test.", ".", 1))
            && place(c, d.name).0.ends_with(".test.kav")
}

/// Says that `name` names nothing, and which names end as it does.
fn nothing_named(programs: &[Program], name: &str) -> Refused {
    let last = name.rsplit('.').next().unwrap_or(name);
    let near: Vec<String> = (programs.iter())
        .flat_map(|p| declared::all(&p.compiled))
        .filter(|d| d.simple() == last)
        .map(|d| format!("`{}`", d.full))
        .collect();
    let hint = match near.is_empty() {
        true => String::new(),
        false => format!("; did you mean {}?", near.join(" or ")),
    };
    Refused::Asked(format!("nothing named `{name}` is declared here{hint}"))
}

/// The file `span` starts in, and where in it.
fn place(c: &Compiled, span: Span) -> (String, usize) {
    let (path, at) = crate::navigate::local(c, span.start).unwrap_or(("", span.start));
    (path.to_string(), at as usize)
}

/// Where byte `at` of the file at `path` is in `c`, if it has that file.
fn here(c: &Compiled, path: &str, at: usize) -> Option<u32> {
    let file = c.files.iter().find(|f| same_file(&f.path, path))?;
    Some(file.start + at as u32)
}

/// The programs with `edits` made, compiled, `None` for one without an
/// edit; refused when one then has an error it had not. The edits are put
/// in order, each once.
fn checked(programs: &[Program], edits: &mut Edits) -> Result<Vec<Option<Compiled>>, Refused> {
    for list in edits.values_mut() {
        list.sort();
        list.dedup();
    }
    let after = each(programs, programs::PROGRAMS, |p| {
        let mut sources = p.sources.clone();
        let mut changed = false;
        for s in &mut sources {
            if let Some((_, list)) = edits.iter().find(|(path, _)| same_file(path, &s.path)) {
                s.text = apply(&s.text, list);
                changed = true;
            }
        }
        if !changed {
            return Ok(None);
        }
        let after = programs::compile(sources, &p.options);
        compared(&p.compiled, after, &[]).map(Some)
    });
    after.into_iter().collect()
}

fn apply(text: &str, edits: &[Edit]) -> String {
    let mut out = text.to_string();
    for e in edits.iter().rev() {
        out.replace_range(e.from..e.to, &e.text);
    }
    out
}

/// The lines of `new`, a file's text after `edits`, that they changed, each
/// with its number; where text was only taken out, the line it was in.
fn new_lines(new: &str, edits: &[Edit]) -> Vec<String> {
    let mut changed = std::collections::BTreeSet::new();
    let mut moved = 0_isize;
    for e in edits {
        let from = e.from.saturating_add_signed(moved);
        let first = new[..from].matches('\n').count();
        // Text on lines of its own starts after the line before it.
        let own = usize::from(e.text.trim_start_matches('\r').starts_with('\n'));
        let added = e.text.trim_end().matches('\n').count();
        changed.extend(first + own..=first + added);
        moved += e.text.len() as isize - (e.to - e.from) as isize;
    }
    let lines = new.lines().enumerate();
    let lines = lines.filter(|(i, l)| changed.contains(i) && !l.trim().is_empty());
    lines
        .map(|(i, l)| format!("{}: {}", i + 1, l.trim()))
        .collect()
}

/// `path` as the answers write it, the same on every system.
fn shown(path: &str) -> String {
    kavach_driver::display_path(path).replace('\\', "/")
}

/// Writes the changed files, all or none, when `write` says so.
fn save(programs: &[Program], edits: Edits, write: bool) -> Result<Changed, Refused> {
    let mut files = Vec::new();
    let mut swaps = Vec::new();
    for (path, list) in edits {
        let source = (programs.iter().flat_map(|p| &p.sources)).find(|s| s.path == path);
        let Some(source) = source else { continue };
        let after = apply(&source.text, &list);
        let lines = match write {
            true => Vec::new(),
            false => new_lines(&after, &list),
        };
        swaps.push(saved::Swap {
            path: written::really_at(Path::new(&path)),
            before: Some(source.text.clone()),
            after: Some(after),
        });
        files.push(((shown(&path), list.len()), lines));
    }
    files.sort();
    let (files, lines) = files.into_iter().unzip();
    if let Some(first) = swaps.first().filter(|_| write) {
        let top = top_folder(first.path.to_str())?;
        let change = saved::Change {
            swaps,
            ..Default::default()
        };
        saved::save(&top, &change).map_err(Refused::Asked)?;
    }
    Ok(Changed {
        files,
        lines,
        saved: write,
        notes: Vec::new(),
    })
}
