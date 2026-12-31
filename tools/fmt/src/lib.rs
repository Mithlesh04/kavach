// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach fmt` (spec 12.7, 10.5): one style for all Kavach code, with no
//! options.
//!
//! The formatter changes only the layout of lines, never what is on them:
//!
//! - indentation: 4 spaces per open `{`, `[` or `(`, and one more for a
//!   line that continues the one before (after an operator, or starting
//!   with `.`, or with `|` in a union);
//! - trailing spaces removed, `\r\n` turned into `\n`, one final newline;
//! - at most one blank line in a row, and none just inside `{ … }`;
//! - text over lines is left exactly as it is.
//!
//! Comments stay where they are. After formatting, the file's tokens must
//! be the same as before; if not, nothing is changed. A file with syntax
//! errors is left as it is, and an empty file stays empty. Names are never
//! changed: one in the wrong style is `kavach fix`'s (spec 1.5).

use kavach_lexer::{Keyword, Token, TokenKind as T, block_comment_len, lex};

/// Tokens after which a line continues on the next one.
fn continues(t: &T) -> bool {
    matches!(
        t,
        T::Plus
            | T::Minus
            | T::Star
            | T::Slash
            | T::Percent
            | T::EqEq
            | T::NotEq
            | T::Lt
            | T::Le
            | T::Gt
            | T::Ge
            | T::Eq
            | T::PlusEq
            | T::MinusEq
            | T::StarEq
            | T::SlashEq
            | T::PercentEq
            | T::StarStar
            | T::StarStarEq
            | T::AmpEq
            | T::PipeEq
            | T::CaretEq
            | T::ShlEq
            | T::ShrEq
            | T::QuestionQuestion
            | T::Amp
            | T::Pipe
            | T::PipeGt
            | T::Caret
            | T::Shl
            | T::Shr
            | T::DotDot
            | T::DotDotEq
            | T::Arrow
    ) || matches!(t, T::Keyword(Keyword::And | Keyword::Or))
}

/// A tag (spec 1.16) indents as a bracket does: from its `<` to its
/// `/>` or closing tag. Its content's lines are only indented, never
/// joined or split, as that could add or remove a space.
fn opens(t: &T) -> bool {
    matches!(t, T::LParen | T::LBracket | T::LBrace | T::TagOpen)
}

fn closes(t: &T) -> bool {
    matches!(
        t,
        T::RParen | T::RBracket | T::RBrace | T::TagSelfClose | T::TagClose
    )
}

/// The tokens that make up the code, for the before-and-after check.
fn code_tokens(src: &str) -> Vec<T> {
    lex(src)
        .tokens
        .into_iter()
        .map(|t| t.kind)
        .filter(|k| !matches!(k, T::Newline | T::Eof))
        .collect()
}

/// `src` in Kavach's one style, or why it can't be formatted.
pub fn format(src: &str) -> Result<String, String> {
    let src = src.replace("\r\n", "\n");
    // A file with syntax errors is left unchanged, and they are reported
    // (spec 12.7).
    if let Some(e) = kavach_parser::parse(&src).errors.first() {
        let line = src[..e.span.start as usize].matches('\n').count() + 1;
        return Err(format!("line {line}: {}", e.message));
    }
    layout(&src)
}

