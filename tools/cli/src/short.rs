// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `--short` and `kavach output` (spec 13.14): a command run as a program
//! of its own, its whole output kept in `.kavach/output.txt`, and a short
//! answer made from it.

use kavach_runtime_process::{Event, close, kill, next, start};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Duration, Instant};

/// Set, to its name, for the command that `--short` runs: its messages are
/// one line each.
const SHORT: &str = "KAVACH_SHORT";

const COMMANDS: &[(&str, &str)] = &[("x", "run"), ("t", "test"), ("c", "check"), ("v", "eval")];

/// The seconds a program may run, unless `--limit` says otherwise.
const LIMIT: u64 = 30;
/// The most output that is kept, in bytes: a program that prints for ever
/// would fill the disk.
const MOST: usize = 50_000_000;
/// The longest line an answer has, in characters.
const WIDE: usize = 400;

/// How many of the first and last lines an answer shows, when it has more
/// than `whole`.
struct Shown {
    whole: usize,
    first: usize,
    last: usize,
}

/// The program's messages as the short answer has them, when this command
/// makes one: only `check` lists warnings.
pub(crate) fn messages(c: &kavach_driver::Compiled) -> Option<String> {
    let command = std::env::var_os(SHORT)?;
    Some(kavach_ai::messages_short(c, command == "check"))
}

/// Whether `args` ask for a short answer: another process then does the
/// work.
pub(crate) fn is_asked(args: &[String]) -> bool {
    asked(args).is_some()
}

/// The command `args` want a short answer of, and its time limit. The two
/// options go anywhere, but for `run` before the file: what follows it is
/// the program's.
fn asked(args: &[String]) -> Option<(Vec<String>, u64)> {
    let (name, rest) = args.split_first()?;
    let (letter, command) = COMMANDS
        .iter()
        .find(|(s, long)| name == s || name == long)?;
    let (mut short, mut limit) = (name == letter, LIMIT);
    let mut out = vec![command.to_string()];
    let mut rest = rest.iter().peekable();
    while let Some(arg) = rest.next() {
        let seconds = rest.peek().and_then(|n| n.parse::<u64>().ok());
        match (arg.as_str(), seconds.filter(|n| *n > 0)) {
            ("--short", _) => short = true,
            ("--limit", Some(n)) => {
                limit = n;
                rest.next();
            }
            _ => {
                out.push(arg.clone());
                if arg == "--" || *command == "run" && !arg.starts_with('-') {
                    out.extend(rest.by_ref().cloned());
                    break;
                }
            }
        }
    }
    short.then_some((out, limit))
}

/// Answers `args` when they ask for a short answer, of a command.
pub(crate) fn answer(args: &[String]) -> Option<ExitCode> {
    let (asked, limit) = asked(args)?;
    Some(match run(&asked, limit) {
        Ok((text, code)) => {
            print!("{text}");
            ExitCode::from(code)
        }
        Err(why) => crate::problem(&why),
    })
}

/// Where the output is kept: in the project, or in the folder this is.
fn kept() -> PathBuf {
    let root = crate::project::root().unwrap_or_default();
    root.join(".kavach").join("output.txt")
}

/// Runs `kavach` with `args`, keeps what it prints, and gives the short
/// answer and the exit code.
fn run(args: &[String], limit: u64) -> Result<(String, u8), String> {
    let me = std::env::current_exe().map_err(|e| e.to_string())?;
    let path = kept();
    let said = |e: std::io::Error| format!("can't keep the output in {}: {e}", path.display());
    std::fs::create_dir_all(path.parent().unwrap_or(Path::new("."))).map_err(said)?;
    let file = std::fs::File::create(&path).map_err(said)?;
    let mut file = std::io::BufWriter::new(file);
    writeln!(file, "kavach {}", args.join(" ").replace('\n', " ")).map_err(said)?;
    let setup = ["", SHORT, &args[0]].map(String::from);
    let id = start(&me.to_string_lossy(), args, &setup).map_err(|e| format!("{e:?}"))?;
    let began = Instant::now();
    let (mut size, mut stopped) = (0, None);
    let code = loop {
        let Some(event) = next(id) else {
            file.flush().map_err(said)?;
            if stopped.is_none() && began.elapsed() > Duration::from_secs(limit) {
                let s = if limit == 1 { "" } else { "s" };
                stopped = Some(format!("stopped after {limit} second{s} (`--limit`)"));
                kill(id);
            }
            std::thread::sleep(Duration::from_millis(2));
            continue;
        };
        match event {
            Event::Ended(exit) => break exit.code,
            Event::Out(line) | Event::Err(line) => {
                size += line.len() + 1;
                if size < MOST {
                    writeln!(file, "{line}").map_err(said)?;
                } else if stopped.is_none() {
                    stopped = Some("stopped: it printed more than 50 MB".to_string());
                    kill(id);
                }
            }
        }
    };
    close(id);
    let code = match &stopped {
        Some(why) => {
            writeln!(file, "{why}").map_err(said)?;
            124
        }
        None => u8::try_from(code).unwrap_or(1),
    };
    writeln!(file, "exit code {code}").map_err(said)?;
    file.flush().map_err(said)?;
    drop(file);
    Ok((output(&[])?, code))
}

