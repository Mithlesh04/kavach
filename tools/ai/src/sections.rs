// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The sections of a Markdown file and the tables of a TOML file (spec
//! 13.13), to list them and to read one.

/// A heading with what is under it, or a table.
pub(crate) struct Section {
    /// Its first line as written: `## Install`, `[package]`.
    pub head: String,
    /// Its first and last line, from 1.
    pub lines: (usize, usize),
}

impl Section {
    fn title(&self) -> &str {
        let title = match self.head.starts_with('#') {
            true => self.head.trim_start_matches('#'),
            false => {
                let table = self.head.split(" #").next().unwrap_or(&self.head);
                table.trim().trim_matches(['[', ']'])
            }
        };
        title.trim()
    }
}

/// Whether the file at `path` has sections.
pub(crate) fn has(path: &str) -> bool {
    [".md", ".toml"].iter().any(|e| path.ends_with(e))
}

/// The sections of `text`, the file at `path`, in order.
pub(crate) fn sections(path: &str, text: &str) -> Vec<Section> {
    let lines: Vec<&str> = text.lines().collect();
    let heads = match path.ends_with(".md") {
        true => headings(&lines),
        false => tables(&lines),
    };
    let ends = |i: usize| {
        let level = heads[i].1;
        let next = heads[i + 1..].iter().find(|h| h.1 <= level);
        let mut end = next.map_or(lines.len(), |h| h.0);
        while lines[end - 1].trim().is_empty() {
            end -= 1;
        }
        end
    };
    (0..heads.len())
        .map(|i| Section {
            head: lines[heads[i].0].trim().to_string(),
            lines: (heads[i].0 + 1, ends(i)),
        })
        .collect()
}

/// The line of each heading, from 0, and its level. A `#` inside a code
/// block is no heading.
fn headings(lines: &[&str]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut fence: Option<&str> = None;
    for (i, line) in lines.iter().enumerate() {
        let code = line.trim_start();
        let sign = ["```", "~~~"].into_iter().find(|f| code.starts_with(f));
        match (fence, sign) {
            (None, Some(s)) => fence = Some(s),
            (Some(open), Some(s)) if open == s => fence = None,
            (None, None) => {
                let level = line.len() - line.trim_start_matches('#').len();
                let after = &line[level..];
                if (1..=6).contains(&level) && (after.is_empty() || after.starts_with(' ')) {
                    out.push((i, level));
                }
            }
            _ => {}
        }
    }
    out
}

/// The line of each `[table]` and `[[table]]`, from 0. A line of an array
/// or of a long text is none.
fn tables(lines: &[&str]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut depth = 0;
    let mut long: Option<&str> = None;
    for (i, line) in lines.iter().enumerate() {
        if depth == 0 && long.is_none() && line.trim_start().starts_with('[') {
            out.push((i, 1));
            continue;
        }
        let mut rest = *line;
        while let Some(c) = rest.chars().next() {
            if let Some(end) = long {
                match rest.split_once(end) {
                    Some((_, after)) => (rest, long) = (after, None),
                    None => break,
                }
                continue;
            }
            if let Some(q) = ["\"\"\"", "'''"].into_iter().find(|q| rest.starts_with(q)) {
                (rest, long) = (&rest[3..], Some(q));
                continue;
            }
            match c {
                '#' => break,
                '[' => depth += 1,
                ']' => depth -= 1,
                '"' | '\'' => {
                    rest = after_text(&rest[1..], c);
                    continue;
                }
                _ => {}
            }
            rest = &rest[c.len_utf8()..];
        }
    }
    out
}

/// What is after the text that ends with `quote`, on one line.
fn after_text(rest: &str, quote: char) -> &str {
    let mut escaped = false;
    for (i, c) in rest.char_indices() {
        match c {
            _ if escaped => escaped = false,
            '\\' if quote == '"' => escaped = true,
            _ if c == quote => return &rest[i + 1..],
            _ => {}
        }
    }
    ""
}

/// `12-30 ## Install`, a line for each.
pub(crate) fn listed(path: &str, text: &str) -> String {
    let line = |s: Section| format!("{}-{} {}\n", s.lines.0, s.lines.1, s.head);
    sections(path, text).into_iter().map(line).collect()
}

/// The lines of the section `title` names, whatever its case: by all of
/// its title, or by a part that only one has.
pub(crate) fn lines_of(path: &str, text: &str, title: &str) -> Result<(usize, usize), String> {
    let all = sections(path, text);
    let wanted = title.trim_start_matches('#').trim().to_lowercase();
    let whole = |s: &&Section| s.title().to_lowercase() == wanted;
    let part = |s: &&Section| s.title().to_lowercase().contains(&wanted);
    let mut found: Vec<&Section> = all.iter().filter(whole).collect();
    if found.is_empty() {
        found = all.iter().filter(part).collect();
    }
    let shown = |s: &&Section| format!("{path}:{}-{} {}", s.lines.0, s.lines.1, s.head);
    match &found[..] {
        [one] => Ok(one.lines),
        [] => Err(format!(
            "{path} has no section `{title}`; `kavach outline {path}` lists them"
        )),
        _ => Err(format!(
            "`{title}` could be several: {}",
            found.iter().map(shown).collect::<Vec<_>>().join(", ")
        )),
    }
}
