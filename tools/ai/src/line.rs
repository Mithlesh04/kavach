// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach do` and the MCP tool's command (spec 13.8, 13.15): a line of
//! one or several commands. `|` gives what the one before found to the
//! next, `&&` goes on only when it worked, and `;` always.

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

/// The commands a line takes, short and long: none that publishes, spends
/// or answers for a person, as `approve` does.
const COMMANDS: &str = "o outline f find u callers r read n count q query context e edit \
    rename mv move rm delete c check x run t test v eval p output fix fmt";

/// Those whose answer is made short (spec 13.14).
const LONG_ANSWERS: &[&str] = &["check", "run", "test", "eval"];

/// Those that take what another found: none that changes anything.
const AFTER_PIPE: &[&str] = &[
    "r", "read", "n", "count", "o", "outline", "u", "callers", "context", "q", "query",
];

/// How many names after a `|` are asked about one by one.
const MOST: usize = 20;

/// Who runs the commands, and what they read.
pub struct Runs<'a> {
    /// This `kavach`.
    pub program: &'a Path,
    /// The new code, for the first `edit`.
    pub code: &'a str,
    /// The folder they run in, if it isn't the current one.
    pub dir: &'a str,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Joined {
    /// The first, or after a `;`.
    Always,
    /// After a `&&`.
    IfWorked,
    /// After a `|`.
    Given,
}

/// What the commands of `line` say, and whether the last one worked.
pub fn run_line(line: &str, runs: &Runs) -> Result<(String, bool), String> {
    let steps = steps(line)?;
    for (_, words) in &steps {
        allowed(words)?;
    }
    if steps.is_empty() {
        return Err("no command".to_string());
    }
    let several = steps
        .iter()
        .filter(|(how, _)| *how != Joined::Given)
        .count()
        > 1;
    let mut code = Some(runs.code);
    let mut out = String::new();
    // What the last command said, not shown yet: the next may take it.
    let (mut said, mut worked, mut over) = (String::new(), true, false);
    for (how, words) in &steps {
        match how {
            // What a pipe did not find, nothing after it can take.
            Joined::Given if over || !worked => continue,
            Joined::Given => (said, worked) = given(words, &said, runs)?,
            Joined::IfWorked if over || !worked => over = true,
            _ => {
                over = false;
                out += &std::mem::take(&mut said);
                if several {
                    out += &format!("> {}\n", words.join(" "));
                }
                let input = match takes_code(words) || steps.len() == 1 {
                    true => code.take().unwrap_or(""),
                    false => "",
                };
                (said, worked) = one(words, input, runs)?;
            }
        }
    }
    Ok((out + &said, worked))
}

/// Whether `line` has an `edit` that needs new code.
pub fn needs_code(line: &str) -> bool {
    steps(line).is_ok_and(|all| all.iter().any(|(_, words)| takes_code(words)))
}

fn takes_code(words: &[String]) -> bool {
    let op = words.get(1).map_or("", String::as_str);
    matches!(words[0].as_str(), "e" | "edit")
        && !matches!(op, "delete" | "text" | "add-field" | "add-param")
}

/// Runs `words`, a command after a `|`, on what the one before `said`.
fn given(words: &[String], said: &str, runs: &Runs) -> Result<(String, bool), String> {
    let by_place = matches!(words[0].as_str(), "r" | "read" | "n" | "count");
    let mut found: Vec<String> = Vec::new();
    let mut more = String::new();
    for line in said.lines() {
        match found_on(line, by_place) {
            Some(one) if !found.contains(&one) => found.push(one),
            Some(_) => {}
            None => more = format!("{line}\n"),
        }
    }
    if found.is_empty() {
        return Ok((said.to_string(), false));
    }
    if by_place || matches!(words[0].as_str(), "o" | "outline") {
        let all = [words, &found].concat();
        let (said, worked) = one(&all, "", runs)?;
        return Ok((said + &more, worked));
    }
    let (mut out, mut worked) = (String::new(), true);
    for name in found.iter().take(MOST) {
        let mut all = words.to_vec();
        let options = words.iter().position(|w| w.starts_with("--"));
        all.insert(options.unwrap_or(words.len()), name.clone());
        let (said, fine) = one(&all, "", runs)?;
        if found.len() > 1 {
            out += &format!("# {name}\n");
        }
        out += &said;
        worked &= fine;
    }
    if found.len() > MOST {
        out += &format!("{} more were found\n", found.len() - MOST);
    }
    Ok((out + &more, worked))
}

