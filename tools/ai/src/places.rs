// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Places (spec 13.13): the parts of a program a command names, found from
//! the files' syntax alone, so a file with errors has them too.

use crate::files::{SourceFile, shown};
use kavach_lsp::{Declared, declared_in};
use std::path::{Path, PathBuf};
use std::rc::Rc;

/// A part of one file.
#[derive(Clone, Debug)]
pub struct Place {
    /// How answers name its file: by its module, or by its path when
    /// several files have that module.
    pub file: String,
    /// The file's text, its lines ending in `\n`.
    pub text: Rc<str>,
    /// Its bytes in `text`.
    pub from: usize,
    pub to: usize,
    /// Whether the file has syntax errors.
    pub broken: bool,
    /// Its file's path, as `SourceFile::path`.
    pub path: String,
    pub what: What,
}

/// What a place names.
#[derive(Clone, Debug, PartialEq)]
pub enum What {
    File,
    Lines,
    /// A declaration, by its full name, or a part of one.
    Named {
        full: String,
        part: Part,
        /// Whether it is a field, a variant or a parameter.
        inner: bool,
        /// Whether other code is on its lines too.
        shares: bool,
    },
}

/// Which part of a declaration a place names.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Part {
    Whole,
    Doc,
    Signature,
    Body,
}

impl Place {
    /// Its first and last line, from 1; an empty file's are 1 and 0.
    pub fn lines(&self) -> (usize, usize) {
        let first = self.text[..self.from].matches('\n').count() + 1;
        let code = self.code();
        let code = code.strip_suffix('\n').unwrap_or(code);
        match self.code().is_empty() {
            true => (first, first - 1),
            false => (first, first + code.matches('\n').count()),
        }
    }

    pub fn code(&self) -> &str {
        &self.text[self.from..self.to]
    }

    /// `orders:12-14#a3f1`: the file, the lines, and the mark of their
    /// text, which an edit by lines gives back. A place that starts or ends
    /// inside a line has no mark: those lines hold more than was shown.
    pub fn shown(&self) -> String {
        let (first, last) = self.lines();
        let mark = match self.whole_lines() {
            true => format!(
                "#{}",
                mark(self.code().strip_suffix('\n').unwrap_or(self.code()))
            ),
            false => String::new(),
        };
        match first >= last {
            true => format!("{}:{first}{mark}", self.file),
            false => format!("{}:{first}-{last}{mark}", self.file),
        }
    }

    /// Whether it is lines, from the start of one to the end of one.
    fn whole_lines(&self) -> bool {
        let after = &self.text[self.to..];
        (self.from == 0 || self.text[..self.from].ends_with('\n'))
            && (after.is_empty() || after.starts_with('\n') || self.code().ends_with('\n'))
    }
}

/// Four digits made from `text` (FNV-1a, folded to 16 bits).
pub fn mark(text: &str) -> String {
    let hash = text.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    });
    let folded = hash ^ (hash >> 32);
    format!("{:04x}", (folded ^ (folded >> 16)) & 0xffff)
}

