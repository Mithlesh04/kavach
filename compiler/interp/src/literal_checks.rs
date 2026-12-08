// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Tagged literals checked while the program is compiled (spec 10.15):
//! each tag's checker runs on each literal's text (and its `schema`
//! file's text), and what it finds becomes a compile error or warning at
//! its place in the literal, with the fix it suggests, if it can be
//! written there.

use crate::interp::Interp;
use crate::value::{Flow, Value};
use kavach_driver::{LiteralFix, Message, Severity};

/// About a second of work for one check (the generated tests' rate).
const CHECK_STEPS: u64 = 1_000_000;

impl Interp<'_> {
    pub(crate) fn literal_problems(&mut self) -> Vec<Message> {
        let c = self.c;
        let mut out = Vec::new();
        // The values of the literals whose checker gives one (0163).
        let mut values = std::collections::HashMap::new();
        let mut fixes = Vec::new();
        for u in &c.literal_uses {
            let Some(f) = self.fns.get(&u.check).copied() else {
                continue;
            };
            // A tag with `schema` gets its file's text too; a file that
            // couldn't be read is already a compile error.
            let schema = match (&u.schema, &u.schema_text) {
                (None, _) => None,
                (Some(_), Some(text)) => Some(self.str_value(text)),
                (Some(_), None) => continue,
            };
            // Text over lines is a template (spec 1.7); text in quotes is
            // on one line, after its `"`.
            let text_start = u.span.start + 1;
            let whole = u.span;
            // A tagged template: escapes read, placeholders in (10.15).
            let template = c.src[u.span.start as usize..].starts_with('`');
            let (checked, places) = match template {
                true => match self.checked_template(u, CHECK_STEPS) {
                    Ok(found) => found,
                    Err(why) => {
                        let text = format!(
                            "the `param` function of `{}` stopped: {why} (spec 10.15)",
                            u.tag
                        );
                        out.push(Message {
                            severity: Severity::Error,
                            code: "literal",
                            text,
                            span: whole,
                        });
                        continue;
                    }
                },
                false => (u.text.clone(), None),
            };
            self.steps = 0;
            self.step_limit = Some(CHECK_STEPS);
            let mut args = vec![(None, self.str_value(&checked))];
            args.extend(schema.map(|s| (None, s)));
            let result = self.call_fn(f, None, args, whole);
            self.step_limit = None;
            let items = match result {
                Ok(value) if u.gives => {
                    match crate::literal_values::constant(&value) {
                        Some(found) => {
                            values.insert((u.span.start, u.span.end), found);
                        }
                        None => out.push(Message {
                            severity: Severity::Error,
                            code: "literal",
                            text: format!("the checker of `{}` gave a value a constant can't hold (spec 10.15)", u.tag),
                            span: whole,
                        }),
                    }
                    continue;
                }
                // A checker that gives the value fails with its problems.
                Err(Flow::Fail(Value::List(items))) if u.gives && !items.is_empty() => items,
                Err(Flow::Fail(_)) if u.gives => {
                    out.push(Message {
                        severity: Severity::Error,
                        code: "literal",
                        text: format!(
                            "the checker of `{}` failed with no problem (spec 10.15)",
                            u.tag
                        ),
                        span: whole,
                    });
                    continue;
                }
                Ok(Value::List(items)) => items,
                Ok(_) => continue,
                Err(Flow::Panic(why, _)) => {
                    let text = format!("the checker of `{}` stopped: {why} (spec 10.15)", u.tag);
                    out.push(Message {
                        severity: Severity::Error,
                        code: "literal",
                        text,
                        span: whole,
                    });
                    continue;
                }
                Err(_) => continue,
            };
            for item in items.iter() {
                let Value::Record { fields, .. } = item else {
                    continue;
                };
                let get = |name: &str| fields.iter().find(|f| &*f.name == name).map(|f| &f.value);
                let int = |name: &str| match get(name) {
                    Some(Value::Int(n, _)) => usize::try_from(*n).unwrap_or(0),
                    _ => 0,
                };
                let text = |name: &str| match get(name) {
                    Some(Value::Str(s)) => s.to_string(),
                    _ => String::new(),
                };
                // A failed literal has no value: each problem is an error.
                let warning = !u.gives && matches!(get("warning"), Some(Value::Bool(true)));
                // Characters of the text to bytes of the source.
                let (at, length) = (int("at"), int("length").max(1));
                let place = |i: usize| text_start as usize + byte_of(&u.text, i);
                let span = match (&places, template) {
                    (Some(places), _) => in_template(places, at, length, whole),
                    (None, true) => whole,
                    (None, false) => kavach_ast::Span {
                        start: place(at) as u32,
                        end: place(at + length) as u32,
                    },
                };
                let hint = text("hint");
                let mut message = format!("{}: {}", u.tag, text("message"));
                if !hint.is_empty() {
                    message.push_str(&format!(" ({hint})"));
                }
                if let Some(Value::Str(fix)) = get("fix")
                    && writable(&c.src, span, &checked, (at, length), template, fix)
                {
                    fixes.push(LiteralFix {
                        span,
                        message: message.clone(),
                        text: fix.to_string(),
                    });
                }
                let severity = if warning {
                    Severity::Warning
                } else {
                    Severity::Error
                };
                out.push(Message {
                    severity,
                    code: "literal",
                    text: message,
                    span,
                });
            }
        }
        let _ = c.literal_values.set(values);
        let _ = c.literal_fixes.set(fixes);
        out
    }
}

/// Characters `at` to `at + length` of a template's checked text, in the
/// source: `places` holds where each character is (`template_places`).
fn in_template(
    places: &[(usize, usize)],
    at: usize,
    length: usize,
    whole: kavach_ast::Span,
) -> kavach_ast::Span {
    let Some(&(_, last_end)) = places.last() else {
        return whole;
    };
    let start = places.get(at).map_or(last_end, |p| p.0);
    let end = places
        .get(at + length - 1)
        .map_or(last_end, |p| p.1)
        .max(start);
    kavach_ast::Span {
        start: start as u32,
        end: end as u32,
    }
}

/// Whether `fix` can take the place of characters `at..at + length` of
/// the checked text, at `span` in the source (spec 10.15): those
/// characters stand there as they are (no escape, `{…}` or removed
/// indentation among them), the fix holds nothing the literal's quotes
/// would read another way, and it changes something.
fn writable(
    src: &str,
    span: kavach_ast::Span,
    checked: &str,
    (at, length): (usize, usize),
    template: bool,
    fix: &str,
) -> bool {
    let wanted: String = checked.chars().skip(at).take(length).collect();
    let read_another_way: &[char] = match template {
        true => &['`', '\\', '{', '\n', '\r'],
        false => &['"', '\n', '\r'],
    };
    src.get(span.start as usize..span.end as usize) == Some(wanted.as_str())
        && wanted != fix
        && !fix.contains(read_another_way)
}

/// The byte where character `i` of `text` starts (its end, past the last).
fn byte_of(text: &str, i: usize) -> usize {
    text.char_indices().nth(i).map_or(text.len(), |(b, _)| b)
}
