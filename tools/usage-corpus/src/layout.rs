// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Layout variants of a positive case (docs/architecture/usage-tests.md,
//! "Reading and expanding"): the same program with its spaces, line
//! breaks and comments changed, which must print the same, and which
//! `kavach fmt` must turn back into the case (all but `comments`: fmt
//! keeps comments). The rewrite is lexical: the code is split into
//! tokens (strings and templates whole), and only the space between
//! tokens changes. Where a rewrite can't apply, the variant isn't made.
//! The variants that break brackets over lines are in `layout_lines.rs`.

/// The variants, in the order they run.
pub(super) const VARIANTS: [&str; 8] = [
    "spaces",
    "lines",
    "lines-bare",
    "open-close",
    "params",
    "nested",
    "comments",
    "tight",
];

/// Whether `kavach fmt` must turn the variant back into the case.
pub(super) fn fmt_restores(variant: &str) -> bool {
    variant != "comments"
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Space,
    Newline,
    Comment,
    Str,
    Word,
    Punct,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Tok {
    pub(super) kind: Kind,
    pub(super) text: String,
}

impl Tok {
    pub(super) fn new(kind: Kind, text: &str) -> Tok {
        Tok {
            kind,
            text: text.to_string(),
        }
    }

    pub(super) fn is(&self, text: &str) -> bool {
        self.kind == Kind::Punct && self.text == text
    }
}

/// The punctuation of more than one character, longest first.
const PUNCT: [&str; 22] = [
    "..=", "...", "..", "=>", "->", "==", "!=", "<=", ">=", "&&", "||", "+=", "-=", "*=", "/=",
    "%=", "??", "?.", "::", "<<", ">>", "**",
];

/// `program` as tokens; joined again they give it back exactly.
pub(super) fn tokens(program: &str) -> Vec<Tok> {
    let chars: Vec<char> = program.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let start = i;
        let kind = if c == '\n' {
            i += 1;
            Kind::Newline
        } else if c == ' ' || c == '\t' || c == '\r' {
            while i < chars.len() && matches!(chars[i], ' ' | '\t' | '\r') {
                i += 1;
            }
            Kind::Space
        } else if c == '/' && chars.get(i + 1) == Some(&'/') {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            Kind::Comment
        } else if matches!(c, '"' | '`' | '\'') {
            i = string_end(&chars, i);
            Kind::Str
        } else if c.is_alphanumeric() || c == '_' {
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            // `1.5` is one number; `0..4` is a number and a range.
            let number = chars[start].is_ascii_digit();
            if number
                && chars.get(i) == Some(&'.')
                && chars.get(i + 1).is_some_and(char::is_ascii_digit)
            {
                i += 1;
                while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                    i += 1;
                }
            }
            Kind::Word
        } else {
            let rest: String = chars[i..chars.len().min(i + 3)].iter().collect();
            i += PUNCT
                .iter()
                .find(|p| rest.starts_with(**p))
                .map_or(1, |p| p.len());
            Kind::Punct
        };
        out.push(Tok {
            kind,
            text: chars[start..i].iter().collect(),
        });
    }
    out
}

/// Where a string, template or character literal opening at `i` ends:
/// past its closing mark, with a template's `{…}` read as code.
fn string_end(chars: &[char], i: usize) -> usize {
    let mark = chars[i];
    let triple = mark == '"' && chars.get(i + 1) == Some(&'"') && chars.get(i + 2) == Some(&'"');
    let mut j = i + if triple { 3 } else { 1 };
    while j < chars.len() {
        match chars[j] {
            '\\' => j += 2,
            '"' if triple => {
                if chars.get(j + 1) == Some(&'"') && chars.get(j + 2) == Some(&'"') {
                    return j + 3;
                }
                j += 1;
            }
            c if c == mark && !triple => return j + 1,
            '{' if mark == '`' && chars.get(j + 1) == Some(&'{') => j += 2,
            '{' if mark == '`' => j = code_end(chars, j + 1),
            _ => j += 1,
        }
    }
    chars.len()
}

/// Past the `}` that closes a template's code opened before `i`.
fn code_end(chars: &[char], mut i: usize) -> usize {
    let mut depth = 1;
    while i < chars.len() {
        match chars[i] {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return i + 1;
                }
            }
            '"' | '`' | '\'' => {
                i = string_end(chars, i);
                continue;
            }
            _ => {}
        }
        i += 1;
    }
    i
}

pub(super) fn join(tokens: &[Tok]) -> String {
    tokens.iter().map(|t| t.text.as_str()).collect()
}

/// One variant of `program`, or none when the rewrite can't change it.
pub(super) fn variant(program: &str, name: &str) -> Option<String> {
    let toks = tokens(program);
    let made = match name {
        "spaces" => spaces(&toks),
        "tight" => tight(&toks),
        "comments" => comments(&toks),
        other => super::layout_lines::lines(&toks, other)?,
    };
    let text = join(&made);
    (text != program).then_some(text)
}

/// Whether the space at `i` sits between two tokens of one line, not at
/// a line's start or end.
fn between(toks: &[Tok], i: usize) -> bool {
    let line_start = i == 0 || toks[i - 1].kind == Kind::Newline;
    let line_end = toks.get(i + 1).is_none_or(|t| t.kind == Kind::Newline);
    !line_start && !line_end
}

