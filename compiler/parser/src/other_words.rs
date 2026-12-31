// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Words other languages start a line with (spec 13.6): `function`,
//! `enum`, `from x import y`, `delete`, `throw`, `defer`, `with open(…)`.
//! Each message shows Kavach's way with the program's own names. A word is
//! refused only where Kavach could not read it: a variable or a function
//! may have its name (spec 1.15).

use crate::parser::Parser;
use kavach_ast::Code;
use kavach_lexer::{Keyword, TokenKind};

/// Modules of other languages whose work a `std` module does.
const STD: [(&str, &str); 9] = [
    ("math", "math"),
    ("json", "json"),
    ("random", "random"),
    ("time", "time"),
    ("datetime", "time"),
    ("re", "regex"),
    ("fs", "fs"),
    ("logging", "log"),
    ("requests", "http"),
];

/// `use std.math` for Python's `math`, `use maths` for a file's.
fn use_of(module: &str) -> String {
    match STD.iter().find(|(theirs, _)| *theirs == module) {
        Some((_, ours)) => format!("use std.{ours}"),
        None => format!("use {module}"),
    }
}

/// The module a JavaScript path names: `maths` for `"./lib/maths.js"`.
fn module_of(path: &str) -> Option<String> {
    let last = path.rsplit('/').next()?;
    let name = last.split('.').next()?.replace('-', "_");
    let word = name.starts_with(|c: char| c.is_alphabetic())
        && name.chars().all(|c| c.is_alphanumeric() || c == '_');
    word.then_some(name)
}

/// The message for an import written as `word`, with `fix` the line to
/// write.
fn used(word: &str, fix: &str) -> String {
    match fix.starts_with("use std.") {
        true => format!("Kavach has no `{word}`: write `{fix}` (spec 10.2)"),
        false => format!(
            "Kavach has no `{word}`: write `{fix}`; Kavach's own modules start with `std.`, as in `use std.json` (spec 10.2)"
        ),
    }
}

