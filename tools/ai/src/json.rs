// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach check --format json` (spec 13.6): one compact line per message;
//! and `kavach audit --format json` (10.5), one per thing it lists.

use kavach_driver::{Compiled, Severity};

/// Every message as a JSON object, one per line; with `context`, each
/// has the line of code it is about.
pub fn messages_json(c: &Compiled, context: bool) -> String {
    let mut out = String::new();
    for m in &c.messages {
        let start = m.span.start as usize;
        let line_start = c.src[..start].rfind('\n').map_or(0, |i| i + 1);
        let col = c.src[line_start..start].chars().count() + 1;
        let severity = match m.severity {
            Severity::Error => "error",
            Severity::Warning => "warning",
        };
        out.push_str(&format!(
            "{{\"file\":{},\"line\":{},\"col\":{col},\"severity\":\"{severity}\",\"code\":\"{}\",\"message\":{}}}\n",
            quote(&c.shown_location(m.span.start).0),
            c.shown_location(m.span.start).1,
            m.code,
            quote(&m.text)
        ));
        // The fix the compiler knows, as an edit (spec 13.6).
        if let Some((replace, with, safe)) = kavach_lsp::fix_of(c, m) {
            out.pop();
            out.pop();
            out.push_str(&format!(
                ",\"fix\":{{\"replace\":{},\"with\":{},\"safe\":{safe}}}}}\n",
                quote(&replace),
                quote(&with)
            ));
        }
        if context {
            let end = c.src[start..].find('\n').map_or(c.src.len(), |i| start + i);
            let line = c.src[line_start..end].trim_end();
            out.truncate(out.len() - 2);
            out.push_str(&format!(",\"source\":{}}}\n", quote(line)));
        }
    }
    out
}

/// The messages, one line each, after the place each is about: the errors
/// first, then the `warnings` if asked, and no more than 20 (spec 13.14).
pub fn messages_short(c: &Compiled, warnings: bool) -> String {
    let (errors, mut others): (Vec<_>, Vec<_>) =
        (c.messages.iter()).partition(|m| m.severity == Severity::Error);
    others.retain(|_| warnings);
    let count = errors.len() + others.len();
    let mut out = String::new();
    for (i, m) in errors.iter().chain(&others).take(20).enumerate() {
        let (file, line) = c.shown_location(m.span.start);
        let kind = if i < errors.len() { "" } else { "warning " };
        let text = m.text.replace('\n', " ");
        out += &format!("{file}:{line} {kind}{}: {text}\n", m.code);
    }
    if count > 20 {
        out += &format!("… {} more\n", count - 20);
    }
    out
}

/// A program that couldn't be checked, as one JSON line: its error is
/// about `kavach.toml` (code `settings`, spec 13.6) when the place it
/// names, its last line `  --> file:line[:col]`, is that file; otherwise
/// it is another kind (`check`), a file that can't be read.
pub fn unchecked_json(error: &str) -> String {
    let (message, mut file) = error.rsplit_once("\n  --> ").unwrap_or((error, ""));
    // The numbers after the file, read from the right: a Windows path
    // has a `:` of its own.
    let mut numbers = Vec::new();
    while let Some((rest, n)) = file.rsplit_once(':')
        && numbers.len() < 2
        && let Ok(n) = n.parse::<u32>()
    {
        numbers.insert(0, n);
        file = rest;
    }
    let (line, col) = match numbers[..] {
        [line, col] => (line, col),
        [line] => (line, 1),
        _ => (1, 1),
    };
    let code = match file.ends_with("kavach.toml") {
        true => "settings",
        false => "check",
    };
    format!(
        "{{\"file\":{},\"line\":{line},\"col\":{col},\"severity\":\"error\",\"code\":\"{code}\",\"message\":{}}}\n",
        quote(file),
        quote(message)
    )
}

/// One error found after the front end, at a file's line, as one JSON
/// line: a board's `no_heap` refusal (code `board`, spec 10.19).
pub fn line_json(file: &str, line: usize, code: &str, message: &str) -> String {
    format!(
        "{{\"file\":{},\"line\":{line},\"col\":1,\"severity\":\"error\",\"code\":\"{code}\",\"message\":{}}}\n",
        quote(file),
        quote(message)
    )
}

/// One thing `kavach audit --format json` lists (spec 10.5), as one JSON
/// line: the list it is in, where it is, when it has a place, and what it is.
pub fn audit_json(list: &str, place: Option<(&str, usize)>, what: &str) -> String {
    let place = place.map_or(String::new(), |(file, line)| {
        format!("\"file\":{},\"line\":{line},", quote(file))
    });
    format!(
        "{{\"list\":{},{place}\"what\":{}}}\n",
        quote(list),
        quote(what)
    )
}

/// A JSON string literal.
fn quote(text: &str) -> String {
    let mut out = String::from("\"");
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}
