// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach read` and `kavach count` (spec 13.13).

use crate::files::SourceFile;
use crate::pattern::Wanted;
use crate::places::{Place, places};
use kavach_lexer::TokenKind;

/// The last line of an answer from a file with errors.
pub(crate) const BROKEN: &str =
    "// the file has errors: what is above comes from its syntax alone\n";

/// `kavach read <place>…`: each place's code, under a line that says where
/// it is, with its mark.
pub fn read(files: &[SourceFile], asked: &[&str]) -> Result<String, String> {
    let mut out = String::new();
    let mut broken = false;
    for place in every(files, asked)? {
        out += &format!("{}\n{}", place.shown(), place.to_show());
        if !out.ends_with('\n') {
            out.push('\n');
        }
        broken |= place.broken;
    }
    if broken {
        out += BROKEN;
    }
    Ok(out)
}

/// `kavach read <place>… --find <text>`: the lines of each place that have
/// the text, under the place's own mark.
pub fn read_lines(files: &[SourceFile], asked: &[&str], text: &str) -> Result<String, String> {
    let wanted = Wanted::new(text);
    let mut out = String::new();
    for place in every(files, asked)? {
        let first = place.lines().0;
        let shown = place.to_show();
        let mut hits = (shown.lines().enumerate())
            .filter(|(_, line)| wanted.is_in(line))
            .peekable();
        if hits.peek().is_some() {
            out += &format!("{}\n", place.shown());
        }
        for (i, line) in hits {
            out += &format!("{}: {line}\n", first + i);
        }
    }
    match out.is_empty() {
        true => Err(format!("no line there has `{text}` in it")),
        false => Ok(out),
    }
}

/// `kavach count <place>…`: the lines of code, of comments and the blank
/// ones, a row for each place; and for all of them, when there are several.
pub fn count(files: &[SourceFile], asked: &[&str]) -> Result<String, String> {
    let mut out = String::from("code comments blank\n");
    let mut all = [0; 3];
    let places = every(files, asked)?;
    for place in &places {
        let lines = lines_of(place);
        for (sum, n) in all.iter_mut().zip(lines) {
            *sum += n;
        }
        let shown = place.shown();
        let (name, _) = shown.split_once('#').unwrap_or((&shown, ""));
        let name = match place.from == 0 && place.to == place.text.len() {
            true => &place.file,
            false => name,
        };
        out += &format!("{} {} {} {name}\n", lines[0], lines[1], lines[2]);
    }
    if places.len() > 1 {
        out += &format!("{} {} {} total\n", all[0], all[1], all[2]);
    }
    Ok(out)
}

fn every(files: &[SourceFile], asked: &[&str]) -> Result<Vec<Place>, String> {
    let mut out = Vec::new();
    for a in asked {
        out.extend(places(files, a)?);
    }
    Ok(out)
}

/// How many lines of `place` hold code, only a comment, and nothing. A
/// line inside a text is code, a blank one too.
fn lines_of(place: &Place) -> [usize; 3] {
    let text = &place.text;
    if !place.path.ends_with(".kav") {
        let comment = match place.path.ends_with(".md") {
            true => "<!--",
            false => "#",
        };
        let mut out = [0; 3];
        for line in place.code().lines().map(str::trim) {
            let kind = match line.is_empty() {
                true => 2,
                false => usize::from(line.starts_with(comment)),
            };
            out[kind] += 1;
        }
        return out;
    }
    let mut code = vec![false; text.matches('\n').count() + 2];
    // Each token's first and last line, counted on from the last one's.
    let (mut at, mut line) = (0, 0);
    let mut line_at = |to: usize| {
        if to >= at {
            line += text[at..to].matches('\n').count();
            at = to;
        }
        line
    };
    let mut text_from = None;
    for t in &kavach_lexer::lex(text).tokens {
        let first = line_at(t.span.start as usize);
        match &t.kind {
            TokenKind::DocComment(_) | TokenKind::Newline | TokenKind::Eof => continue,
            TokenKind::StrStart => text_from = Some(first),
            _ => {}
        }
        let last = line_at(t.span.end as usize);
        let from = match t.kind {
            TokenKind::StrEnd => text_from.take().unwrap_or(first),
            _ => first,
        };
        code[from..=last].fill(true);
    }
    let (first, last) = place.lines();
    let mut out = [0; 3];
    for (i, l) in text.lines().enumerate().take(last).skip(first - 1) {
        let kind = match (code[i], l.trim().is_empty()) {
            (true, _) => 0,
            (false, false) => 1,
            (false, true) => 2,
        };
        out[kind] += 1;
    }
    out
}