/// The lines of `src` laid out in the one style, whether or not it parses.
fn layout(src: &str) -> Result<String, String> {
    let src = src.replace("\r\n", "\n");
    let lexed = lex(&src);
    let tokens: Vec<&Token> = lexed
        .tokens
        .iter()
        .filter(|t| !matches!(t.kind, T::Newline | T::Eof))
        .collect();
    let strings = multi_line_strings(&src, &tokens);
    let blocks = block_comments(&src, &tokens);
    let mut out: Vec<String> = Vec::new();
    // Comment lines waiting for the next code line: (line, depth).
    let mut comments: Vec<(usize, i64)> = Vec::new();
    let mut offset = 0usize;
    let mut next = 0usize;
    // Open delimiters: whether each is a `{`, and the line it opened on.
    // Several opened on one line indent by one level, not several.
    let mut stack: Vec<(bool, usize)> = Vec::new();
    // The last token of the previous line that has code.
    let mut previous: Option<&T> = None;
    // A line that closes a delimiter an earlier line opened (`} else {`)
    // belongs to that line: what it opens after counts as opened there.
    let mut belongs: std::collections::HashMap<usize, usize> = Default::default();
    // Each code line's level: what a delimiter opened on it indents from,
    // so a continued line's block goes one level further in.
    let mut line_levels: std::collections::HashMap<usize, i64> = Default::default();
    for line in src.split('\n') {
        let start = offset;
        offset += line.len() + 1;
        // Tokens that start before this line open and close delimiters.
        while next < tokens.len() && (tokens[next].span.start as usize) < start {
            let t = &tokens[next].kind;
            let line = src[..tokens[next].span.start as usize]
                .matches('\n')
                .count();
            let opened_on = belongs.get(&line).copied().unwrap_or(line);
            if opens(t) {
                stack.push((matches!(t, T::LBrace), opened_on));
            } else if closes(t)
                && let Some((_, from)) = stack.pop()
                && from < line
            {
                // Closing what an earlier line opened, as `]) catch e => {`
                // does: what this line opens after counts as opened there.
                belongs.insert(line, opened_on.min(from));
            }
            next += 1;
        }
        let depth = levels(&stack, &line_levels);
        // Lines inside text over lines, and the one with its closing
        // backtick, are part of the string: that line's indentation decides
        // how much is removed from the text.
        // So are the lines inside a `/* … */` comment after its first.
        if strings
            .iter()
            .chain(&blocks)
            .any(|(a, b)| start > *a && start < *b)
        {
            out.push(line.to_string());
            // Code after the end, as `size */ Large`, decides whether the
            // next line continues this one.
            let after = tokens[next..]
                .iter()
                .take_while(|t| (t.span.start as usize) < offset)
                .map(|t| &t.kind)
                .filter(|t| !matches!(t, T::DocComment(_)));
            if let Some(last) = after.last() {
                previous = Some(last);
            }
            continue;
        }
        let text = line.trim();
        if text.is_empty() {
            out.push(String::new());
            continue;
        }
        let on_line: Vec<&T> = tokens[next..]
            .iter()
            .take_while(|t| (t.span.start as usize) < offset)
            .map(|t| &t.kind)
            .collect();
        // A line with only a comment: indented like the code below it.
        if on_line.is_empty() {
            comments.push((out.len(), depth));
            out.push(text.to_string());
            continue;
        }
        let leading_closers = on_line.iter().take_while(|t| closes(t)).count();
        // Signature clauses (`-> T`, `uses`, `require`, …) continue the
        // `fn` line above them (spec 3.5).
        let clause = matches!(
            on_line[0],
            T::Arrow
                | T::Bang
                | T::Keyword(Keyword::Uses | Keyword::Require | Keyword::Ensure | Keyword::Example)
        );
        // Inside `( … )` or `[ … ]` the bracket already indents the line.
        let in_brackets = stack.last().is_some_and(|(brace, _)| !brace);
        let continuation = !in_brackets
            && (text.starts_with('.')
                || text.starts_with("?.")
                || text.starts_with("|>")
                || variant_line(&tokens[next..])
                || clause
                || previous.is_some_and(continues));
        let kept = &stack[..stack.len().saturating_sub(leading_closers)];
        let level = match stack.len().checked_sub(leading_closers) {
            // Closing: as indented as the line that opened the first one.
            Some(first) if leading_closers > 0 && first < stack.len() => {
                let opener = stack[first].1;
                belongs.insert(out.len(), opener);
                let before: Vec<(bool, usize)> =
                    stack.iter().copied().filter(|(_, l)| *l < opener).collect();
                line_levels
                    .get(&opener)
                    .copied()
                    .unwrap_or_else(|| levels(&before, &line_levels))
            }
            _ => levels(kept, &line_levels) + i64::from(continuation && leading_closers == 0),
        };
        line_levels.insert(out.len(), level);
        for (at, comment_depth) in comments.drain(..) {
            let l = if leading_closers > 0 {
                comment_depth
            } else {
                level
            };
            out[at] = format!("{}{}", "    ".repeat(l as usize), out[at]);
        }
        out.push(format!("{}{text}", "    ".repeat(level as usize)));
        // A doc comment between a union's variants doesn't end its line.
        let code = on_line.iter().rfind(|t| !matches!(t, T::DocComment(_)));
        if let Some(last) = code {
            // A `>` that closes a `<` of its line ends a type, as in
            // `connections: Shared<Int>`: the next line doesn't continue it.
            // `>>` closes two (`Shared<Slot<C>>`).
            let lt = on_line.iter().filter(|t| matches!(t, T::Lt)).count();
            let gt: usize = on_line
                .iter()
                .map(|t| match t {
                    T::Gt => 1,
                    T::Shr => 2,
                    _ => 0,
                })
                .sum();
            let closes_type = matches!(last, T::Gt | T::Shr) && lt >= gt;
            previous = if closes_type { None } else { Some(last) };
        }
    }
    for (at, comment_depth) in comments {
        out[at] = format!("{}{}", "    ".repeat(comment_depth as usize), out[at]);
    }
    let formatted = tidy_blank_lines(&out);
    if code_tokens(&formatted) != code_tokens(&src) {
        return Err("formatting would change the code; please report this as a bug".into());
    }
    Ok(formatted)
}