/// The places `asked` names among `files`, the project's: one, or each
/// file of a folder.
pub fn places(files: &[SourceFile], asked: &str) -> Result<Vec<Place>, String> {
    let (name, lines) = with_lines(asked)?;
    let mut named = named_files(files, name);
    if let Some(lines) = lines {
        if named.is_empty() {
            named = files_ending(files, name);
        }
        return match &named[..] {
            [] => Err(format!("no file or module `{name}`{}", close(files, name))),
            [one] if !Path::new(name).is_dir() => Ok(vec![at_lines(files, one, lines)?]),
            _ => Err(several(name, named.iter().map(|f| f.path.clone()))),
        };
    }
    if Path::new(name).exists() {
        return named.iter().map(|f| whole(files, f)).collect();
    }
    let (declared, part) = match name.rsplit_once('/') {
        Some((d, "doc")) => (d, Part::Doc),
        Some((d, "sig")) => (d, Part::Signature),
        Some((d, "body")) => (d, Part::Body),
        _ => (name, Part::Whole),
    };
    let mut found = Vec::new();
    for f in files {
        for (d, place) in declarations(files, f, declared)? {
            let of = part_of(&d, place, part);
            found.push((d, of, &f.path));
        }
    }
    // A whole name means that one, also when it ends another.
    if found.iter().any(|(d, ..)| d.full == declared) {
        found.retain(|(d, ..)| d.full == declared);
    }
    let shown = |(d, of, path): &(Declared, Place, &String)| {
        format!("{} ({path}:{})", d.full, line_of(of, d))
    };
    let mut names: Vec<String> = found.iter().map(shown).collect();
    let named = match found.is_empty() && named.is_empty() {
        true => files_ending(files, name),
        false => named,
    };
    names.extend(named.iter().map(|f| format!("the file {}", f.path)));
    match (found.len(), &named[..]) {
        (1, []) => {
            let (d, place, _) = found.remove(0);
            if place.from < place.to {
                return Ok(vec![place]);
            }
            Err(match part {
                Part::Doc => format!("`{}` has no doc comment", d.full),
                _ => format!("`{}` has no body", d.full),
            })
        }
        (0, [one]) => Ok(vec![whole(files, one)?]),
        (0, []) => Err(format!("nothing is named `{name}`{}", close(files, name))),
        _ => Err(several(name, names.into_iter())),
    }
}

fn line_of(place: &Place, d: &Declared) -> usize {
    place.text[..d.name.start as usize].matches('\n').count() + 1
}

fn several(name: &str, all: impl Iterator<Item = String>) -> String {
    let all: Vec<String> = all.collect();
    format!("`{name}` could be several: {}", all.join(", "))
}

/// A first and a last line, from 1.
type Lines = (usize, usize);

/// `asked` without its lines, and the lines: `orders:40-80#a3f1`.
fn with_lines(asked: &str) -> Result<(&str, Option<Lines>), String> {
    let place = asked.split_once('#').map_or(asked, |(p, _)| p);
    let Some((name, lines)) = place.rsplit_once(':') else {
        return Ok((place, None));
    };
    // `C:/shop/orders.kav` has no lines after it.
    if lines.contains(['/', '\\']) {
        return Ok((place, None));
    }
    let number = |n: &str| n.parse::<usize>().ok().filter(|n| *n > 0);
    let (a, b) = lines.split_once('-').unwrap_or((lines, lines));
    match (number(a), number(b)) {
        (Some(a), Some(b)) if a <= b => Ok((name, Some((a, b)))),
        _ => Err(format!(
            "`{lines}` isn't a line or a range of lines, from 1: write `{name}:40` or `{name}:40-80`"
        )),
    }
}

/// The files `name` means: a module, a path, or a folder's.
fn named_files(files: &[SourceFile], name: &str) -> Vec<SourceFile> {
    let path = Path::new(name);
    if path.is_file() {
        let given = shown(path);
        let known = files.iter().find(|f| f.path == given);
        return vec![known.cloned().unwrap_or_else(|| SourceFile {
            module: given.clone(),
            path: given,
        })];
    }
    if path.is_dir() {
        let mut found = Vec::new();
        walk(path, &mut found);
        let known = |p: &PathBuf| {
            let path = shown(p);
            let known = files.iter().find(|f| f.path == path);
            known.cloned().unwrap_or_else(|| SourceFile {
                module: path.clone(),
                path,
            })
        };
        return found.iter().map(known).collect();
    }
    files.iter().filter(|f| f.module == name).cloned().collect()
}

/// The files whose module ends with `name`: `invoice` for `billing.invoice`.
fn files_ending(files: &[SourceFile], name: &str) -> Vec<SourceFile> {
    let ends = |f: &&SourceFile| is_end(&f.module, name);
    files.iter().filter(ends).cloned().collect()
}

/// Whether `name` is `full`, or the whole last parts of it.
fn is_end(full: &str, name: &str) -> bool {
    !name.is_empty()
        && (full.strip_suffix(name)).is_some_and(|r| r.is_empty() || r.ends_with(['.', '/']))
}

