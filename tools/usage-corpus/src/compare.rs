// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What the runner's stages compare: a run's result against a case's
//! `expect` lines, `kavach check --format json` messages as marks (codes
//! and lines, never wording), and a `Fix:` against what `kavach fix` wrote.

use super::proc::Ran;
use super::runcase::{Mark, RunCase};

/// A run's result against the case's `expect` lines. A command's output
/// is checked only when the case gives it.
pub(super) fn compare(case: &RunCase, ran: &Ran, command: bool) -> Result<(), String> {
    let e = &case.expect;
    if ran.timed_out {
        return Err("timed out".into());
    }
    let got: Vec<&str> = ran.stdout.lines().collect();
    if (!command || !e.output.is_empty()) && got != e.output {
        let tail = if ran.exit() != 0 {
            format!(" (stderr: {})", first(&ran.stderr))
        } else {
            String::new()
        };
        return Err(format!("output {got:?}, want {:?}{tail}", e.output));
    }
    let want_exit = e.exit.unwrap_or(if e.panic.is_some() { 101 } else { 0 });
    let exit_ok = match (command && e.compile_error && e.exit.is_none(), ran.exit()) {
        (true, code) => code != 0,
        (false, code) => code == want_exit,
    };
    if !exit_ok {
        return Err(format!(
            "exit code {}, want {want_exit}: {}",
            ran.exit(),
            first(&ran.stderr)
        ));
    }
    if let Some(text) = &e.panic
        && (!ran.stderr.contains("panic:") || !ran.stderr.contains(text.as_str()))
    {
        return Err(format!("no panic holding {text:?}: {}", first(&ran.stderr)));
    }
    let name = case.main_path().rsplit('/').next().unwrap_or("main.kav");
    let stderr = ran
        .stderr
        .replace(&format!("{}:", case.main_path()), &format!("{name}:"));
    let got: Vec<&str> = stderr.lines().collect();
    if (e.no_stderr || !e.stderr.is_empty()) && got != e.stderr {
        return Err(format!("stderr {got:?}, want {:?}", e.stderr));
    }
    Ok(())
}

/// One line of `kavach check --format json` as a mark, with its file
/// named as the case names it.
pub(super) fn message(line: &str, case: &RunCase) -> Option<Mark> {
    let file = json_text(line, "file")?.replace('\\', "/");
    let file = file.strip_prefix("./").unwrap_or(&file).to_string();
    let known = std::iter::once(case.main_path().to_string())
        .chain(case.files.iter().map(|(p, _)| p.clone()));
    let file = known
        .into_iter()
        .find(|p| file == *p || file.ends_with(&format!("/{p}")))
        .unwrap_or(file);
    let after = line.split_once("\"line\":")?.1;
    let number: String = after.chars().take_while(char::is_ascii_digit).collect();
    Some(Mark {
        file,
        line: number.parse().unwrap_or(0),
        severity: json_text(line, "severity")?,
        code: json_text(line, "code")?,
    })
}

/// The text of `"key":"…"` in a JSON line, its escapes read.
fn json_text(line: &str, key: &str) -> Option<String> {
    let rest = line.split_once(&format!("\"{key}\":\""))?.1;
    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(out),
            '\\' => match chars.next()? {
                'n' => out.push('\n'),
                't' => out.push('\t'),
                'u' => {
                    let hex: String = chars.by_ref().take(4).collect();
                    out.extend(u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32));
                }
                other => out.push(other),
            },
            c => out.push(c),
        }
    }
    None
}

pub(super) fn shown(marks: &[Mark]) -> String {
    let all: Vec<String> = marks
        .iter()
        .map(|m| format!("{}:{} {}", m.file, m.line, m.code))
        .collect();
    format!("[{}]", all.join(", "))
}

/// The first line of a text that says something, shortened.
pub(super) fn first(text: &str) -> String {
    let line = text
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .unwrap_or("");
    line.chars().take(200).collect()
}

/// Whether `have` holds `want`'s lines one after another, spaces at the
/// ends and the marks of errors (`// error: literal`) left out: a `Fix:`
/// may give only the lines it changes, and `kavach fix` keeps comments.
pub(super) fn holds(have: &str, want: &str) -> bool {
    let unmarked = |l: &str| -> String {
        let mark = ["// error: ", "// warning: "]
            .iter()
            .find_map(|m| l.find(m));
        l[..mark.unwrap_or(l.len())].trim().to_string()
    };
    let trimmed = |t: &str| -> Vec<String> {
        let lines = t.lines().map(unmarked);
        lines
            .filter(|l| !l.is_empty() && !l.starts_with("// "))
            .collect()
    };
    let (have, want) = (trimmed(have), trimmed(want));
    want.is_empty() || have.windows(want.len()).any(|w| w == want.as_slice())
}

/// Whether a program has `test` blocks, `example` clauses or contracts.
pub(super) fn has_tests(text: &str) -> bool {
    text.lines().map(str::trim_start).any(|l| {
        [
            "test \"",
            "example ",
            "example(",
            "require ",
            "ensure ",
            "invariant ",
        ]
        .iter()
        .any(|k| l.starts_with(k))
    })
}

/// The first line where `got` differs from `want`, both shown.
pub(super) fn first_difference(got: &str, want: &str) -> Option<String> {
    if got == want {
        return None;
    }
    let (mut g, mut w) = (got.lines(), want.lines());
    for n in 1.. {
        match (g.next(), w.next()) {
            (None, None) => return Some("the line ends differ".into()),
            (a, b) if a != b => {
                let cut = |l: Option<&str>| {
                    l.map_or("(none)".to_string(), |l| l.chars().take(100).collect())
                };
                return Some(format!("line {n} is {:?}, want {:?}", cut(a), cut(b)));
            }
            _ => {}
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_json_message_is_read_as_a_mark() {
        let case = super::super::runcase::parse("x/main", "main.kav", "fn main() {}\n", false);
        let line = r#"{"file":"/tmp/x/main.kav","line":3,"col":11,"severity":"error","code":"unknown-name","message":"`totl` \"q\""}"#;
        let mark = message(line, &case).unwrap();
        assert_eq!(
            (mark.file.as_str(), mark.line, mark.code.as_str()),
            ("main.kav", 3, "unknown-name")
        );
        assert_eq!(json_text(line, "message").unwrap(), "`totl` \"q\"");
    }

    #[test]
    fn a_fix_may_give_only_the_lines_it_changes() {
        let fixed = "// Item: let\nfn main() {\n    let count = 1\n    count = 2\n}\n";
        assert!(holds(fixed, "let count = 1\ncount = 2\n"));
        assert!(!holds(fixed, "const count = 1\n"));
        let marked = "fn main() {\n    run(sql`select`)        // error: literal\n}\n";
        assert!(holds(marked, "fn main() {\n    run(sql`select`)\n}\n"));
        assert!(has_tests("fn f() -> Int\n    ensure result > 0\n"));
        assert!(!has_tests("fn main() {\n    print(1)\n}\n"));
    }
}