/// Whether the line that starts with these tokens goes on with a union
/// (spec 2.6): it starts with `|`, or is a doc comment before such a line.
fn variant_line(tokens: &[&Token]) -> bool {
    let code = tokens.iter().find(|t| !matches!(t.kind, T::DocComment(_)));
    code.is_some_and(|t| matches!(t.kind, T::Pipe))
}

/// The indentation level inside these open delimiters: one more than the
/// line that opened the innermost, or one per line that opened any when
/// that line's level isn't known.
fn levels(stack: &[(bool, usize)], line_levels: &std::collections::HashMap<usize, i64>) -> i64 {
    let Some((_, innermost)) = stack.last() else {
        return 0;
    };
    if let Some(level) = line_levels.get(innermost) {
        return level + 1;
    }
    let mut lines: Vec<usize> = stack.iter().map(|(_, l)| *l).collect();
    lines.dedup();
    lines.len() as i64
}

/// The byte ranges of text over lines: templates whose text starts on
/// the line after the backtick (spec 1.7).
fn multi_line_strings(src: &str, tokens: &[&Token]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut open: Vec<(usize, bool)> = Vec::new();
    for t in tokens {
        let (a, b) = (t.span.start as usize, t.span.end as usize);
        match t.kind {
            T::StrStart => {
                let next_line = src[b..]
                    .trim_start_matches([' ', '\t', '\r'])
                    .starts_with('\n');
                let multi = &src[a..b] == "`" && next_line;
                open.push((a, multi));
            }
            T::StrEnd => {
                if let Some((start, true)) = open.pop() {
                    out.push((start, b));
                }
            }
            _ => {}
        }
    }
    out
}

/// Where the `/* … */` comments are, as byte ranges: the gaps between
/// tokens hold only spaces and comments.
fn block_comments(src: &str, tokens: &[&Token]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut from = 0;
    let gaps = tokens
        .iter()
        .map(|t| (t.span.start as usize, t.span.end as usize));
    for (a, b) in gaps.chain([(src.len(), src.len())]) {
        let mut i = from;
        while i < a {
            let rest = &src[i..a];
            if rest.starts_with("//") {
                i += rest.find('\n').unwrap_or(rest.len());
            } else if rest.starts_with("/*") {
                let len = block_comment_len(&src[i..]).unwrap_or(src.len() - i);
                out.push((i, i + len));
                i += len;
            } else {
                i += rest.chars().next().map_or(1, char::len_utf8);
            }
        }
        from = from.max(b);
    }
    out
}

/// At most one blank line in a row, none at the start or end, none right
/// after a line ending in `{` or before a line starting with `}`.
fn tidy_blank_lines(lines: &[String]) -> String {
    let mut out: Vec<&str> = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        if line.is_empty() {
            let after_open = out.last().is_none_or(|l| l.ends_with('{') || l.is_empty());
            let before_close = lines[i + 1..]
                .iter()
                .find(|l| !l.is_empty())
                .is_none_or(|l| l.trim_start().starts_with('}'));
            if after_open || before_close {
                continue;
            }
        }
        out.push(line);
    }
    // An empty file stays empty (spec 12.7).
    if out.is_empty() {
        return String::new();
    }
    let mut text = out.join("\n");
    text.push('\n');
    text
}

#[cfg(test)]
mod tests;
