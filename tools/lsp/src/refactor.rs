// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach rename` and `kavach edit` (spec 13.5): changes named by the
//! declaration they change, in every program of the workspace. Each is
//! compiled before it is saved, and one that adds an error is not saved.

mod declared;
mod edits;
mod related;
mod saved;
mod written;

pub(crate) use edits::{field_at, renames};
pub(crate) use related::captured;

use crate::diagnostics::with_method_calls;
use crate::navigate::same_file;
pub use declared::{Declared, declared_in};
pub use edits::{declares, indented};
use kavach_ast::Span;
use kavach_driver::{Compiled, Layout, Options, Part, Severity, Source};
pub use saved::undo_interrupted;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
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

/// A change that was saved: each file, and how many places in it changed.
#[derive(Debug, PartialEq)]
pub struct Changed {
    pub files: Vec<(String, usize)>,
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
        for (file, places) in &self.files {
            let s = if *places == 1 { "" } else { "s" };
            out += &format!("{file}: {places} change{s}\n");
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

/// One program of the workspace: its files, and what the compiler made of
/// them.
struct Program {
    sources: Vec<Source>,
    options: Options,
    /// Its project's folder.
    root: Option<PathBuf>,
    compiled: Compiled,
}

/// `kavach rename <name> <new>`: the declaration `name` and every use of
/// it, in the project's workspace or in the program at `file`.
pub fn rename(file: Option<&str>, name: &str, new: &str) -> Result<Changed, Refused> {
    let programs = programs(file)?;
    for p in &programs {
        if p.compiled.has_errors() {
            return Err(Refused::Asked(format!(
                "the program has errors, so not every use can be found: fix them first\n{}",
                p.compiled.render()
            )));
        }
    }
    let (home, target) = find(&programs, name)?;
    let old = target.simple().to_string();
    if old == new {
        return Err(Refused::Asked(format!("`{name}` is already named `{new}`")));
    }
    if let Some(why) = crate::rename::unfit(new, target.is_type) {
        return Err(Refused::Asked(why));
    }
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
            edits.entry(path).or_default().push(edit);
        }
        uses.push(found);
    }
    let after = checked(&programs, &mut edits)?;
    for ((p, now), found) in programs.iter().zip(&after).zip(&uses) {
        let changed: Vec<(usize, usize, usize)> = (found.iter())
            .map(|(at, gone, text)| (*at as usize, *gone, text.len()))
            .collect();
        if !crate::kept::same_everywhere(&p.compiled, &changed, now) {
            return Err(taken());
        }
    }
    let c = &programs[home].compiled;
    let mut changed = save(&programs, edits)?;
    if target.in_json && c.resolution.modules.iter().any(|m| m.name == "std.json") {
        changed.notes.push(format!(
            "JSON the program reads and writes now has the key `{new}`: write `as \"{old}\"` after its type to keep `{old}` (spec 2.12)"
        ));
    }
    Ok(changed)
}

/// `kavach edit add-field <Type> "<field>"`: `field` after the type's
/// other fields.
pub fn add_field(file: Option<&str>, name: &str, field: &str) -> Result<Changed, Refused> {
    let programs = programs(file)?;
    let (home, target) = find(&programs, name)?;
    let c = &programs[home].compiled;
    let edit = edits::new_field(c, &target, field).map_err(Refused::Asked)?;
    one(&programs, c, target.name, edit)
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
    one(&programs, c, Span::new(base + from, base + from), edit)
}

/// Saves `edit`, whose bytes are the combined source's, in the file that
/// holds `near`.
fn one(programs: &[Program], c: &Compiled, near: Span, edit: Edit) -> Result<Changed, Refused> {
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
    save(programs, edits)
}

/// The programs the change can touch: those of the project of `file`, or
/// of the current folder, and of its workspace's other members; `file`
/// alone in no project.
fn programs(file: Option<&str>) -> Result<Vec<Program>, Refused> {
    let from = match file {
        Some(f) => {
            std::fs::canonicalize(f).map_err(|e| Refused::Asked(format!("can't read {f}: {e}")))?
        }
        None => std::env::current_dir().map_err(|e| Refused::Asked(e.to_string()))?,
    };
    // A file beside a project's source folder is a program of its own.
    let root = (from.ancestors().find(|d| d.join("kavach.toml").is_file())).filter(|root| {
        file.is_none() || Layout::of(root).map_or(true, |l| l.holds(&from) || l.holds_story(&from))
    });
    let Some(root) = root else {
        let Some(file) = file else {
            return Err(Refused::Asked(
                "no project here: run it inside one, or name the file last, as in `kavach rename total sum shop.kav`".into(),
            ));
        };
        let text = std::fs::read_to_string(file)
            .map_err(|e| Refused::Asked(format!("can't read {file}: {e}")))?;
        let sources = vec![Source::single(file, &text)];
        return Ok(vec![program(sources, Options::default(), None)]);
    };
    let home = kavach_driver::workspace::home(root);
    let mut roots = vec![home.clone()];
    roots.extend(kavach_driver::workspace::members(&home).map_err(Refused::Asked)?);
    if !roots.iter().any(|r| r == root) {
        roots.push(root.to_path_buf());
    }
    let mut out = Vec::new();
    for root in roots {
        let layout = Layout::of(&root).map_err(Refused::Asked)?;
        let entry = shown(layout.entry());
        // The root of a workspace may be no package itself.
        let Some(sources) = kavach_driver::sources_for(&entry, Part::Tests) else {
            continue;
        };
        let options = kavach_pipeline::options(&entry).map_err(Refused::Asked)?;
        out.push(program(sources, options, Some(root)));
    }
    if out.is_empty() {
        return Err(Refused::Asked(format!(
            "no program in {}: it has no main file and no library",
            home.display()
        )));
    }
    Ok(out)
}

