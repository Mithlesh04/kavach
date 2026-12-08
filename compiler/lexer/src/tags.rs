// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Which tagged templates have parameters (spec 10.15). Under a tag
//! declared with `param`, each `{…}` of a template is a parameter, read
//! as code; under any other tag, braces are text, so CSS or JSON over
//! lines needs no `\{`.
//!
//! The lexer can't know which tag a name means, so it goes by the tags
//! declared in the text it reads (a whole program, for the compiler). A
//! first reading takes every tagged template's braces as text, which
//! never misreads the code around them, and finds each `literal name: …
//! param p` and each name `use … as` gives one. Only when a template has
//! one of those tags is the text read again, with their `{…}` as code.

use crate::Lexed;
use crate::lexer::{Lexer, is_ident_continue};
use crate::token::{Keyword, TokenKind};
use std::collections::HashSet;

/// What the lexer knows of tags while it reads.
#[derive(Default)]
pub(crate) struct Tags {
    /// The tags declared with `param`, and the names `use … as` gives them.
    pub(crate) with_param: HashSet<String>,
    /// The open template's tag has no `param`: its braces are text.
    pub(crate) braces_are_text: bool,
    /// Where each such template starts (see [`Lexed::text_templates`]).
    pub(crate) text_templates: Vec<u32>,
}

/// Splits `src` into tokens, knowing which tags take parameters.
pub(crate) fn lex(src: &str) -> Lexed {
    let first = Lexer::new(src, Tags::default()).run();
    let with_param = tags_with_param(src, &first);
    let read_again =
        (first.text_templates.iter()).any(|&at| with_param.contains(tag_before(src, at as usize)));
    if !read_again {
        return first;
    }
    let tags = Tags {
        with_param,
        ..Tags::default()
    };
    Lexer::new(src, tags).run()
}

/// The tags `lexed` declares with `param` (`literal sql: Query check f
/// param p`, all on one line), and the names `use pg.{sql as q}` gives
/// them.
fn tags_with_param(src: &str, lexed: &Lexed) -> HashSet<String> {
    let tokens = &lexed.tokens;
    let text = |i: usize| tokens.get(i).map_or("", |t| t.span.text(src));
    let ident = |i: usize| tokens.get(i).is_some_and(|t| t.kind == TokenKind::Ident);
    let mut found = HashSet::new();
    for (i, t) in tokens.iter().enumerate() {
        let declares = t.kind == TokenKind::Ident
            && t.span.text(src) == "literal"
            && ident(i + 1)
            && tokens
                .get(i + 2)
                .is_some_and(|t| t.kind == TokenKind::Colon);
        if !declares {
            continue;
        }
        let mut line = (tokens[i + 3..].iter())
            .take_while(|t| !matches!(t.kind, TokenKind::Newline | TokenKind::Eof));
        if line.any(|t| t.kind == TokenKind::Ident && t.span.text(src) == "param") {
            found.insert(text(i + 1).to_string());
        }
    }
    // A name brought in under another name, perhaps more than once.
    loop {
        let before = found.len();
        for w in tokens.windows(3) {
            if w[1].kind == TokenKind::Keyword(Keyword::As)
                && found.contains(w[0].span.text(src))
                && w[2].kind == TokenKind::Ident
            {
                found.insert(w[2].span.text(src).to_string());
            }
        }
        if found.len() == before {
            return found;
        }
    }
}

/// The name that ends where the template at `at` starts.
fn tag_before(src: &str, at: usize) -> &str {
    let before = &src[..at];
    let start = (before.char_indices().rev())
        .take_while(|&(_, c)| is_ident_continue(c))
        .last()
        .map_or(at, |(i, _)| i);
    &before[start..]
}

#[cfg(test)]
mod tests {
    use crate::{TokenKind, lex};

    /// The tokens of `src`, short: text as written, `${` and `}$` around
    /// a parameter, and the number of errors.
    fn show(src: &str) -> (String, usize) {
        let lexed = lex(src);
        let tokens: Vec<String> = (lexed.tokens.iter())
            .filter_map(|t| match &t.kind {
                TokenKind::Text(s) => Some(format!("{s:?}")),
                TokenKind::StrStart => Some("<".to_string()),
                TokenKind::StrEnd => Some(">".to_string()),
                TokenKind::InterpStart => Some("${".to_string()),
                TokenKind::InterpEnd => Some("}$".to_string()),
                TokenKind::Newline | TokenKind::Eof => None,
                _ => Some(t.span.text(src).to_string()),
            })
            .collect();
        (tokens.join(" "), lexed.errors.len())
    }

    /// The tokens from the template on the last line of `src`.
    fn last_line(src: &str) -> (String, usize) {
        let (all, errors) = show(src);
        let at = all.find('<').map_or(0, |i| i.saturating_sub(1));
        let from = all[..at].rfind(' ').map_or(0, |i| i + 1);
        (all[from..].to_string(), errors)
    }

    #[test]
    fn braces_are_text_without_param() {
        let cases: &[(&str, &str)] = &[
            // A tag declared nowhere in the text, as in one file.
            ("css`.a { color: red }`", r#"css < ".a { color: red }" >"#),
            // Over lines: a `{` that closes lines later, `//` and `;`.
            (
                "css`\n    a {\n        b: url(//x); /* c */\n    }\n    `",
                r#"css < "a {\n    b: url(//x); /* c */\n}" >"#,
            ),
            // Escapes are read; `\{` is still a brace.
            (r"css`\{ \` \\ }\n`", r#"css < "{ ` \\ }\n" >"#),
            // Declared without `param`.
            (
                "literal css: S check c\nconst s = css`{x}`",
                r#"css < "{x}" >"#,
            ),
        ];
        for (src, want) in cases {
            assert_eq!(last_line(src), (want.to_string(), 0), "{src:?}");
        }
    }

    #[test]
    fn braces_are_parameters_with_param() {
        let cases: &[(&str, &str)] = &[
            // Declared with `param`, used through its package.
            (
                "literal sql: Q check c param p\nconst q = pg.sql`a = {x}`",
                r#"sql < "a = " ${ x }$ >"#,
            ),
            // Brought in under another name.
            (
                "literal sql: Q check c param p\nuse pg.{sql as q}\nconst v = q`{x}`",
                r#"q < ${ x }$ >"#,
            ),
            // A template with no tag fills in `{…}` as ever.
            (
                "literal css: S check c\nconst s = `{x}`",
                r#"= < ${ x }$ >"#,
            ),
        ];
        for (src, want) in cases {
            assert_eq!(last_line(src), (want.to_string(), 0), "{src:?}");
        }
    }

    /// A tag's template inside a `{…}` of another template: its braces are
    /// text, and the outer template's go on being read as code after it.
    #[test]
    fn a_text_template_inside_a_parameter() {
        let src = "const s = `a {css`{b}`} c {d}`";
        let want = r#"const s = < "a " ${ css < "{b}" > }$ " c " ${ d }$ >"#;
        assert_eq!(show(src), (want.to_string(), 0));
    }

    /// Where each template whose braces are text starts.
    #[test]
    fn text_templates_are_listed() {
        let src = "literal sql: Q check c param p\nconst a = css`x`\nconst b = sql`y`";
        let lexed = lex(src);
        assert_eq!(lexed.text_templates, [src.find("css`").unwrap() as u32 + 3]);
    }
}