/// What a line of `find` or `callers` names: `shop:3-9 fn total` the place
/// or `shop.total`, and `shop:16 in total: sum += 1` the function it is in.
fn found_on(line: &str, by_place: bool) -> Option<String> {
    let mut words = line.split(' ');
    let place = words.next()?.trim_end_matches(':');
    let (file, lines) = place.rsplit_once(':')?;
    if !lines.starts_with(|c: char| c.is_ascii_digit()) {
        return None;
    }
    let (kind, name) = (words.next(), words.next());
    let name = name.map(|n| n.trim_end_matches(':'));
    // By its path, when several files have one module.
    let by_path = file.contains(['/', '\\']);
    let full = |name: &str| match by_path {
        true => name.to_string(),
        false => format!("{file}.{name}"),
    };
    Some(match (kind, name) {
        (Some("module"), _) if !by_path => file.to_string(),
        (Some("in"), Some(name)) if !(by_path && by_place) => full(name),
        (Some("module" | "test") | None, _) | (_, None) => place.to_string(),
        _ if by_place || place.len() < line.find(' ')? => place.to_string(),
        // `let sum in Order.total`.
        (Some("let"), Some(name)) => match words.nth(1) {
            Some(of) => full(&format!("{of}.{name}")),
            None => full(name),
        },
        (_, Some(name)) => full(name),
    })
}

fn allowed(words: &[String]) -> Result<(), String> {
    let name = &words[0];
    if !COMMANDS.split_whitespace().any(|c| c == name) {
        return Err(format!("`{name}` isn't offered here: a person runs it"));
    }
    if words.iter().any(|w| w == "--real-ai") {
        return Err("`--real-ai` costs money: a person runs it".to_string());
    }
    Ok(())
}

/// What one command says, and whether it worked.
fn one(words: &[String], input: &str, runs: &Runs) -> Result<(String, bool), String> {
    let mut words = words.to_vec();
    let name = words[0].clone();
    if LONG_ANSWERS.contains(&name.as_str()) && words.get(1).is_none_or(|w| w != "--short") {
        words.insert(1, "--short".to_string());
    }
    let mut command = Command::new(runs.program);
    command
        .args(&words)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if !runs.dir.is_empty() {
        command.current_dir(runs.dir);
    }
    let said = |e: std::io::Error| format!("can't run `{name}`: {e}");
    let mut child = command.spawn().map_err(said)?;
    if let Some(mut stdin) = child.stdin.take() {
        // One that reads no code may have ended.
        let _ = stdin.write_all(input.as_bytes());
    }
    let out = child.wait_with_output().map_err(said)?;
    let all = [out.stdout, out.stderr].concat();
    Ok((
        String::from_utf8_lossy(&all).into_owned(),
        out.status.success(),
    ))
}

/// A word of a line, without its quotes, and where it is there.
struct Word {
    text: String,
    quoted: bool,
    from: usize,
    to: usize,
}

/// The commands of `line`, each with how it is joined to the one before.
fn steps(line: &str) -> Result<Vec<(Joined, Vec<String>)>, String> {
    let words = words(line)?;
    let mut out = Vec::new();
    let mut how = Joined::Always;
    let mut i = 0;
    while i < words.len() {
        if out.is_empty() && matches!(words[i].text.as_str(), "kavach" | "kv") {
            i += 1;
            continue;
        }
        let joins = |w: &Word| !w.quoted && matches!(w.text.as_str(), "|" | "&&" | ";");
        let mut end = (i..words.len())
            .find(|n| joins(&words[*n]))
            .unwrap_or(words.len());
        if end == i {
            return Err(format!("no command before or after `{}`", words[i].text));
        }
        let mut step: Vec<String> = words[i..end].iter().map(|w| w.text.clone()).collect();
        if matches!(step[0].as_str(), "v" | "eval") {
            let first = expression(&words[i..end]).map(|n| n + i);
            // An expression with no quotes around it goes on to the end of
            // the line: it may have `|>` and quotes of its own.
            if let Some(first) = first.filter(|n| !(words[*n].quoted && n + 1 == end)) {
                step.truncate(first - i);
                step.push(line[words[first].from..].trim_end().to_string());
                end = words.len();
            }
        }
        if how == Joined::Given && !AFTER_PIPE.contains(&step[0].as_str()) {
            return Err(format!(
                "`{}` can't take what `|` gives: `read`, `count`, `outline`, `callers`, `context` and `query` do",
                step[0]
            ));
        }
        out.push((how, step));
        if let Some(join) = words.get(end) {
            how = match join.text.as_str() {
                "|" => Joined::Given,
                "&&" => Joined::IfWorked,
                _ => Joined::Always,
            };
            if end + 1 == words.len() {
                return Err(format!("no command before or after `{}`", join.text));
            }
        }
        i = end + 1;
    }
    Ok(out)
}

/// Which word of an `eval` starts its expression, after the options.
fn expression(words: &[Word]) -> Option<usize> {
    let mut i = 1;
    while let Some(w) = words.get(i) {
        if w.quoted || !w.text.starts_with("--") {
            return Some(i);
        }
        i += if w.text == "--short" { 1 } else { 2 };
    }
    None
}

