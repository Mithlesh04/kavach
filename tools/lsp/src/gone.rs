// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Fixes for what is gone from Kavach (spec 12.7): each error that says
//! what to write instead, and has one right answer, made that change, so
//! `kavach fix` moves code to a new Kavach in one command. `std.matrix`
//! and `Matrix` need a person's choice, so they have none.

use crate::fixes::Edit;
use kavach_ast::visit::{VisitMut, walk_expr, walk_file};
use kavach_ast::*;
use kavach_driver::Compiled;

/// The fix for `message` at byte `at` of the file `text`, which starts at
/// byte `base` of the source, if it is about something gone.
pub(crate) fn fix(c: &Compiled, base: usize, text: &str, message: &str, at: usize) -> Option<Edit> {
    let e = rewritten(c, base, text, message, at)?;
    // What is in `"""` is text, not a comment.
    (e.text.starts_with('`') || crate::kept::comments(text, &e)).then_some(e)
}

fn rewritten(c: &Compiled, base: usize, text: &str, message: &str, at: usize) -> Option<Edit> {
    let edit = |title: String, from: usize, to: usize, new: String| {
        Some(Edit {
            title,
            from,
            to,
            text: new,
            safe: true,
        })
    };
    // `xs.slice(1, 3)` and the other methods that did a slice's job (2.19).
    if message.contains("` is gone: write the slice `") {
        return slice(c, base, text, message, at);
    }
    // `"""…"""` and `sql"""…"""` (1.7, decision 0143).
    if message.starts_with("Kavach has no `")
        && message.contains("\"\"\"`: write the text in backticks")
    {
        return backticks(text, at);
    }
    // `Int.parse(s)` is `Int(s)` (2.1).
    if let Some((ty, _)) = message
        .strip_prefix('`')
        .and_then(|m| m.split_once(".parse` is gone: write `"))
    {
        if !text[at..].starts_with("parse") || !text[..at].ends_with('.') {
            return None;
        }
        return edit(format!("Write `{ty}(…)`"), at - 1, at + 5, String::new());
    }
    // `var` (decision 0034): `let` is the variable that changes.
    if message.starts_with("`var` is not Kavach") && text[at..].starts_with("var") {
        return edit("Write `let`".into(), at, at + 3, "let".into());
    }
    // `term.ask` is `term.prompt` (decision 0053).
    if let Some(rest) = message.strip_prefix("`term.") {
        let old = rest.split('`').next()?;
        let new = rest.split("` is now `term.").nth(1)?.split('`').next()?;
        let call = call_named(c, base, at, old)?;
        let from = (call.name.span.start as usize).checked_sub(base)?;
        return edit(
            format!("Write `term.{new}`"),
            from,
            from + old.len(),
            new.into(),
        );
    }
    // `math.mean(xs)` is `xs.mean(x => x)` (14.2, decision 0135).
    if let Some(method) = message.split("is gone: write the list method `").nth(1) {
        let name = message
            .strip_prefix('`')?
            .split('`')
            .next()?
            .rsplit('.')
            .next()?;
        let method = method.split('`').next()?.split_once('.')?.1;
        let call = call_named(c, base, at, name)?;
        let [arg] = call.args.as_slice() else {
            return None;
        };
        if arg.name.is_some() {
            return None;
        }
        let items = crate::deprecated::grouped(&arg.value, arg.value.span.text(&c.src));
        let new = format!("{items}.{method}");
        let from = (call.span.start as usize).checked_sub(base)?;
        let to = (call.span.end as usize).checked_sub(base)?;
        return edit(format!("Write `….{method}`"), from, to, new);
    }
    None
}

