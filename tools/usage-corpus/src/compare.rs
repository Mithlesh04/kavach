// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What the runner's stages compare: a run's result against a case's
//! `expect` lines, `kavach check --format json` messages as marks (codes
//! and lines, never wording), and a `Fix:` against what `kavach fix` wrote.

use super::proc::Ran;
use super::runcase::{Mark, RunCase};

/// A run's result against the case's `expect` lines. A command's output
/// is checked only when the case gives it, and so is a panicking run's.
pub(super) fn compare(case: &RunCase, ran: &Ran, command: bool) -> Result<(), String> {
    let e = &case.expect;
    let ran = &case.compared(ran);
    if ran.timed_out {
        return Err("timed out".into());
    }
    let got: Vec<&str> = ran.stdout.lines().collect();
    let unchecked = e.output.is_empty() && (command || e.panic.is_some());
    if !unchecked && got != e.output {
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
    // The longest that fits: `libs/shapes/kavach.toml` is that file, not
    // the project's own `kavach.toml`.
    let file = known
        .into_iter()
        .filter(|p| file == *p || file.ends_with(&format!("/{p}")))
        .max_by_key(String::len)
        .unwrap_or(file);
    // A case uses part of what a shared file offers: the rest is no
    // mistake of the case.
    let shared = || (case.shared.iter()).any(|(p, _)| file.ends_with(p.as_str()));
    if line.contains("\"severity\":\"warning\"") && shared() {
        return None;
    }
    let after = line.split_once("\"line\":")?.1;
    let number: String = after.chars().take_while(char::is_ascii_digit).collect();
    Some(Mark {
        file,
        line: number.parse().unwrap_or(0),
        severity: json_text(line, "severity")?,
        code: json_text(line, "code")?,
        count: None,
    })
}

/// The messages `got`, each kind on a line once, with how many there are.
pub(super) fn counted(mut got: Vec<Mark>) -> Vec<Mark> {
    got.sort();
    let mut out: Vec<Mark> = Vec::new();
    for m in got {
        match out.last_mut() {
            Some(last) if same_kind(last, &m) => last.count = last.count.map(|n| n + 1),
            _ => out.push(Mark {
                count: Some(1),
                ..m
            }),
        }
    }
    out
}

/// Whether the messages `got` (`counted`) are the marked ones: as many as
/// a mark says, or at least one for a mark without a count.
pub(super) fn as_marked(got: &[Mark], want: &[Mark]) -> bool {
    got.len() == want.len()
        && (got.iter().zip(want))
            .all(|(g, w)| same_kind(g, w) && (w.count.is_none() || g.count == w.count))
}

fn same_kind(a: &Mark, b: &Mark) -> bool {
    (&a.file, a.line, &a.severity, &a.code) == (&b.file, b.line, &b.severity, &b.code)
}

/// The text of `"key":"…"` in a JSON line, its escapes read.
pub(super) fn json_text(line: &str, key: &str) -> Option<String> {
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
        .map(|m| match m.count {
            None | Some(1) => format!("{}:{} {}", m.file, m.line, m.code),
            Some(n) => format!("{}:{} {} x{n}", m.file, m.line, m.code),
        })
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

    fn case(text: &str) -> RunCase {
        super::super::runcase::parse("x/main", "main.kav", text, false)
    }

    #[test]
    fn a_panicking_case_without_output_lines_may_print() {
        let ran = |stdout: &str| Ran {
            code: Some(101),
            stdout: stdout.into(),
            stderr: "panic: too big 120\n".into(),
            timed_out: false,
        };
        let alone = case("// expect panic: too big\n\nfn main() {}\n");
        assert!(compare(&alone, &ran(""), false).is_ok());
        assert!(compare(&alone, &ran("20\n"), false).is_ok());
        let both = case("// expect output: 20\n// expect panic: too big\n\nfn main() {}\n");
        assert!(compare(&both, &ran("20\n"), false).is_ok());
        assert!(compare(&both, &ran("21\n"), false).is_err());
        assert!(compare(&both, &ran(""), false).is_err());
        // A case that ends well still prints exactly its lines.
        let mut fine = ran("20\n");
        (fine.code, fine.stderr) = (Some(0), String::new());
        assert!(compare(&case("\nfn main() {}\n"), &fine, false).is_err());
    }

    #[test]
    fn a_mark_may_say_how_many() {
        let found = |n: usize, code: &str| {
            let line = format!(
                r#"{{"file":"main.kav","line":2,"severity":"error","code":"{code}","message":""}}"#
            );
            let one = message(&line, &case("")).unwrap();
            counted(vec![one; n])
        };
        let marked = |mark: &str| case(&format!("fn main() {{\n    a(b)    {mark}\n}}\n")).marks();
        let (plain, two) = (marked("// error: literal"), marked("// error: literal x2"));
        // Without a count: at least one, and none is no match.
        assert!(as_marked(&found(1, "literal"), &plain));
        assert!(as_marked(&found(2, "literal"), &plain));
        assert!(!as_marked(&found(0, "literal"), &plain));
        // With one: exactly as many, of that code.
        assert!(as_marked(&found(2, "literal"), &two));
        assert!(!as_marked(&found(1, "literal"), &two));
        assert!(!as_marked(&found(3, "literal"), &two));
        assert!(!as_marked(&found(2, "syntax"), &two));
        // Words after the code aren't a count.
        let words = marked("// error: literal extra x2 times");
        assert!(as_marked(&found(1, "literal"), &words));
        assert_eq!(shown(&found(2, "literal")), "[main.kav:2 literal x2]");
    }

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
        // A dependency's file is that file, not the project's of its name.
        let mut case = case;
        case.files = vec![
            ("kavach.toml".into(), String::new()),
            ("libs/shapes/kavach.toml".into(), String::new()),
        ];
        for file in ["libs/shapes/kavach.toml", "/tmp/x/libs/shapes/kavach.toml"] {
            let line =
                format!(r#"{{"file":"{file}","line":6,"severity":"error","code":"settings"}}"#);
            assert_eq!(
                message(&line, &case).unwrap().file,
                "libs/shapes/kavach.toml"
            );
        }
        // A warning in a fixture isn't the case's; an error there is.
        case.shared = vec![("src/forge.kav".into(), String::new())];
        for (severity, kept) in [("warning", false), ("error", true)] {
            let line = format!(
                r#"{{"file":"src/forge.kav","line":3,"severity":"{severity}","code":"unused"}}"#
            );
            assert_eq!(message(&line, &case).is_some(), kept, "{severity}");
        }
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
