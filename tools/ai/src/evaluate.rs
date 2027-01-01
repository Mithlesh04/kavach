// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach eval` in a project (spec 13.14): the modules an expression
//! names, brought in with no `use` written.

use crate::places::is_end;
use kavach_lexer::{Keyword, Token, TokenKind, lex};

/// The `use` lines `expression` needs, and the expression with each module
/// written as they name it: `shop.cart.total(1)` is `cart.total(1)` after
/// `use shop.cart`. `modules` are the program's own; those of the standard
/// library come after them.
pub fn evaluated(expression: &str, modules: &[String]) -> Result<(String, String), String> {
    let tokens = lex(expression).tokens;
    let std_modules = kavach_driver::std_module_names();
    let mut found: Vec<(String, String)> = Vec::new();
    let mut edits: Vec<(usize, usize, String)> = Vec::new();
    let mut i = 0;
    while i < tokens.len() {
        let path = path_at(expression, &tokens, i);
        let first = i;
        i += (2 * path.len()).max(1);
        // The last name is what the module has; `a.b` after a `.` is a field.
        if path.len() < 2
            || first > 0 && is_dot(&tokens[first - 1])
            || is_variable(expression, &tokens, path[0])
        {
            continue;
        }
        for length in (1..path.len()).rev() {
            let named = module(&path[..length].join("."), modules, &std_modules)?;
            if let Some(module) = named {
                let end = tokens[first + 2 * (length - 1)].span.end as usize;
                let local = local_name(&mut found, module);
                edits.push((tokens[first].span.start as usize, end, local));
                break;
            }
        }
    }
    let mut out = expression.to_string();
    for (from, to, local) in edits.iter().rev() {
        out.replace_range(from..to, local);
    }
    let line = |(module, local): &(String, String)| match module.rsplit('.').next() {
        Some(last) if last == local => format!("use {module}\n"),
        _ => format!("use {module} as {local}\n"),
    };
    Ok((found.iter().map(line).collect(), out))
}

/// The names of `a.b.c` from token `at` on; none when it isn't a name.
fn path_at<'a>(text: &'a str, tokens: &[Token], at: usize) -> Vec<&'a str> {
    let mut names = Vec::new();
    let mut i = at;
    while let Some(t) = tokens.get(i).filter(|t| t.kind == TokenKind::Ident) {
        names.push(&text[t.span.start as usize..t.span.end as usize]);
        if !tokens.get(i + 1).is_some_and(is_dot) {
            break;
        }
        i += 2;
    }
    names
}

fn is_dot(t: &Token) -> bool {
    matches!(t.kind, TokenKind::Dot | TokenKind::QuestionDot)
}

/// Whether the expression itself makes a variable `name`: a parameter of
/// one of its lambdas, or a `let`, `const` or `for`.
fn is_variable(text: &str, tokens: &[Token], name: &str) -> bool {
    let is_it = |t: &Token| {
        t.kind == TokenKind::Ident && &text[t.span.start as usize..t.span.end as usize] == name
    };
    tokens.iter().enumerate().any(|(i, t)| match t.kind {
        TokenKind::Keyword(Keyword::Let | Keyword::Const | Keyword::For) => {
            tokens.get(i + 1).is_some_and(is_it)
        }
        TokenKind::FatArrow if i > 0 && tokens[i - 1].kind == TokenKind::RParen => {
            let open = tokens[..i]
                .iter()
                .rposition(|t| t.kind == TokenKind::LParen);
            tokens[open.unwrap_or(0)..i].iter().any(is_it)
        }
        TokenKind::FatArrow => i > 0 && is_it(&tokens[i - 1]),
        _ => false,
    })
}

/// The module `name` means: one of the program's by its whole name or its
/// end, or one of the standard library's.
fn module(
    name: &str,
    modules: &[String],
    std_modules: &[String],
) -> Result<Option<String>, String> {
    if modules.iter().any(|m| m == name) {
        return Ok(Some(name.to_string()));
    }
    let ends: Vec<&String> = modules.iter().filter(|m| is_end(m, name)).collect();
    match ends[..] {
        [one] => Ok(Some(one.clone())),
        [] => Ok((std_modules.iter())
            .find(|m| *m == name || m.strip_prefix("std.") == Some(name))
            .cloned()),
        _ => {
            let all: Vec<&str> = ends.iter().map(|m| m.as_str()).collect();
            Err(format!("`{name}` could be several: {}", all.join(", ")))
        }
    }
}

/// The name the expression has for `module`: its last one, or all of them
/// when another module has that.
fn local_name(found: &mut Vec<(String, String)>, module: String) -> String {
    if let Some((_, local)) = found.iter().find(|(m, _)| *m == module) {
        return local.clone();
    }
    let last = module.rsplit('.').next().unwrap_or(&module).to_string();
    let local = match found.iter().any(|(_, l)| *l == last) {
        true => module.replace('.', "_"),
        false => last,
    };
    found.push((module, local.clone()));
    local
}

#[cfg(test)]
mod tests {
    use super::evaluated;

    #[test]
    fn the_modules_an_expression_names_are_brought_in() {
        let modules = ["main", "shop.cart", "old.cart", "prices", "text"].map(String::from);
        for (given, uses, out) in [
            ("1 + 2", "", "1 + 2"),
            ("prices.of(1)", "use prices\n", "prices.of(1)"),
            ("shop.cart.total([1])", "use shop.cart\n", "cart.total([1])"),
            (
                "shop.cart.a() + old.cart.a()",
                "use shop.cart\nuse old.cart as old_cart\n",
                "cart.a() + old_cart.a()",
            ),
            ("json.write(1)", "use std.json\n", "json.write(1)"),
            ("std.json.write(1)", "use std.json\n", "json.write(1)"),
            // The project's own module wins.
            ("text.twice(\"a\")", "use text\n", "text.twice(\"a\")"),
            ("`is {prices.of(1)}`", "use prices\n", "`is {prices.of(1)}`"),
            // What only looks like a module.
            (
                "[1].map(prices => prices.abs())",
                "",
                "[1].map(prices => prices.abs())",
            ),
            (
                "f((a, text) => text.len())",
                "",
                "f((a, text) => text.len())",
            ),
            ("a().prices.len()", "", "a().prices.len()"),
            ("\"prices.of\"", "", "\"prices.of\""),
        ] {
            let got = evaluated(given, &modules);
            assert_eq!(got, Ok((uses.into(), out.into())), "{given}");
        }
        let two = evaluated("cart.total()", &modules);
        assert_eq!(
            two,
            Err("`cart` could be several: shop.cart, old.cart".into())
        );
    }
}
