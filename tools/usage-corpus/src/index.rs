// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach-usage-corpus index [--check]`: the README tables the tool keeps.
//! `syntax/README.md` is written whole, one row per item; in
//! `tests/usage/README.md`, the Groups table is replaced and the text
//! around it kept. Cases count hand-written cases plus table rows, a
//! table's rows from `values.toml` included; a matrix counts once.
//! `--check` only names the files that are out of date.

use super::case;
use std::path::Path;
use std::process::ExitCode;
use toml::Table;

/// Where the Groups table starts in `tests/usage/README.md`, and the
/// heading after it.
const GROUPS_START: &str = "| Group | Covers |";
const GROUPS_END: &str = "\n## Not covered yet";

const SYNTAX_TOP: &str = "# syntax

Keywords, statements and the other parts of the language that aren't a type or a module: one folder per item, written as [format.md](../format.md) says.

Cases count hand-written cases plus table rows; matrices count once each, as the tool decides their combinations.

| Item | Folder | Cases | About |
|---|---|---|---|
";

pub(super) fn index(root: &Path, check_only: bool) -> ExitCode {
    let values = case::values(root);
    let main = root.join("README.md");
    let Some(groups) = splice(&super::read(&main), &groups_table(root, &values)) else {
        eprintln!(
            "error: tests/usage/README.md has no table starting `{GROUPS_START}` before `## Not covered yet`"
        );
        return ExitCode::from(2);
    };
    let syntax = root.join("syntax").join("README.md");
    let wanted = [(syntax_readme(root, &values), syntax), (groups, main)];
    let mut stale = 0;
    for (text, path) in wanted {
        if super::read(&path) == text {
            continue;
        }
        let shown = super::rel(root, &path);
        if check_only {
            println!("out of date: {shown}");
            stale += 1;
        } else if let Err(e) = std::fs::write(path, text) {
            eprintln!("error: can't write {shown}: {e}");
            return ExitCode::from(1);
        } else {
            println!("wrote {shown}");
        }
    }
    if stale == 0 {
        eprintln!("the indexes are up to date");
    }
    ExitCode::from(u8::from(stale > 0))
}

/// How many cases a folder holds: hand-written, table rows, matrices.
#[derive(Default, Clone, Copy)]
struct Counts {
    kav: usize,
    rows: usize,
    matrices: usize,
}

impl Counts {
    /// The Cases cell: `12`, or `5 + 1 matrix`.
    fn cell(self) -> String {
        let cases = self.kav + self.rows;
        match self.matrices {
            0 => cases.to_string(),
            1 => format!("{cases} + 1 matrix"),
            n => format!("{cases} + {n} matrices"),
        }
    }
}

fn counts(dir: &Path, values: &[Table]) -> Counts {
    let mut c = Counts::default();
    for path in super::files(dir) {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        if name.ends_with(".kav") {
            c.kav += 1;
        } else if name.ends_with(".cases.toml") {
            // A table that can't be read, or has no rows, counts once.
            let table = case::parse(&super::read(&path)).unwrap_or_default();
            c.rows += case::rows(&table, values).len().max(1);
        } else if name.ends_with(".matrix.toml") {
            c.matrices += 1;
        }
    }
    c
}

/// `syntax/README.md`: one row per item folder.
fn syntax_readme(root: &Path, values: &[Table]) -> String {
    let syntax = root.join("syntax");
    let mut out = SYNTAX_TOP.to_string();
    for name in super::entries(&syntax).1 {
        let dir = syntax.join(&name);
        let about = first_sentence(&super::read(&dir.join("README.md")));
        out.push_str(&format!(
            "| `{}` | [{name}/]({name}/README.md) | {} | {about} |\n",
            item_id(&dir),
            counts(&dir, values).cell()
        ));
    }
    out
}

/// The Groups table of `tests/usage/README.md`, with its total.
fn groups_table(root: &Path, values: &[Table]) -> String {
    let mut out = String::from("| Group | Covers | Items | Cases |\n|---|---|---|---|\n");
    let mut all = Counts::default();
    for name in super::entries(root).1 {
        let dir = root.join(&name);
        let about = first_sentence(&super::read(&dir.join("README.md")));
        let items = super::entries(&dir).1.len();
        let c = counts(&dir, values);
        all.kav += c.kav;
        all.rows += c.rows;
        all.matrices += c.matrices;
        out.push_str(&format!(
            "| [{name}/]({name}/README.md) | {about} | {items} | {} |\n",
            c.cell()
        ));
    }
    out.push_str(&format!(
        "| **All** | | | **{}** ({} hand-written, {} table rows) + {} matrices |\n",
        all.kav + all.rows,
        all.kav,
        all.rows,
        all.matrices
    ));
    out
}

/// `readme` with its Groups table replaced by `table`.
fn splice(readme: &str, table: &str) -> Option<String> {
    let start = readme.find(GROUPS_START)?;
    let end = start + readme[start..].find(GROUPS_END)?;
    Some(format!("{}{table}{}", &readme[..start], &readme[end..]))
}