impl Parser<'_> {
    /// At a word another language starts a declaration with: what to write
    /// instead. `in_body` inside a function, where no `fn` goes (3.1).
    pub(crate) fn other_word(&self, in_body: bool) -> Option<String> {
        let word = self.text();
        if self.at(&TokenKind::Hash) && self.nth_text(1) == "include" {
            return Some(
                "Kavach has no `#include`: write `use`, as in `use std.math` (spec 10.2)"
                    .to_string(),
            );
        }
        if !self.at(&TokenKind::Ident) {
            return None;
        }
        match word {
            "import" => return self.import(),
            "from" => return self.python_import(),
            _ => {}
        }
        // `abstract class Shape`, `data class Order`, `sealed interface Pet`.
        if let ("class" | "struct" | "interface", TokenKind::Ident) =
            (self.nth_text(1), self.nth(2))
            && matches!(
                word,
                "abstract" | "data" | "final" | "open" | "partial" | "sealed"
            )
        {
            let name = self.nth_text(2);
            return Some(match word {
                "abstract" => format!(
                    "Kavach has no `abstract class`: write an interface, `interface {name} {{ … }}`, with the methods each type must have (spec 2.8)"
                ),
                _ if self.nth_text(1) == "interface" => format!(
                    "Kavach has no `{word} interface`: write `interface {name} {{ … }}` (spec 2.8)"
                ),
                _ => format!(
                    "Kavach has no `{word} {}`: write a record type, `type {name} {{ … }}` (spec 2.4)",
                    self.nth_text(1)
                ),
            });
        }
        // `enum is Color`: a variable's type check (spec 2.15).
        let name = self.nth_text(1);
        if *self.nth(1) != TokenKind::Ident || name == "is" && *self.nth(2) != TokenKind::LParen {
            return None;
        }
        Some(match word {
            "function" | "func" | "fun" | "def" if *self.nth(2) == TokenKind::LParen => {
                let typed: Vec<String> = (self.parameter_names(2).iter())
                    .map(|n| match *n {
                        "self" => n.to_string(),
                        _ => format!("{n}: …"),
                    })
                    .collect();
                let params = typed.join(", ");
                if in_body {
                    let types = match typed.is_empty() {
                        true => "",
                        false => ", with a type for each parameter, such as `Int`",
                    };
                    format!(
                        "Kavach has no `{word}`, and a function inside another is a lambda: write `const {name} = ({params}) => …`{types}, or `fn {name}` at the top of the file (spec 3.1, 3.3)"
                    )
                } else {
                    format!(
                        "Kavach has no `{word}`: write `fn {name}({params}) -> …`, with a type for each `…`, such as `Int` or `String`; no `-> …` when it gives nothing back (spec 3.1)"
                    )
                }
            }
            "class" => format!(
                "Kavach has no `class` or `extends`: write a record type, `type {name} {{ … }}`, and an interface for what types share (spec 2.4, 2.8)"
            ),
            "struct" => format!("Kavach has no `struct`: write `type {name} {{ … }}` (spec 2.4)"),
            "enum" => {
                let variants = self.enum_variants();
                let shown = match variants.is_empty() {
                    true => "Red | Green".to_string(),
                    false => variants.join(" | "),
                };
                format!("Kavach has no `enum`: write `type {name} = {shown}` (spec 2.6)")
            }
            "impl" => match self.nth_text(2) {
                "for" => format!(
                    "Kavach has no `impl`: write `extend {} : {name} {{ … }}` (spec 2.8)",
                    self.nth_text(3)
                )
                .replace(" : ", ": "),
                _ => format!(
                    "Kavach has no `impl`: write methods inside `type {name} {{ … }}`, or in `extend {name} {{ … }}` (spec 2.5)"
                ),
            },
            "trait" | "protocol" => {
                format!("Kavach has no `{word}`: write `interface {name} {{ … }}` (spec 2.8)")
            }
            "mod" => format!(
                "Kavach has no `mod`: each `.kav` file in `src/` is a module already, so write `use {name}` where you need it (spec 10.1)"
            ),
            "module" | "package" | "namespace" => format!(
                "Kavach has no `{word}` line: a file is a module, named by where it is, so leave the line out (spec 10.1)"
            ),
            "static" => {
                "Kavach has no `static`: write `const name = …` at the top of the file (spec 1.4)"
                    .to_string()
            }
            // `val total = 1`, `int total = 1`: only a `provide` line starts
            // with two names and a `=` (spec 3.12).
            _ if *self.nth(2) == TokenKind::Eq && word != "provide" => format!(
                "a value is set with `const {name} = …`, or `let {name} = …` for a variable that changes; its type may follow the name, `{name}: Int` (spec 1.4)"
            ),
            _ => return None,
        })
    }

    /// At a word another language starts a statement with: what to write
    /// instead.
    pub(crate) fn other_line(&self) -> Option<String> {
        let word = self.text();
        let next = self.nth(1);
        let value = matches!(
            next,
            TokenKind::Ident | TokenKind::Keyword(Keyword::SelfValue)
        ) && self.nth_text(1) != "is";
        match (self.kind(), word) {
            (TokenKind::Ident, "del" | "delete") if value => Some(self.deletion(word)),
            (TokenKind::Ident, "throw" | "raise") if value || *next == TokenKind::StrStart => {
                Some(match self.thrown_text() {
                    Some(text) => format!(
                        "Kavach has no `{word}`: write `fail \"{text}\"`, in a function that says it can fail, `! Error`, and `catch` after the call (spec 5)"
                    ),
                    None => "Kavach has no `throw` or `raise`: write `fail`, as in `fail Empty`, and `catch` after the call (spec 5)".to_string(),
                })
            }
            (TokenKind::Ident, "test") if value && self.starts_block() => Some(format!(
                "a test's name is text: write `test \"{}\" {{ … }}` (spec 11.8)",
                self.nth_text(1).replace('_', " ")
            )),
            (TokenKind::Ident, "defer") if value => Some(
                "Kavach has no `defer`: a file or a connection closes by itself when nothing holds it any more, and a type of yours cleans up in `drop` (spec 6.1)"
                    .to_string(),
            ),
            (TokenKind::Ident, "global" | "nonlocal") if value && matches!(self.nth(2), TokenKind::Newline | TokenKind::Comma) => Some(format!(
                "Kavach has no `{word}`: a function changes nothing outside it, so take the value as an `inout` parameter, or give the new one back (spec 3.9)"
            )),
            (TokenKind::Ident, "yield") if value || matches!(next, TokenKind::Int(_) | TokenKind::StrStart) => Some(
                "Kavach has no `yield`: give a list, or send each value to a channel and give its `Receiver`, which is read as a stream (spec 2.22, 9.4)"
                    .to_string(),
            ),
            (TokenKind::Ident, "do") if *next == TokenKind::LBrace => Some(
                "Kavach has no `do`: write `while true { … }`, with `if done { break }` as its last line (spec 4.5)"
                    .to_string(),
            ),
            (TokenKind::Ident, "tool") if value && *self.nth(2) == TokenKind::LParen => Some(format!(
                "Kavach has no `tool`: what an agent may use is a method of a capability, `capability {{ … }}`, and a `can` line of the agent (spec 8.2, 8.3); a plain function is `fn {}(…)`",
                self.nth_text(1)
            )),
            (TokenKind::Ident, "parallel") if *next == TokenKind::LBrace => Some(
                "Kavach has no `parallel` block: run one call as a task with `spawn f(x)`, or a call for each item with `xs.parallel_map(f)` (spec 9.1, 9.3)"
                    .to_string(),
            ),
            (TokenKind::Ident, "loop") if *next == TokenKind::LBrace => Some(
                "Kavach has no `loop`: write `while true { … }` (spec 4.5)".to_string(),
            ),
            (TokenKind::Ident, "foreach")
                if value || *next == TokenKind::LParen && self.block_follows(1) =>
            {
                Some("Kavach has no `foreach`: write `for x in xs { … }` (spec 4.4)".to_string())
            }
            (TokenKind::Ident, "unless" | "until") if self.starts_block() => {
                let ours = if word == "unless" { "if" } else { "while" };
                Some(format!(
                    "Kavach has no `{word}`: write `{ours} not (…) {{ … }}` (spec 4.1)"
                ))
            }
            (TokenKind::Ident, "repeat") if self.starts_block() => Some(format!(
                "Kavach has no `repeat`: write `for _ in 0..{} {{ … }}` (spec 4.4)",
                self.written(1, self.line_len())
            )),
            (TokenKind::Ident, "when") if self.starts_block() => Some(
                "Kavach has no `when`: write `match`, as in `match day { 1 => … }` (spec 4.3)"
                    .to_string(),
            ),
            (TokenKind::Ident, "go")
                if value && matches!(self.nth(2), TokenKind::LParen | TokenKind::Dot) =>
            {
                Some(format!(
                    "Kavach has no `go`: write `spawn {}` (spec 9.1)",
                    self.written(1, self.line_len())
                ))
            }
            (TokenKind::Keyword(Keyword::With), _) if self.with_line() => Some(
                "what a test uses in place of the real thing goes on the test's own line: `test \"…\" with Ai = fake(answers: […]) {` (spec 11.8)"
                    .to_string(),
            ),
            (TokenKind::Keyword(Keyword::With), _)
                if value && matches!(self.nth(2), TokenKind::LParen | TokenKind::Dot) =>
            {
                Some(self.with_block())
            }
            _ => None,
        }
    }

    /// The text of `throw new Error("too big")` or `throw "too big"`.
    fn thrown_text(&self) -> Option<&str> {
        (2..self.line_len()).find_map(|i| match (self.nth(i - 1), self.nth(i), self.nth(i + 1)) {
            (TokenKind::StrStart, TokenKind::Text(t), TokenKind::StrEnd) if !t.contains('"') => {
                Some(t.as_str())
            }
            _ => None,
        })
    }

    /// `del ages["anna"]`, `delete user.name`.
    fn deletion(&self, word: &str) -> String {
        let end = self.line_len();
        let opens = (2..end)
            .find(|i| *self.nth(*i) == TokenKind::LBracket && self.after_close(*i) == Some(end));
        let fix = match opens {
            Some(open) if open + 2 < end => {
                let (base, at) = (self.written(1, open), self.written(open + 1, end - 1));
                let plain = (open + 1..end - 1)
                    .all(|i| !matches!(self.nth(i), TokenKind::Colon | TokenKind::Minus));
                plain.then(|| format!("write `{base}.remove({at})` (spec 2.2)"))
            }
            _ if end == 2 => Some(
                "a variable is freed by itself after its last use, so leave the line out (spec 6.1)"
                    .to_string(),
            ),
            _ if *self.nth(end - 2) == TokenKind::Dot => Some(format!(
                "a record keeps its fields: make the field optional, and write `{} = none` (spec 2.7)",
                self.written(1, end)
            )),
            _ => None,
        };
        let fix = fix.unwrap_or_else(|| {
            "write `xs.remove(at)` to take an item out of a list by its position, or `ages.remove(key)` to take a key out of a dict (spec 2.2)".to_string()
        });
        format!("Kavach has no `{word}`: {fix}")
    }

    /// `with open("a.txt") as f:`.
    fn with_block(&self) -> String {
        if self.nth_text(1) != "open" || *self.nth(2) != TokenKind::LParen {
            return "Kavach has no `with` block: a file or a connection closes by itself when nothing holds it any more (spec 6.1)".to_string();
        }
        let mut end = 3;
        while !matches!(
            self.nth(end),
            TokenKind::Comma | TokenKind::RParen | TokenKind::Newline | TokenKind::Eof
        ) {
            end += 1;
        }
        let path = match (self.nth(3), self.nth(4)) {
            (TokenKind::StrStart, TokenKind::Text(t)) => format!("\"{t}\""),
            _ if end > 3 => self.written(3, end).to_string(),
            _ => "path".to_string(),
        };
        let writes = matches!(self.nth(end + 2), TokenKind::Text(mode) if mode.starts_with('w'));
        let call = match writes {
            true => format!("fs.write_text({path}, text)"),
            false => format!("fs.read_text({path})"),
        };
        format!(
            "Kavach has no `with` block: write `try {call}`, after `use std.fs`; the file is closed by itself (spec 14.3)"
        )
    }

    /// The source from the token `from` places ahead up to the one `to`
    /// places ahead; nothing when there is none between.
    pub(crate) fn written(&self, from: usize, to: usize) -> &str {
        if to <= from {
            return "";
        }
        let (a, b) = (self.nth_span(from).start, self.nth_span(to - 1).end);
        &self.src[a as usize..b as usize]
    }

    /// Whether a value comes after this word, and then a block on the same
    /// line: `unless ready {`. A program's own `when(x)` is a call.
    pub(crate) fn starts_block(&self) -> bool {
        let value = match self.nth(1) {
            TokenKind::LParen => return self.block_follows(1),
            TokenKind::Ident | TokenKind::Int(_) => true,
            TokenKind::Keyword(k) => matches!(k, Keyword::Not | Keyword::True | Keyword::False),
            _ => false,
        };
        value && *self.nth(self.line_len()) == TokenKind::LBrace
    }

    /// How many tokens the rest of the line has before a block on it.
    pub(crate) fn line_len(&self) -> usize {
        self.until(|t| {
            matches!(
                t,
                TokenKind::Newline | TokenKind::LBrace | TokenKind::RBrace
            )
        })
    }

    /// How many tokens come before the first that `stop` is true for, or
    /// before the end of the file.
    fn until(&self, stop: impl Fn(&TokenKind) -> bool) -> usize {
        let mut n = 0;
        while *self.nth(n) != TokenKind::Eof && !stop(self.nth(n)) {
            n += 1;
        }
        n
    }

    /// The names of the parameters in the brackets at `open`.
    pub(crate) fn parameter_names(&self, open: usize) -> Vec<&str> {
        let close = self.after_close(open).unwrap_or(open);
        (open + 1..close)
            .filter(|i| {
                matches!(self.nth(i - 1), TokenKind::LParen | TokenKind::Comma)
                    && matches!(
                        self.nth(*i),
                        TokenKind::Ident | TokenKind::Keyword(Keyword::SelfValue)
                    )
            })
            .map(|i| self.nth_text(i))
            .collect()
    }

    /// `Red` and `Green` of `enum Color { Red, Green }`; none when it holds
    /// more than names.
    fn enum_variants(&self) -> Vec<&str> {
        let mut names = Vec::new();
        if *self.nth(2) != TokenKind::LBrace {
            return names;
        }
        for i in 3.. {
            match self.nth(i) {
                TokenKind::Ident => names.push(self.nth_text(i)),
                TokenKind::Comma | TokenKind::Newline => {}
                TokenKind::RBrace => break,
                _ => return Vec::new(),
            }
        }
        names
    }

    /// `import math`, `import { add } from "./maths.js"`.
    fn import(&self) -> Option<String> {
        if !matches!(
            self.nth(1),
            TokenKind::Ident | TokenKind::LBrace | TokenKind::Star | TokenKind::StrStart
        ) {
            return None;
        }
        let end = self.until(|t| *t == TokenKind::Newline);
        let path = (1..end).find_map(|i| match self.nth(i) {
            TokenKind::Text(t) => Some(module_of(t)),
            _ => None,
        });
        let fix = match path {
            Some(Some(module)) => {
                let names = self.names_in(2, (2..end).find(|i| self.nth_text(*i) == "}"));
                let fix = use_of(&module);
                match names.is_empty() || fix.starts_with("use std.") {
                    true => fix,
                    false => format!("{fix}.{{{names}}}"),
                }
            }
            None if *self.nth(1) == TokenKind::Ident => {
                let last = (2..end)
                    .find(|i| {
                        self.nth_text(*i) == "as"
                            || !matches!(self.nth(*i), TokenKind::Dot | TokenKind::Ident)
                    })
                    .unwrap_or(end);
                use_of(self.written(1, last))
            }
            _ => "use std.json".to_string(),
        };
        Some(used("import", &fix))
    }

    /// `const maths = require("./maths")`: read past. Whether it was one.
    pub(crate) fn required_module(&mut self) -> bool {
        let module = match (self.text(), self.nth(2), self.nth(3)) {
            ("require", TokenKind::StrStart, TokenKind::Text(t)) => module_of(t),
            _ => return false,
        };
        let fix = use_of(module.as_deref().unwrap_or("maths"));
        let message = format!(
            "a module isn't a value to load: write `{fix}` at the top of the file (spec 10.2)"
        );
        self.error_here(Code::NotKavach, message);
        self.recover_line();
        true
    }

    /// `from maths import add, sub`.
    fn python_import(&self) -> Option<String> {
        let end = self.until(|t| *t == TokenKind::Newline);
        let at = (2..end).find(|i| self.nth_text(*i) == "import")?;
        // `.maths` and `..maths`: a module is named from the top (10.2).
        let first = (1..at).find(|i| *self.nth(*i) == TokenKind::Ident)?;
        let fix = use_of(self.written(first, at));
        let names = self.names_in(at + 1, Some(end));
        Some(match names.is_empty() || fix.starts_with("use std.") {
            true => used("from … import", &fix),
            false => used("from … import", &format!("{fix}.{{{names}}}")),
        })
    }

    /// The names from one place up to another, without those after `as`.
    fn names_in(&self, from: usize, to: Option<usize>) -> String {
        (from..to.unwrap_or(from))
            .filter(|i| *self.nth(*i) == TokenKind::Ident)
            .filter(|i| self.nth_text(*i) != "as" && self.nth_text(i - 1) != "as")
            .map(|i| self.nth_text(i))
            .collect::<Vec<_>>()
            .join(", ")
    }
}