/// Every `.kav` file under `folder`, in order; hidden folders are left out.
fn walk(folder: &Path, out: &mut Vec<PathBuf>) {
    let entries = std::fs::read_dir(folder).into_iter().flatten().flatten();
    let mut entries: Vec<PathBuf> = entries.map(|e| e.path()).collect();
    entries.sort();
    for p in entries {
        let hidden = (p.file_name()).is_some_and(|n| n.to_string_lossy().starts_with('.'));
        if p.is_dir() && !hidden {
            walk(&p, out);
        } else if p.extension().is_some_and(|x| x == "kav") {
            out.push(p);
        }
    }
}

/// How answers name `f`: its module, when no other file has it.
fn name_of(files: &[SourceFile], f: &SourceFile) -> String {
    match files.iter().filter(|o| o.module == f.module).count() {
        0 | 1 => f.module.clone(),
        _ => f.path.clone(),
    }
}

fn text_of(f: &SourceFile) -> Result<Rc<str>, String> {
    let text =
        std::fs::read_to_string(&f.path).map_err(|e| format!("can't read {}: {e}", f.path))?;
    Ok(text.replace("\r\n", "\n").into())
}

/// All of `f`.
fn whole(files: &[SourceFile], f: &SourceFile) -> Result<Place, String> {
    let text = text_of(f)?;
    Ok(Place {
        file: name_of(files, f),
        from: 0,
        to: text.len(),
        text,
        broken: false,
        path: f.path.clone(),
        what: What::File,
    })
}

fn at_lines(files: &[SourceFile], f: &SourceFile, lines: Lines) -> Result<Place, String> {
    let mut place = whole(files, f)?;
    let count = place.text.lines().count();
    if lines.1 > count {
        let s = if count == 1 { "" } else { "s" };
        return Err(format!("{} has {count} line{s}", place.file));
    }
    let start = |line: usize| -> usize {
        (place.text.split_inclusive('\n').take(line - 1))
            .map(str::len)
            .sum()
    };
    let (from, to) = (start(lines.0), start(lines.1 + 1));
    (place.from, place.to) = (from, to);
    place.what = What::Lines;
    Ok(place)
}

/// What `f` declares that `name` names, each with its whole place.
fn declarations(
    files: &[SourceFile],
    f: &SourceFile,
    name: &str,
) -> Result<Vec<(Declared, Place)>, String> {
    let simple = name.rsplit('.').next().unwrap_or(name);
    let mut place = whole(files, f)?;
    if simple.is_empty() || !place.text.contains(simple) {
        return Ok(Vec::new());
    }
    let parsed = kavach_parser::parse(&place.text);
    place.broken = !parsed.errors.is_empty();
    let all = declared_in(&parsed.file.items, &f.module);
    // A parameter is named with its function: `total.rate`.
    let named = (all.into_iter())
        .filter(|d| is_end(&d.full, name) && (name.contains('.') || !d.is_param()))
        // Some are made, not written: a `distinct` type's `value`.
        .filter(|d| {
            let written = place.text.get(d.name.start as usize..d.name.end as usize);
            written == Some(d.simple())
        });
    Ok(named.map(|d| (d, place.clone())).collect())
}

/// `place`, its file, cut to `part` of the declaration `d` in it.
fn part_of(d: &Declared, mut place: Place, part: Part) -> Place {
    let text = Rc::clone(&place.text);
    let (from, to) = match d.item {
        Some(item) => (item.start as usize, item.end as usize),
        None => part_lines(&text, d),
    };
    let code = after_docs(&text, from, to);
    let body = match d.in_braces {
        true => opening(&text, d.name.end as usize, to).map(|at| (at, to)),
        false => d.body.map(|b| (b.start as usize, b.end as usize)),
    };
    (place.from, place.to) = match part {
        Part::Whole => (from, to),
        Part::Doc => (from, code),
        Part::Signature => (code, body.map_or(to, |b| b.0)),
        Part::Body => body.unwrap_or((to, to)),
    };
    place.what = What::Named {
        full: d.full.clone(),
        part,
        inner: d.item.is_none(),
        shares: shares(&text, d),
    };
    let kept = text[place.from..place.to].trim_end().len();
    place.to = place.from + kept;
    // Whole lines keep the indent of the first.
    let line = text[..place.from].rfind('\n').map_or(0, |i| i + 1);
    if text[line..place.from].trim().is_empty() && place.from < place.to {
        place.from = line;
    }
    place
}