/// The item an item folder covers: the first `Item:` of its cases, or
/// the `item` of its first table that names one; else the folder's name.
fn item_id(dir: &Path) -> String {
    for name in super::entries(dir).0 {
        let text = super::read(&dir.join(&name));
        if name.ends_with(".kav") {
            let item = text.lines().find_map(|l| l.strip_prefix("// Item: "));
            if let Some(item) = item.filter(|i| !i.is_empty()) {
                return item.trim().to_string();
            }
        } else if name.ends_with(".toml")
            && let Ok(table) = case::parse(&text)
            && let Some(item) = table.get("item").and_then(toml::Value::as_str)
            && !item.is_empty()
            && !item.contains('{')
        {
            return item.to_string();
        }
    }
    let name = dir.file_name().unwrap_or_default();
    name.to_string_lossy().into_owned()
}

/// The first sentence of a README's first paragraph, without its links,
/// cut short past 140 characters, ready for a table's cell.
fn first_sentence(readme: &str) -> String {
    for line in readme.split('\n').skip(1) {
        let line = line.trim();
        if line.is_empty() || ["#", "|", "-", "```"].iter().any(|p| line.starts_with(p)) {
            continue;
        }
        let line = unlinked(line);
        let mut s = match sentence_end(&line) {
            Some(at) => line[..at].to_string(),
            None => line,
        };
        if s.chars().count() > 140 {
            let head: String = s.chars().take(137).collect();
            let cut = match head.rfind(' ') {
                Some(at) => &head[..at],
                None => head.as_str(),
            };
            s = format!("{cut}…");
        }
        if s.matches('`').count() % 2 == 1 {
            let at = s.rfind('`').unwrap_or(0);
            s = format!("{}…", s[..at].trim_end_matches([' ', ',', '(']));
        }
        return s.replace('|', "\\|");
    }
    String::new()
}

/// Where the first sentence ends: the first space after a `.`.
fn sentence_end(line: &str) -> Option<usize> {
    let mut previous = None;
    for (at, c) in line.char_indices() {
        if c.is_whitespace() && previous == Some('.') {
            return Some(at);
        }
        previous = Some(c);
    }
    None
}

/// `line` with each Markdown link `[text](target)` made its text.
fn unlinked(line: &str) -> String {
    let mut out = String::new();
    let mut rest = line;
    while let Some(open) = rest.find('[') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let link = after.find(']').and_then(|close| {
            let target = after[close + 1..].strip_prefix('(')?;
            let end = target.find(')')?;
            Some((&after[..close], &target[end + 1..]))
        });
        match link {
            Some((text, next)) => {
                out.push_str(text);
                rest = next;
            }
            None => {
                out.push('[');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::{Counts, first_sentence, splice, unlinked};

    #[test]
    fn a_readme_s_first_sentence() {
        let long = format!("# x\n\n{} end.", "word ".repeat(40));
        let cut = format!("{}…", "word ".repeat(27).trim_end());
        for (readme, want) in [
            (
                "# let\n\n`let` names a variable. More here.",
                "`let` names a variable.",
            ),
            (
                "# x\n\n| a |\n- b\nSee [1.4](../a.md#14) now. Next.",
                "See 1.4 now.",
            ),
            ("# x\n\nA | B.", "A \\| B."),
            ("# x\n\nNo full stop", "No full stop"),
            ("# x\n\nUse `a.b` then `c d e", "Use `a.b` then…"),
            ("# only a title", ""),
            (long.as_str(), cut.as_str()),
        ] {
            assert_eq!(first_sentence(readme), want, "{readme}");
        }
    }

    #[test]
    fn links_become_their_text() {
        for (line, want) in [
            ("[a](b) and [c](d)", "a and c"),
            ("[not a link] [x](y)", "[not a link] x"),
            ("a [b", "a [b"),
        ] {
            assert_eq!(unlinked(line), want, "{line}");
        }
    }

    #[test]
    fn the_cases_cell_counts_matrices_apart() {
        for (kav, rows, matrices, want) in [
            (3, 4, 0, "7"),
            (3, 0, 1, "3 + 1 matrix"),
            (0, 2, 2, "2 + 2 matrices"),
        ] {
            assert_eq!(
                Counts {
                    kav,
                    rows,
                    matrices
                }
                .cell(),
                want
            );
        }
    }

    #[test]
    fn the_groups_table_is_replaced_and_the_rest_kept() {
        let readme = "# t\n\n| Group | Covers |\n| old |\n\n## Not covered yet\n\n- x\n";
        let new = splice(readme, "| Group | Covers |\n| new |\n").unwrap();
        assert_eq!(
            new,
            "# t\n\n| Group | Covers |\n| new |\n\n## Not covered yet\n\n- x\n"
        );
        assert_eq!(splice("# t\n", "x"), None);
    }
}
