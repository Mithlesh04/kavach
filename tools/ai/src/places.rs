// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Places (spec 13.13): the parts of a program a command names, found from
//! the files' syntax alone, so a file with errors has them too.

use crate::files::{FILES, SourceFile, prefer_here, shown, walk};
use crate::parts::part_of;
use kavach_lsp::each;
use kavach_lsp::{Declared, declared_in};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// A part of one file.
#[derive(Clone, Debug)]
pub struct Place {
    /// How answers name its file: by its module, or by its path when
    /// several files have that module.
    pub file: String,
    /// The file's text, its lines ending in `\n`.
    pub text: Arc<str>,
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
    /// The clauses `word` of a declaration or a file (`clauses.rs`); empty
    /// where the first would go.
    Clause {
        full: String,
        word: String,
        /// The indent of what has them.
        outer: String,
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
    /// Its code as an answer shows it: of a `.env` file only the names, as
    /// its values are often secret (spec 13.13).
    pub fn to_show(&self) -> String {
        if !self.is_env() {
            return self.code().to_string();
        }
        let hidden = self.code().lines().map(|l| match l.split_once('=') {
            Some((name, _)) if !l.trim_start().starts_with('#') => format!("{name}=…\n"),
            _ => format!("{l}\n"),
        });
        hidden.collect()
    }

    /// `.env`, `.env.local`, `prod.env`.
    fn is_env(&self) -> bool {
        let name = self.path.rsplit('/').next().unwrap_or(&self.path);
        name.starts_with(".env") || name.ends_with(".env")
    }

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
        let mark = match self.whole_lines() && !self.is_env() {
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
    let found = places_or_gaps(files, asked)?;
    match &found[..] {
        [
            Place {
                what: What::Clause { full, word, .. },
                from,
                to,
                ..
            },
        ] if from == to => Err(format!("`{full}` has no `{word}`")),
        _ => Ok(found),
    }
}

/// As `places`, and for a clause that isn't there where it would go.
pub(crate) fn places_or_gaps(files: &[SourceFile], asked: &str) -> Result<Vec<Place>, String> {
    // `README.md/Install`: a section of a file that has them.
    let cut = asked.match_indices('/').map(|(i, _)| asked.split_at(i));
    let mut in_file = cut.filter(|(f, _)| crate::sections::has(f) && Path::new(f).is_file());
    if let Some((path, title)) = in_file.next() {
        let file = &named_files(files, path)[0];
        let lines = crate::sections::lines_of(path, &text_of(file)?, &title[1..])?;
        return Ok(vec![at_lines(files, file, lines)?]);
    }
    let (name, lines) = with_lines(bare(asked))?;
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
    if name.ends_with(".kav") {
        let ending = |f: &&SourceFile| f.path.ends_with(&format!("/{name}"));
        let meant: Vec<&str> = (files.iter().filter(ending))
            .map(|f| f.path.as_str())
            .collect();
        return Err(format!("there is no file `{name}`{}", did_you_mean(&meant)));
    }
    let clause =
        (name.rsplit_once('/')).and_then(|(of, part)| Some((of, crate::clauses::asked(part)?)));
    if let Some((of, ("use", number))) = clause {
        let mut named = named_files(files, of);
        if named.is_empty() {
            named = files_ending(files, of);
        }
        return match &named[..] {
            [one] => Ok(vec![crate::clauses::of_file(whole(files, one)?, number)?]),
            [] => Err(format!("no file or module `{of}`{}", close(files, of))),
            _ => Err(several(of, named.iter().map(|f| f.path.clone()))),
        };
    }
    let (declared, part) = match name.rsplit_once('/') {
        Some((d, _)) if clause.is_some() => (d, Part::Whole),
        Some((d, "doc")) => (d, Part::Doc),
        Some((d, "sig")) => (d, Part::Signature),
        Some((d, "body")) => (d, Part::Body),
        _ => (name, Part::Whole),
    };
    let mut found = Vec::new();
    let all = each(files, FILES, |f| declarations(files, f, declared));
    for (f, all) in files.iter().zip(all) {
        for (d, place) in all? {
            let of = match clause {
                Some(_) => place,
                None => part_of(&d, place, part),
            };
            found.push((d, of, f));
        }
    }
    // A whole name means that one, also when it ends another.
    if found.iter().any(|(d, ..)| d.full == declared) {
        found.retain(|(d, ..)| d.full == declared);
    }
    prefer_here(&mut found, |(.., f)| f.here);
    let shown = |(d, of, f): &(Declared, Place, &SourceFile)| {
        format!("{} ({}:{})", d.full, f.path, line_of(of, d))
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
            if let Some((_, (word, number))) = clause {
                return Ok(vec![crate::clauses::of_declared(&d, place, word, number)?]);
            }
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

/// `total` for `fn total`, `pub fn total` and `total()`.
pub(crate) fn bare(name: &str) -> &str {
    let name = name.strip_prefix("pub ").unwrap_or(name);
    let words = ["fn ", "type ", "const ", "interface ", "agent "];
    let after = words.iter().find_map(|w| name.strip_prefix(w));
    let name = after.unwrap_or(name);
    name.strip_suffix("()").unwrap_or(name)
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
            here: true,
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
                here: true,
            })
        };
        return found.iter().map(known).collect();
    }
    let mut found: Vec<SourceFile> = files.iter().filter(|f| f.module == name).cloned().collect();
    prefer_here(&mut found, |f| f.here);
    found
}