/// `kavach output`: the short answer again, some lines of the output, or
/// those with a text.
pub(crate) fn output(asked: &[&str]) -> Result<String, String> {
    let text = std::fs::read(kept()).map_err(|_| {
        "no output is kept here: run a command with `--short` first (spec 13.14)".to_string()
    })?;
    let text = String::from_utf8_lossy(&text);
    let mut lines = text.lines();
    let command = lines.next().unwrap_or_default();
    let mut lines: Vec<&str> = lines.collect();
    let code = lines.last().and_then(|l| l.strip_prefix("exit code "));
    if code.is_some() {
        lines.pop();
    }
    let numbered = |(i, line): (usize, &str)| format!("{}: {}\n", i + 1, cut(line));
    match asked {
        [] => Ok(format!(
            "{}{}",
            short(command, &lines),
            ended(command, code)
        )),
        ["--find", wanted] => {
            let all = lines.iter().copied().enumerate();
            let pattern = kavach_ai::Wanted::new(wanted);
            let found: Vec<String> = (all.filter(|(_, l)| pattern.is_in(l)))
                .map(numbered)
                .collect();
            if found.is_empty() {
                return Err(format!("no line of `{command}` has `{wanted}`"));
            }
            let more = found.len().saturating_sub(100);
            let mut out = found[..found.len() - more].concat();
            if more > 0 {
                out += &format!("… {more} more lines have it\n");
            }
            Ok(out)
        }
        [range] => {
            let (a, b) = range.split_once('-').unwrap_or((range, range));
            let (Ok(a), Ok(b)) = (a.parse::<usize>(), b.parse::<usize>()) else {
                return Err(format!(
                    "`{range}` isn't a line or a range of lines: `40-80`"
                ));
            };
            if a == 0 || a > b || a > lines.len() {
                let count = lines.len();
                return Err(format!("the output has {count} lines, counted from 1"));
            }
            let shown = lines[a - 1..b.min(lines.len())].iter();
            Ok(shown.map(|l| format!("{l}\n")).collect())
        }
        _ => Err("`kavach output` takes lines, `40-80`, or `--find <text>`".to_string()),
    }
}

/// How the command ended, when there is something to say.
fn ended(command: &str, code: Option<&str>) -> String {
    match code {
        Some("0") if command.starts_with("kavach check") => "ok\n".to_string(),
        Some("0") => String::new(),
        Some(code) => format!("exit code {code}\n"),
        None => "the command didn't end: it was stopped, or is still running\n".to_string(),
    }
}

/// The short answer of `command`, which printed `lines`.
fn short(command: &str, lines: &[&str]) -> String {
    let (kept, shown): (Vec<&str>, Shown) = match command.split(' ').nth(1) {
        Some("test") => (
            failed(lines),
            Shown {
                whole: 60,
                first: 50,
                last: 3,
            },
        ),
        Some("check") => {
            let fine = |l: &&str| !l.ends_with(": no errors");
            (
                lines.iter().copied().filter(fine).collect(),
                Shown {
                    whole: 60,
                    first: 50,
                    last: 3,
                },
            )
        }
        _ => (
            lines.to_vec(),
            Shown {
                whole: 40,
                first: 10,
                last: 20,
            },
        ),
    };
    let line = |l: &&str| format!("{}\n", cut(l));
    if kept.len() <= shown.whole {
        return kept.iter().map(line).collect();
    }
    let (from, to) = (shown.first, kept.len() - shown.last);
    let left = to - from;
    // Lines of a filtered answer have other numbers in the whole output.
    let whole = match kept.len() == lines.len() {
        true => format!("kavach output {}-{to}", from + 1),
        false => "kavach output --find <text>".to_string(),
    };
    let first: String = kept[..from].iter().map(line).collect();
    let last: String = kept[to..].iter().map(line).collect();
    format!("{first}… {left} lines left out: {whole}\n{last}")
}

/// What `kavach test` printed but for what passed, what is weakly tested
/// and the ways to fix a crash, which `kavach fix` shows.
fn failed<'a>(lines: &[&'a str]) -> Vec<&'a str> {
    let end = (lines.iter())
        .position(|l| {
            l.starts_with("weakly tested (no contract") || l.starts_with("nothing checked by hand")
        })
        .unwrap_or(lines.len());
    let mut out = Vec::new();
    let (mut in_fixes, mut fixes) = (false, false);
    for l in &lines[..end] {
        in_fixes = l.starts_with("  How to fix") || in_fixes && l.starts_with("    ");
        fixes |= in_fixes;
        if !in_fixes && !l.starts_with('✓') && !l.starts_with("seed ") {
            out.push(*l);
        }
    }
    if fixes {
        out.push("ways to fix one: kavach fix <file>:<line>");
    }
    out
}

/// `line`, cut when it is very long.
fn cut(line: &str) -> String {
    let count = line.chars().count();
    if count <= WIDE {
        return line.to_string();
    }
    let first: String = line.chars().take(WIDE).collect();
    format!("{first}… ({count} characters)")
}