/// `xs.slice(1, 3)` becomes `xs[1:3]`: from the `.` before the method's
/// name to the call's end, so the receiver stays as it is written.
fn slice(c: &Compiled, base: usize, text: &str, message: &str, at: usize) -> Option<Edit> {
    let name = text[at..]
        .split(|ch: char| !ch.is_alphanumeric() && ch != '_')
        .next()?;
    let call = call_named(c, base, at, name)?;
    if call.optional || call.args.iter().any(|a| a.name.is_some()) {
        return None;
    }
    let arg = |i: usize| Some(call.args.get(i)?.value.span.text(&c.src));
    let part = match (name, call.args.len()) {
        ("slice" | "view", 2) => format!("[{}:{}]", arg(0)?, arg(1)?),
        ("take" | "truncate", 1) => format!("[:{}]", arg(0)?),
        ("skip", 1) => format!("[{}:]", arg(0)?),
        ("reverse", 0) => "[::-1]".to_string(),
        _ => return None,
    };
    // Text's `view(a, b)` is a slice of its view (2.19).
    let view = if message.contains(".view()[") {
        ".view()"
    } else {
        ""
    };
    // A `.` on a line of its own joins the receiver's line: a `[` that
    // starts a line would start a list.
    let from = (call.receiver.end as usize).checked_sub(base)?;
    let mut to = (call.span.end as usize).checked_sub(base)?;
    // `(xs.take(2)).len()`: the brackets around the call are in its span,
    // and stay.
    let start = (call.span.start as usize).checked_sub(base)?;
    let first = (call.callee.start as usize).checked_sub(base)?;
    for _ in text.get(start..first)?.matches('(') {
        to = text[..to].strip_suffix(')')?.trim_end().len();
    }
    let new = format!("{view}{part}");
    Some(Edit {
        title: format!("Write the slice `{new}`"),
        from,
        to,
        text: new,
        safe: true,
    })
}

/// `"""…"""` written in backticks, with `\`, `` ` `` and `{` escaped, so
/// it is the same text (decision 0143). `r"""` loses its `r`; a tag stays.
/// Text over lines that starts on the line of its quotes has no backtick
/// form that reads the same, so it is left.
fn backticks(text: &str, at: usize) -> Option<Edit> {
    let open = at + text[at..].find("\"\"\"")?;
    let from = if &text[at..open] == "r" { at } else { open };
    let body = open + 3;
    let close = body + text[body..].find("\"\"\"")?;
    let inner = &text[body..close];
    let first = inner.split('\n').next()?;
    if inner.contains('\n') && !first.trim().is_empty() {
        return None;
    }
    let mut new = String::from("`");
    for ch in inner.chars() {
        if matches!(ch, '\\' | '`' | '{') {
            new.push('\\');
        }
        new.push(ch);
    }
    new.push('`');
    Some(Edit {
        title: "Write the text in backticks".into(),
        from,
        to: close + 3,
        text: new,
        safe: true,
    })
}

/// A method or module call: its span, with any brackets around it, its
/// callee's, its receiver's, its name, whether it is `a?.b(…)`, and its
/// arguments.
struct Call {
    span: Span,
    callee: Span,
    receiver: Span,
    name: Ident,
    optional: bool,
    args: Vec<Arg>,
}

/// The call `….name(…)` that starts at byte `at`, or whose name does.
fn call_named(c: &Compiled, base: usize, at: usize, name: &str) -> Option<Call> {
    let mut find = FindCall {
        at: (base + at) as u32,
        name,
        found: None,
    };
    walk_file(&mut find, &mut c.file.clone());
    find.found
}

struct FindCall<'a> {
    at: u32,
    name: &'a str,
    found: Option<Call>,
}

impl VisitMut for FindCall<'_> {
    fn expr(&mut self, e: &mut Expr) {
        // The innermost one: `math.mean(xs).mean(f)` starts with two.
        if let ExprKind::Call { callee, args, .. } = &e.kind
            && let ExprKind::Field {
                base,
                name,
                optional,
            } = &callee.kind
            && name.name == self.name
            && (e.span.start == self.at || name.span.start == self.at)
            // `x |> xs.take()`: its argument isn't in its brackets.
            && !e.is_piped()
        {
            self.found = Some(Call {
                span: e.span,
                callee: callee.span,
                receiver: base.span,
                name: name.clone(),
                optional: *optional,
                args: args.clone(),
            });
        }
        walk_expr(self, e);
    }
}

#[cfg(test)]
mod tests {
    use kavach_driver::Severity;

    /// `src` after the fix for its first error that contains `about`.
    fn fixed(src: &str, about: &str) -> String {
        let c = kavach_driver::compile(src, "gone.kav", Default::default());
        let start = c
            .files
            .iter()
            .find(|f| f.path == "gone.kav")
            .map_or(0, |f| f.start);
        let m = (c.messages.iter())
            .find(|m| m.severity == Severity::Error && m.text.contains(about))
            .unwrap_or_else(|| panic!("no error about `{about}` in {src}"));
        let at = (m.span.start - start) as usize;
        let e = crate::fixes::fix(&c, "gone.kav", src, &m.text, at)
            .unwrap_or_else(|| panic!("no fix for: {}", m.text));
        assert!(e.safe, "{}", m.text);
        format!("{}{}{}", &src[..e.from], e.text, &src[e.to..])
    }