/// Every space between tokens doubled, and a space inside each bracket
/// that holds something on its own line.
fn spaces(toks: &[Tok]) -> Vec<Tok> {
    let mut out = Vec::new();
    for (i, t) in toks.iter().enumerate() {
        if t.kind == Kind::Space && between(toks, i) {
            out.push(Tok::new(Kind::Space, &t.text.repeat(2)));
            continue;
        }
        let next = toks.get(i + 1);
        let pad_after = (t.is("(") || t.is("["))
            && next.is_some_and(|n| {
                matches!(n.kind, Kind::Word | Kind::Str | Kind::Punct) && !n.is(")") && !n.is("]")
            });
        let pad_before =
            (t.is(")") || t.is("]")) && i > 0 && matches!(toks[i - 1].kind, Kind::Word | Kind::Str);
        if pad_before {
            out.push(Tok::new(Kind::Space, " "));
        }
        out.push(t.clone());
        if pad_after {
            out.push(Tok::new(Kind::Space, " "));
        }
    }
    out
}

/// Spaces left out next to brackets and commas, and around `:` and `=`
/// when the other side is a name, a number or a string: never where two
/// marks would join into another one (`>` and `=` into `>=`).
fn tight(toks: &[Tok]) -> Vec<Tok> {
    let loose = |t: &Tok| ["(", ")", "[", "]", "{", "}", ","].iter().any(|p| t.is(p));
    let joins = |t: &Tok| [":", "=", "=="].iter().any(|p| t.is(p));
    let plain = |t: &Tok| matches!(t.kind, Kind::Word | Kind::Str);
    let mut out = Vec::new();
    for (i, t) in toks.iter().enumerate() {
        if t.kind == Kind::Space && between(toks, i) {
            let (a, b) = (&toks[i - 1], &toks[i + 1]);
            let code = |t: &Tok| matches!(t.kind, Kind::Word | Kind::Str | Kind::Punct);
            let keyword = a.kind == Kind::Word
                && super::layout_lines::KEYWORDS.contains(&a.text.as_str())
                && (b.is("(") || b.is("["));
            let drop = !keyword
                && code(a)
                && code(b)
                && (loose(a) || loose(b) || (joins(a) && plain(b)) || (plain(a) && joins(b)));
            if drop {
                continue;
            }
        }
        out.push(t.clone());
    }
    out
}

/// A comment after every line of code, and a comment line before every
/// line that starts a statement: one outside any `(` or `[`, after a
/// line that doesn't go on.
fn comments(toks: &[Tok]) -> Vec<Tok> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut line: Vec<&Tok> = Vec::new();
    let mut last_code: Option<&Tok> = None;
    let mut line_depth = 0;
    for t in toks
        .iter()
        .chain(std::iter::once(&Tok::new(Kind::Newline, "\n")))
    {
        if t.kind != Kind::Newline {
            line.push(t);
            continue;
        }
        let code: Vec<&&Tok> = line
            .iter()
            .filter(|t| !matches!(t.kind, Kind::Space | Kind::Comment))
            .collect();
        let first = code.first().map(|t| t.text.as_str()).unwrap_or("");
        let goes_on = last_code.is_some_and(|l| {
            l.kind == Kind::Punct && !l.is(")") && !l.is("]") && !l.is("}") && !l.is("{")
        });
        let starts = !code.is_empty()
            && line_depth == 0
            && !goes_on
            && !matches!(
                first,
                "}" | ")" | "]" | "." | "?." | "else" | "catch" | "=>" | "->"
            )
            && !code[0].kind.eq(&Kind::Punct);
        if starts {
            if let Some(ind) = line.first().filter(|t| t.kind == Kind::Space) {
                out.push((*ind).clone());
            }
            out.push(Tok::new(Kind::Comment, "// a note"));
            out.push(Tok::new(Kind::Newline, "\n"));
        }
        let has_comment = line.iter().any(|t| t.kind == Kind::Comment);
        let open_string = line
            .last()
            .is_some_and(|t| t.kind == Kind::Str && t.text.contains('\n'));
        out.extend(line.iter().map(|t| (*t).clone()));
        if !code.is_empty() && !has_comment && !open_string {
            out.push(Tok::new(Kind::Space, " "));
            out.push(Tok::new(Kind::Comment, "// a note"));
        }
        for c in &code {
            match c.text.as_str() {
                "(" | "[" if c.kind == Kind::Punct => depth += 1,
                ")" | "]" if c.kind == Kind::Punct => depth -= 1,
                _ => {}
            }
        }
        if let Some(c) = code.last() {
            last_code = Some(c);
        }
        line_depth = depth;
        line.clear();
        out.push(t.clone());
    }
    out.pop();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const PROGRAM: &str = "fn main() {\n    const prices = [1.5, 2]\n    print(`{prices.len()} \"x\"`, \"a, b\") // said\n    for i in 0..4 {\n        print(i)\n    }\n}\n";

    #[test]
    fn tokens_give_the_program_back() {
        let toks = tokens(PROGRAM);
        assert_eq!(join(&toks), PROGRAM);
        assert!(toks.iter().any(|t| t.text == "1.5"));
        assert!(toks.iter().any(|t| t.text == "`{prices.len()} \"x\"`"));
        assert!(toks.iter().any(|t| t.text == ".."));
    }

    #[test]
    fn spaces_tight_and_comments() {
        let spaced = variant(PROGRAM, "spaces").unwrap();
        assert!(spaced.contains("const  prices  =  [ 1.5,  2 ]"), "{spaced}");
        let tight = variant(PROGRAM, "tight").unwrap();
        assert!(tight.contains("const prices=[1.5,2]"), "{tight}");
        assert!(tight.contains("fn main(){"), "{tight}");
        let noted = variant(PROGRAM, "comments").unwrap();
        assert!(
            noted.contains("    // a note\n    const prices = [1.5, 2] // a note\n"),
            "{noted}"
        );
        assert!(noted.contains("\"a, b\") // said\n"), "{noted}");
        assert!(variant("// only a comment\n", "tight").is_none());
    }
}
