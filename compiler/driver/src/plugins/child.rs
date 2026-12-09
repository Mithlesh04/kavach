// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What a plugin's host program checks (spec 8.10): the plugin's source
//! as the module `mod_code`, the game's types and capabilities as
//! `host`, and a check that each method of the game's interface has its
//! function. A plugin may use only `std`'s pure modules, and none of
//! what reaches outside a capability; each is an error with its line.

use super::glue::PURE;
use crate::project::Source;
use crate::{Compiled, Severity};
use kavach_lexer::{Keyword, TokenKind};
use kavach_runtime_core::json::{self, Tree};

/// The first line the game sends: the plugin's name and source, the
/// game's declarations and checks, and each call's steps.
pub struct Load {
    pub name: String,
    pub host: String,
    pub checks: String,
    pub source: String,
    pub steps: u64,
}

impl Load {
    /// Reads the line `std.plugin` writes.
    pub fn read(line: &str) -> Option<Load> {
        let Ok(Tree::Object(fields)) = json::parse(line, &json::Limits::default()) else {
            return None;
        };
        let text = |name: &str| match fields.iter().find(|(k, _)| k == name) {
            Some((_, Tree::Text(t))) => Some(t.clone()),
            _ => None,
        };
        let steps = match fields.iter().find(|(k, _)| k == "steps") {
            Some((_, Tree::Int(n))) => (*n).max(1) as u64,
            _ => return None,
        };
        Some(Load {
            name: text("name")?,
            host: text("host")?,
            checks: text("checks")?,
            source: text("source")?,
            steps,
        })
    }
}

/// The files the host program checks, and the plugin's uses of what a
/// plugin can't have, each as `name:line: text`.
pub fn child_sources(load: &Load) -> (Vec<Source>, Vec<String>) {
    let source = |path: &str, module: &str, text: String| Source {
        path: path.to_string(),
        module: module.to_string(),
        text,
        package: String::new(),
    };
    let mut names = Vec::new();
    for item in kavach_parser::parse(&load.host).file.items {
        match item.kind {
            kavach_ast::ItemKind::Type(t) => names.push(t.name.name),
            kavach_ast::ItemKind::Capability(c) => names.push(c.name.name),
            _ => {}
        }
    }
    let uses: Vec<&str> = load
        .host
        .lines()
        .filter(|l| l.starts_with("use "))
        .collect();
    let checks = format!(
        "{}\nuse host.{{{}}}\nuse mod_code\n{}",
        uses.join("\n"),
        names.join(", "),
        load.checks
    );
    let sources = vec![
        source(&load.name, "mod_code", load.source.clone()),
        source("host.kav", "host", load.host.clone()),
        source("checks.kav", "kv_checks", checks),
    ];
    (sources, forbidden(&load.name, &load.source))
}

/// Keywords and names a plugin can't use: what runs outside the
/// interpreter's one thread, or reaches past a capability.
const WORDS: &[&str] = &[
    "unsafe",
    "extern",
    "agent",
    "spawn",
    "parallel_map",
    "embed_file",
    "embed_dir",
    "gpu",
];

fn forbidden(name: &str, src: &str) -> Vec<String> {
    let mut out = Vec::new();
    let tokens = kavach_lexer::lex(src).tokens;
    let line = |at: u32| src[..at as usize].matches('\n').count() + 1;
    for (i, t) in tokens.iter().enumerate() {
        let word = t.span.text(src);
        let named = matches!(t.kind, TokenKind::Ident | TokenKind::Keyword(_));
        if named && WORDS.contains(&word) {
            out.push(format!(
                "{name}:{}: `{word}` can't be used in a plugin (spec 8.10)",
                line(t.span.start)
            ));
        }
        // `use std.<module>`: only the pure ones.
        if t.kind == TokenKind::Keyword(Keyword::Use) {
            let next: Vec<&str> = tokens[i + 1..]
                .iter()
                .take(3)
                .map(|t| t.span.text(src))
                .collect();
            if let ["std", ".", module] = next.as_slice()
                && !PURE.contains(module)
            {
                out.push(format!(
                    "{name}:{}: `std.{module}` can't be used by a plugin (spec 8.10)",
                    line(t.span.start)
                ));
            }
        }
    }
    out
}

/// The errors of a checked plugin, each as `name:line: text`, and those
/// of the checks as what is missing or doesn't fit.
pub fn rejected(c: &Compiled, load: &Load) -> Vec<String> {
    let mut out = Vec::new();
    for m in c.messages.iter().filter(|m| m.severity == Severity::Error) {
        let at = c
            .files
            .partition_point(|f| f.start <= m.span.start)
            .saturating_sub(1);
        let Some(file) = c.files.get(at) else {
            continue;
        };
        let start = file.start as usize;
        let line = c.src[start..m.span.start as usize].matches('\n').count() + 1;
        let text = match file.path.as_str() {
            "host.kav" => format!("the game's declarations: {}", m.text),
            "checks.kav" => {
                let line_text = c.src[start..].lines().nth(line - 1).unwrap_or("");
                let method = line_text.split("mod_code.").nth(1).unwrap_or("").trim();
                if m.text.contains("not defined") || m.text.contains("has no") {
                    format!(
                        "{}: `{method}` is missing: the game's interface has it",
                        load.name
                    )
                } else {
                    format!(
                        "{}: `{method}` doesn't fit the game's interface: {}",
                        load.name, m.text
                    )
                }
            }
            _ => format!("{}:{line}: {}", load.name, m.text),
        };
        if !out.contains(&text) {
            out.push(text);
        }
    }
    out
}

/// A line the host program writes: `"Loaded"`, `{"Rejected": …}`,
/// `{"Reply": …}` or `{"Ask": …}`, as `std.plugin` reads them.
pub fn reply_text(kind: &str, fields: Vec<(&str, Tree)>) -> String {
    if fields.is_empty() {
        return json::write(&Tree::Text(kind.to_string()), 0);
    }
    let inner = fields
        .into_iter()
        .map(|(k, v)| (k.to_string(), v))
        .collect();
    json::write(
        &Tree::Object(vec![(kind.to_string(), Tree::Object(inner))]),
        0,
    )
}