    /// Each gone form in a `main`, and what `kavach fix` writes for it.
    #[test]
    fn gone_forms_are_rewritten() {
        let cases = [
            (
                "const xs = [1, 2, 3]\n    print(xs.slice(1, 3))",
                "is gone",
                "print(xs[1:3])",
            ),
            (
                "const xs = [1, 2, 3]\n    print(xs.slice(1, xs.len() - 1))",
                "is gone",
                "print(xs[1:xs.len() - 1])",
            ),
            (
                "const xs = [1, 2, 3]\n    print(xs.take(2))",
                "is gone",
                "print(xs[:2])",
            ),
            (
                "const xs = [1, 2, 3]\n    print(xs.skip(1))",
                "is gone",
                "print(xs[1:])",
            ),
            (
                "const xs = [1, 2, 3]\n    print(xs.reverse())",
                "is gone",
                "print(xs[::-1])",
            ),
            (
                "const xs = [1, 2, 3]\n    print(xs\n        .take(2))",
                "is gone",
                "print(xs[:2])",
            ),
            (
                "const s = \"hello\"\n    print(s.slice(1, 3))",
                "is gone",
                "print(s[1:3])",
            ),
            (
                "const s = \"hello\"\n    print(s.view(1, 3))",
                "is gone",
                "print(s.view()[1:3])",
            ),
            ("print(Int.parse(\"12\"))", "is gone", "print(Int(\"12\"))"),
            ("var n = 1\n    print(n)", "`var`", "let n = 1"),
        ];
        for (body, about, want) in cases {
            let src = format!("fn main() {{\n    {body}\n}}\n");
            let out = fixed(&src, about);
            assert!(out.contains(want), "{body}\ngave\n{out}");
        }
    }

    /// Module functions that became list methods, and `term.ask`.
    #[test]
    fn gone_module_functions_are_rewritten() {
        let cases = [
            (
                "math",
                "print(math.mean([1.0, 2.0]))",
                "is gone",
                "print([1.0, 2.0].mean(x => x))",
            ),
            (
                "collections",
                "print(collections.unique([1, 1]))",
                "is gone",
                "print([1, 1].unique())",
            ),
            (
                "term",
                "print(term.ask(\"name?\"))",
                "is now",
                "print(term.prompt(\"name?\"))",
            ),
        ];
        for (module, body, about, want) in cases {
            let src = format!("use std.{module}\n\nfn main() {{\n    {body}\n}}\n");
            let out = fixed(&src, about);
            assert!(out.contains(want), "{body}\ngave\n{out}");
        }
    }

    /// `"""…"""` in backticks, the same text: `\`, `` ` `` and `{` escaped.
    #[test]
    fn triple_quotes_become_backticks() {
        let cases = [
            (
                "const body = \"\"\"\n        {\"path\": \"C:\\temp\", \"q\": `x`}\n        \"\"\"",
                "const body = `\n        \\{\"path\": \"C:\\\\temp\", \"q\": \\`x\\`}\n        `",
            ),
            (
                "const one = r\"\"\"say \"hi\" now\"\"\"",
                "const one = `say \"hi\" now`",
            ),
            (
                "const q = sql\"\"\"select {id}\"\"\"",
                "const q = sql`select \\{id}`",
            ),
        ];
        for (line, want) in cases {
            let src = format!("fn main() {{\n    {line}\n}}\n");
            let out = fixed(&src, "\"\"\"");
            assert!(out.contains(want), "{line}\ngave\n{out}");
        }
        // Text that starts on the quotes' line and goes on is left.
        let src = "fn main() {\n    const s = \"\"\"one\n    two\"\"\"\n    print(s)\n}\n";
        let c = kavach_driver::compile(src, "gone.kav", Default::default());
        let start = c
            .files
            .iter()
            .find(|f| f.path == "gone.kav")
            .map_or(0, |f| f.start);
        let m = c
            .messages
            .iter()
            .find(|m| m.text.contains("\"\"\""))
            .unwrap();
        let at = (m.span.start - start) as usize;
        assert!(crate::fixes::fix(&c, "gone.kav", src, &m.text, at).is_none());
    }
}