/// `line` in words, as a shell makes them: `"a b"` and `'a b'` are one,
/// and `\\"` in the first is a quote. Any other `\\` is itself, as in a
/// path on Windows.
fn words(line: &str) -> Result<Vec<Word>, String> {
    let mut out = Vec::new();
    let mut word: Option<Word> = None;
    let mut quote = None;
    let mut chars = line.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        if quote.is_none() && c.is_whitespace() {
            out.extend(word.take());
            continue;
        }
        let now = word.get_or_insert(Word {
            text: String::new(),
            quoted: matches!(c, '"' | '\''),
            from: at,
            to: at,
        });
        now.to = at + c.len_utf8();
        match (quote, c) {
            (Some('"'), '\\') if matches!(chars.peek(), Some((_, '"' | '\\'))) => {
                now.text.extend(chars.next().map(|(_, c)| c));
            }
            (Some(q), _) if c == q => {
                quote = None;
                // More after the quote: `"a".len()` is no quoted word.
                let goes_on = chars.peek().is_some_and(|(_, c)| !c.is_whitespace());
                now.quoted &= !goes_on;
            }
            (None, '"' | '\'') => quote = Some(c),
            _ => now.text.push(c),
        }
    }
    if let Some(q) = quote {
        return Err(format!("a {q} in the command has no end"));
    }
    out.extend(word);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn split(line: &str) -> Vec<(Joined, Vec<String>)> {
        steps(line).unwrap_or_else(|e| panic!("{line}: {e}"))
    }

    #[test]
    fn a_line_is_split_as_a_shell_does() {
        for (line, words) in [
            (
                "r orders.total  cart:3",
                &["r", "orders.total", "cart:3"][..],
            ),
            ("kv r orders", &["r", "orders"]),
            (r#"v "f(\"a b\")""#, &["v", "f(\"a b\")"]),
            (r#"v 'f("a\n")'"#, &["v", r#"f("a\n")"#]),
            (r"r src\orders.kav", &["r", r"src\orders.kav"]),
            (r#"f """#, &["f", ""]),
            ("f ^(a|b)$", &["f", "^(a|b)$"]),
            ("f 'a | b'", &["f", "a | b"]),
        ] {
            assert_eq!(
                split(line),
                [(
                    Joined::Always,
                    words.iter().map(|w| w.to_string()).collect()
                )]
            );
        }
        assert!(split("").is_empty());
        assert!(steps("v \"a").is_err());
    }

    #[test]
    fn an_expression_needs_no_quotes_around_it() {
        for (line, words) in [
            (r#"v "f(1)""#, &["v", "f(1)"][..]),
            (r#"v 'f("a")'"#, &["v", r#"f("a")"#]),
            ("v 1 + 1", &["v", "1 + 1"]),
            (r#"eval f("a  b")"#, &["eval", r#"f("a  b")"#]),
            (r#"v "a" + "b""#, &["v", r#""a" + "b""#]),
            (r#"v "a".upper()"#, &["v", r#""a".upper()"#]),
            ("v --in cart tax(1, 2)", &["v", "--in", "cart", "tax(1, 2)"]),
            (r#"v --in cart "tax(1)""#, &["v", "--in", "cart", "tax(1)"]),
            ("v --short 1 - 2", &["v", "--short", "1 - 2"]),
            ("v 1 |> f() && g()", &["v", "1 |> f() && g()"]),
            ("v", &["v"]),
        ] {
            assert_eq!(split(line)[0].1, words, "{line}");
            assert_eq!(split(line).len(), 1, "{line}");
        }
    }

    #[test]
    fn several_commands_are_joined() {
        let line = "f total | r && v \"f(1)\" ; c";
        let hows: Vec<(Joined, String)> = (split(line).into_iter())
            .map(|(how, words)| (how, words.join(" ")))
            .collect();
        let wanted = [
            (Joined::Always, "f total"),
            (Joined::Given, "r"),
            (Joined::IfWorked, "v f(1)"),
            (Joined::Always, "c"),
        ];
        assert_eq!(hows, wanted.map(|(how, words)| (how, words.to_string())));
        for (line, why) in [
            ("f total |", "no command before or after `|`"),
            ("&& c", "no command before or after `&&`"),
            ("f a | | r", "no command before or after `|`"),
            ("f total | rm", "`rm` can't take"),
            ("f total | e delete", "`e` can't take"),
        ] {
            let said = steps(line).unwrap_err();
            assert!(said.contains(why), "{line}: {said}");
        }
    }

    #[test]
    fn a_line_of_an_answer_names_a_place_and_a_name() {
        for (line, place, name) in [
            ("shop:3-9 fn total", "shop:3-9", "shop.total"),
            ("shop:3 method Order.total", "shop:3", "shop.Order.total"),
            ("shop:1-20 module", "shop", "shop"),
            (
                "shop:16 in Order.paid: sum += 1",
                "shop.Order.paid",
                "shop.Order.paid",
            ),
            ("shop:16: print(1)", "shop:16", "shop:16"),
            ("src/a.kav:16 in total: x", "src/a.kav:16", "total"),
            (
                "shop:7 let sum in Order.total",
                "shop:7",
                "shop.Order.total.sum",
            ),
            ("shop:9 test it sums", "shop:9", "shop:9"),
        ] {
            assert_eq!(found_on(line, true).as_deref(), Some(place), "{line}");
            assert_eq!(found_on(line, false).as_deref(), Some(name), "{line}");
        }
        assert_eq!(found_on("no name has `x` in it", true), None);
        assert_eq!(found_on("9 more: --all lists them", true), None);
    }
}