/// The files whose module ends with `name`: `invoice` for `billing.invoice`.
fn files_ending(files: &[SourceFile], name: &str) -> Vec<SourceFile> {
    let ends = |f: &&SourceFile| is_end(&f.module, name);
    let mut found: Vec<SourceFile> = files.iter().filter(ends).cloned().collect();
    prefer_here(&mut found, |f| f.here);
    found
}

/// Whether `name` is `full`, or the whole last parts of it.
pub(crate) fn is_end(full: &str, name: &str) -> bool {
    !name.is_empty()
        && (full.strip_suffix(name)).is_some_and(|r| r.is_empty() || r.ends_with(['.', '/']))
}

/// How answers name `f`: its module, when no other file has it.
pub(crate) fn name_of(files: &[SourceFile], f: &SourceFile) -> String {
    match files.iter().filter(|o| o.module == f.module).count() {
        0 | 1 => f.module.clone(),
        _ => f.path.clone(),
    }
}

pub(crate) fn text_of(f: &SourceFile) -> Result<Arc<str>, String> {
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
            // `on agent.paused(…)` is named with both words.
            written.is_some_and(|w| is_end(w, d.simple()))
        });
    Ok(named.map(|d| (d, place.clone())).collect())
}

/// `; did you mean …`, for a name that is nearly one of the program's, or
/// a part of it.
pub(crate) fn close(files: &[SourceFile], name: &str) -> String {
    let simple = name
        .rsplit(['.', '/'])
        .next()
        .unwrap_or(name)
        .to_lowercase();
    let long = simple.len() > 3;
    let in_file = |f: &SourceFile| {
        let mut found: Vec<(u8, String)> = Vec::new();
        let Ok(text) = text_of(f) else { return found };
        for d in declared_in(&kavach_parser::parse(&text).file.items, &f.module) {
            let own = d.simple().to_lowercase();
            let far = match () {
                _ if own == simple => 0,
                _ if long && one_apart(&own, &simple) => 1,
                _ if long && own.contains(&simple) => 2,
                _ => continue,
            };
            found.push((far, d.full.clone()));
        }
        found
    };
    let mut found = each(files, FILES, in_file).concat();
    found.sort_by_key(|(far, _)| *far);
    let found: Vec<&str> = found.iter().map(|(_, full)| full.as_str()).collect();
    did_you_mean(&found)
}

/// `; did you mean …`, with the first few of `meant`; nothing for none.
fn did_you_mean(meant: &[&str]) -> String {
    match meant.is_empty() {
        true => String::new(),
        false => format!(
            "; did you mean `{}`?",
            meant[..meant.len().min(3)].join("` or `")
        ),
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