/// Where the first `{` between `from` and `to` is.
fn opening(text: &str, from: usize, to: usize) -> Option<usize> {
    let tokens = kavach_lexer::lex(text).tokens;
    let open = tokens.iter().find(|t| {
        t.kind == kavach_lexer::TokenKind::LBrace && (from..to).contains(&(t.span.start as usize))
    })?;
    Some(open.span.start as usize)
}

/// The lines of a field, a variant or a parameter, its docs before it.
fn part_lines(text: &str, d: &Declared) -> (usize, usize) {
    let mut from = text[..d.name.start as usize]
        .rfind('\n')
        .map_or(0, |i| i + 1);
    let end = d.end as usize;
    let to = text[end..].find('\n').map_or(text.len(), |i| end + i);
    // Else the docs above are those of what is before it on its line.
    while starts_line(text, d) && from > 0 {
        let above = text[..from - 1].rfind('\n').map_or(0, |i| i + 1);
        if !text[above..].trim_start().starts_with("///") {
            break;
        }
        from = above;
    }
    (
        from + (text[from..].len() - text[from..].trim_start().len()),
        to,
    )
}

/// Whether the field, variant or parameter `d` is the first on its line.
fn starts_line(text: &str, d: &Declared) -> bool {
    let at = d.name.start as usize;
    let from = text[..at].rfind('\n').map_or(0, |i| i + 1);
    let mut before = text[from..at].split_whitespace();
    before.all(|w| w == "|" || w == "secret" || w.starts_with("pub"))
}

/// Whether other code is on the lines of `d`.
fn shares(text: &str, d: &Declared) -> bool {
    let (start, end) = match d.item {
        Some(item) => (item.start as usize, item.end as usize),
        None => (d.name.start as usize, d.end as usize),
    };
    let from = text[..start].rfind('\n').map_or(0, |i| i + 1);
    let to = text[end..].find('\n').map_or(text.len(), |i| end + i);
    let after = text[end..to].trim_start();
    let after = after.strip_prefix(',').unwrap_or(after).trim_start();
    let alone = match d.item {
        Some(_) => text[from..start].trim().is_empty(),
        None => starts_line(text, d),
    };
    !alone || !(after.is_empty() || after.starts_with("//"))
}

/// Where the code of a declaration starts, after its doc comment.
pub(crate) fn after_docs(text: &str, mut from: usize, to: usize) -> usize {
    while text[from..to].starts_with("///") {
        let rest = &text[from..to];
        let next = rest.find('\n').map_or(rest.len(), |i| i + 1);
        from += next + rest[next..].len() - rest[next..].trim_start().len();
    }
    from
}

/// `; did you mean …`, for a name that is nearly one of the program's.
fn close(files: &[SourceFile], name: &str) -> String {
    let simple = name
        .rsplit(['.', '/'])
        .next()
        .unwrap_or(name)
        .to_lowercase();
    let mut found: Vec<String> = Vec::new();
    for f in files {
        let Ok(text) = text_of(f) else { continue };
        for d in declared_in(&kavach_parser::parse(&text).file.items, &f.module) {
            let own = d.simple().to_lowercase();
            if own == simple || (simple.len() > 3 && one_apart(&own, &simple)) {
                found.push(d.full.clone());
            }
        }
    }
    found.truncate(3);
    match found.is_empty() {
        true => String::new(),
        false => format!("; did you mean `{}`?", found.join("` or `")),
    }
}

/// Whether one letter added, left out or changed makes `a` into `b`.
fn one_apart(a: &str, b: &str) -> bool {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let same = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let (a, b) = (&a[same..], &b[same..]);
    let skip = |s: &[char], n: usize| s.get(n..).map(<[char]>::to_vec);
    a != b
        && (skip(a, 1) == skip(b, 1)
            || skip(a, 1).as_deref() == Some(b)
            || skip(b, 1).as_deref() == Some(a))
}