/// `path` from the current folder, when it is below it.
fn shown(path: &Path) -> PathBuf {
    let here = std::env::current_dir().unwrap_or_default();
    path.strip_prefix(&here).unwrap_or(path).to_path_buf()
}

fn program(sources: Vec<Source>, options: Options, root: Option<PathBuf>) -> Program {
    Program {
        compiled: compile(sources.clone(), &options),
        sources,
        options,
        root,
    }
}

fn compile(sources: Vec<Source>, options: &Options) -> Compiled {
    with_method_calls(kavach_pipeline::check_sources(sources, options.clone()))
}

/// The one declaration `name` names in the programs' own files, and the
/// program it is in.
fn find(programs: &[Program], name: &str) -> Result<(usize, Declared), Refused> {
    let mut found: Vec<(usize, Declared)> = Vec::new();
    let mut known = Vec::new();
    for (i, p) in programs.iter().enumerate() {
        for d in declared::all(&p.compiled) {
            if d.is_named(name) {
                found.push((i, d));
            } else {
                known.push(d);
            }
        }
    }
    let many: Vec<String> = found.iter().map(|(_, d)| format!("`{}`", d.full)).collect();
    match found.len() {
        1 => Ok(found.remove(0)),
        0 => {
            let last = name.rsplit('.').next().unwrap_or(name);
            let near: Vec<String> = (known.iter())
                .filter(|d| d.simple() == last)
                .map(|d| format!("`{}`", d.full))
                .collect();
            let hint = match near.is_empty() {
                true => String::new(),
                false => format!("; did you mean {}?", near.join(" or ")),
            };
            Err(Refused::Asked(format!(
                "nothing named `{name}` is declared here{hint}"
            )))
        }
        _ => Err(Refused::Asked(format!(
            "`{name}` could be {}: write which",
            many.join(" or ")
        ))),
    }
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

/// The programs with `edits` made, compiled; refused when one then has an
/// error it had not. The edits are put in order, each once.
fn checked(programs: &[Program], edits: &mut Edits) -> Result<Vec<Compiled>, Refused> {
    for list in edits.values_mut() {
        list.sort();
        list.dedup();
    }
    let mut out = Vec::new();
    for p in programs {
        let mut sources = p.sources.clone();
        for s in &mut sources {
            if let Some((_, list)) = edits.iter().find(|(path, _)| same_file(path, &s.path)) {
                s.text = apply(&s.text, list);
            }
        }
        out.push(compared(p, sources, &[])?.0);
    }
    Ok(out)
}

/// The code of a syntax error's message.
const SYNTAX: &str = "syntax";

/// The program `p` with `sources` in place of its files, and how many
/// errors it has; refused when `p` had not one of them. A syntax error of
/// `p` may have hidden others: then only those in the new code of `texts`,
/// and in its syntax, count.
fn compared(
    p: &Program,
    sources: Vec<Source>,
    texts: &[NewText],
) -> Result<(Compiled, usize), Refused> {
    let mut after = compile(sources, &p.options);
    // The same mistake may be worded another way beside the new code.
    let mistake =
        |c: &Compiled, m: &kavach_driver::Message| (m.code, m.span.text(&c.src).to_string());
    let mut before: Vec<(&str, String)> = (p.compiled.messages.iter())
        .filter(|m| m.severity == Severity::Error)
        .map(|m| mistake(&p.compiled, m))
        .collect();
    let mut found = std::mem::take(&mut after.messages);
    let hiding = !texts.is_empty() && before.iter().any(|(code, _)| *code == SYNTAX);
    let errors = (found.iter().filter(|m| m.severity == Severity::Error)).count();
    found.retain(|m| {
        let had = before.iter().position(|b| *b == mistake(&after, m));
        if let Some(i) = had {
            before.remove(i);
        }
        let counts = !hiding || m.code == SYNTAX || {
            let (path, at) = place(&after, m.span);
            texts.iter().any(|t| t.is_new(&path, at))
        };
        m.severity == Severity::Error && had.is_none() && counts
    });
    after.messages = found;
    match after.messages.is_empty() {
        true => Ok((after, errors)),
        false => Err(Refused::Breaks(after.render())),
    }
}

fn apply(text: &str, edits: &[Edit]) -> String {
    let mut out = text.to_string();
    for e in edits.iter().rev() {
        out.replace_range(e.from..e.to, &e.text);
    }
    out
}

/// Writes the changed files, all or none.
fn save(programs: &[Program], edits: Edits) -> Result<Changed, Refused> {
    let mut files = Vec::new();
    let mut swaps = Vec::new();
    for (path, list) in edits {
        let source = (programs.iter().flat_map(|p| &p.sources)).find(|s| s.path == path);
        let Some(source) = source else { continue };
        swaps.push(saved::Swap {
            path: written::really_at(Path::new(&path)),
            before: Some(source.text.clone()),
            after: Some(apply(&source.text, &list)),
        });
        files.push((
            kavach_driver::display_path(&path).replace('\\', "/"),
            list.len(),
        ));
    }
    if let Some(first) = swaps.first() {
        let top = top_folder(first.path.to_str())?;
        saved::save(&top, &swaps).map_err(Refused::Asked)?;
    }
    Ok(Changed {
        files,
        notes: Vec::new(),
    })
}
