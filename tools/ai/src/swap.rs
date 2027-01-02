// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach edit text <place> <old> <new>` (spec 13.13): the change of the
//! lines that hold the old text.

use crate::edit::{Change, Op};
use crate::files::SourceFile;
use crate::marks::to_change;
use crate::places::{Place, What, places};

/// The change that puts `new` in place of `old`, which is in the place
/// `asked` exactly once.
pub fn swap(files: &[SourceFile], asked: &str, old: &str, new: &str) -> Result<Change, String> {
    let (old, new) = (old.replace("\r\n", "\n"), new.replace("\r\n", "\n"));
    if old.trim().is_empty() {
        return Err("the old text is empty: give what to change".into());
    }
    if old == new {
        return Err("the new text is the old one".into());
    }
    // Lines need no mark here, but one that is given must be right.
    let mut found = match asked.contains('#') {
        true => to_change(files, asked)?,
        false => places(files, asked)?,
    };
    let (1, Some(place)) = (found.len(), found.pop()) else {
        return Err(format!(
            "`{asked}` is a folder: name one file, or a part of one"
        ));
    };
    if !place.path.ends_with(".kav") {
        return Err(format!(
            "`{}` isn't a `.kav` file: change it with your own tools",
            place.path
        ));
    }
    let text = &place.text;
    // Each place it starts at, as `a, a` is in `a, a, a` twice.
    let starts = place.code().char_indices().map(|(at, _)| place.from + at);
    let all: Vec<usize> = starts
        .filter(|at| text[*at..place.to].starts_with(&old))
        .filter(|at| is_whole(text, *at, *at + old.len()))
        .collect();
    match all[..] {
        [at] => Ok(change(&place, at, &old, &new)),
        [] => Err(format!(
            "`{}` has no `{old}`: read it with `kavach read {asked}`",
            asked
        )),
        _ => {
            let mut said = format!(
                "`{asked}` has `{old}` {} times: give more of its line, or name the line",
                all.len()
            );
            let mut lines: Vec<String> = (all.iter())
                .map(|at| lines_of(&place, *at, *at))
                .map(|line| format!("\n{} {}", line.shown(), line.code().trim()))
                .collect();
            lines.dedup();
            said += &lines.concat();
            Err(said)
        }
    }
}

/// The lines around `old` at `at`, with `new` there instead.
fn change(place: &Place, at: usize, old: &str, new: &str) -> Change {
    let lines = lines_of(place, at, at + old.trim_end_matches('\n').len());
    let end = at + old.len();
    let to = lines.to.max(end);
    let code = [&place.text[lines.from..at], new, &place.text[end..to]].concat();
    let op = match code.trim().is_empty() {
        true => Op::Delete,
        false => Op::Replace,
    };
    Change {
        op,
        place: lines.shown(),
        code,
    }
}

/// The whole lines that hold the bytes `from..to` of the place's file.
fn lines_of(place: &Place, from: usize, to: usize) -> Place {
    let text = &place.text;
    Place {
        from: text[..from].rfind('\n').map_or(0, |i| i + 1),
        to: text[to..].find('\n').map_or(text.len(), |i| to + i + 1),
        what: What::Lines,
        ..place.clone()
    }
}

/// Whether `from..to` of `text` doesn't start or end inside a name or a
/// number.
fn is_whole(text: &str, from: usize, to: usize) -> bool {
    let of_word = |c: char| c.is_alphanumeric() || c == '_';
    let digit = |c: char| c.is_ascii_digit();
    let (before, old, after) = (&text[..from], &text[from..to], &text[to..]);
    // `1` and the `5` of `1.5`.
    let cut_before = old.starts_with(of_word) && before.ends_with(of_word)
        || old.starts_with(digit) && before.strip_suffix('.').is_some_and(|b| b.ends_with(digit));
    let cut_after = old.ends_with(of_word) && after.starts_with(of_word)
        || old.ends_with(digit)
            && after
                .strip_prefix('.')
                .is_some_and(|a| a.starts_with(digit));
    !cut_before && !cut_after
}
