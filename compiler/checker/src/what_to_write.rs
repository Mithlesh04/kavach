// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What to write instead, for the mistakes people make in their first
//! week with Kavach (spec 13.6): the end of a message, with the program's
//! own names in it. Each gives code that checks.

use crate::checker::Checker;
use crate::frozen::Callee;
use crate::lost_changes::{shown as text, written};
use crate::ty::{Prim, Ty};
use kavach_ast::*;

/// `e` as the receiver of a method: in brackets unless it is one piece.
pub(crate) fn receiver(e: &Expr) -> String {
    match e.kind {
        ExprKind::Binary(..) | ExprKind::Unary(..) | ExprKind::Compare(..) => {
            format!("({})", text(e))
        }
        _ => text(e),
    }
}

/// The text of a literal in quotes with no `{…}` in it.
fn plain_text(e: &Expr) -> Option<&str> {
    match &e.kind {
        ExprKind::Str(parts) => match parts.as_slice() {
            [StrPart::Text(t)] => Some(t),
            _ => None,
        },
        _ => None,
    }
}

impl Checker<'_> {
    /// The end of "expected `want`, found `got`" for `e`, when what to
    /// write is known; empty otherwise.
    pub(crate) fn fit_help(&self, e: &Expr, want: &Ty, got: &Ty) -> String {
        // A number's literal has no type of its own yet.
        let number = matches!(got, Ty::Prim(p) if p.is_numeric())
            || matches!(e.kind, ExprKind::Int(_) | ExprKind::Float(_));
        match (want, got) {
            // `s[0] == "ab"`: a `Char` is one character (2.1).
            (Ty::Prim(Prim::Char), Ty::Prim(Prim::String)) => Self::not_one_char(e),
            (Ty::Prim(Prim::String), Ty::Prim(Prim::Char)) => {
                format!(": write `String({})` (spec 2.1)", text(e))
            }
            // `json.decode<T>(res.body)`.
            (Ty::Prim(Prim::String), Ty::Prim(Prim::Bytes)) => format!(
                ": bytes may not be text, so write `{}.text() ?? \"\"` (spec 2.13)",
                receiver(e)
            ),
            (Ty::Prim(Prim::Bytes), Ty::Prim(Prim::String)) => {
                format!(": write `{}.bytes()` (spec 2.13)", receiver(e))
            }
            (Ty::Prim(Prim::Bytes), Ty::Map(..) | Ty::Anon(..) | Ty::List(_) | Ty::Adt(..)) => {
                format!(
                    ": as JSON it is `json.stringify({}).bytes()`, with `use std.json` (spec 2.12); to send JSON, `http.post_json` takes the value itself (spec 14.11)",
                    text(e)
                )
            }
            // `time.sleep(1)`.
            (d, _) if number && *d == self.builtin_ty("Duration") => match &e.kind {
                ExprKind::Int(n) => {
                    format!(": write its unit, `{n}.seconds` or `{n}.ms` (spec 14.4)")
                }
                _ => ": write its unit, as in `2.seconds` or `500.ms` (spec 14.4)".to_string(),
            },
            // `http.serve(8080, handle)`.
            (Ty::Builtin("Listener", _), _) if number => format!(
                ": write `try net.listen(\"127.0.0.1:{}\")`, with `use std.net` (spec 14.10)",
                text(e)
            ),
            // `"cups: " + 1`.
            (Ty::Prim(Prim::String), _) if number => {
                format!(": write `String({})` (spec 2.1)", text(e))
            }
            (Ty::Optional(_), _) => String::new(),
            // `none` itself has its own message.
            _ if matches!(e.kind, ExprKind::None) => String::new(),
            (_, Ty::Optional(inner)) if self.inf.clone().unify(inner, want) => {
                let default = match want {
                    Ty::Prim(Prim::String) => "\"\"",
                    Ty::Prim(Prim::Bool) => "false",
                    Ty::Prim(Prim::Float | Prim::Float32) => "0.0",
                    Ty::Prim(p) if p.is_int() => "0",
                    Ty::List(_) => "[]",
                    _ => "…",
                };
                let e = text(e);
                format!(
                    ": it may be `none`, so give a default, as `{e} ?? {default}`, or take its value with `if let value = {e} {{ … }}` (spec 2.7)"
                )
            }
            (json, _) if *json == self.builtin_ty("Json") => format!(
                ": write `json.of({})`, with `use std.json` (spec 2.12)",
                text(e)
            ),
            (Ty::List(item), Ty::Map(..)) if self.is_std(item, "std.http.hpack", "Header") => {
                let ExprKind::Map(entries) = &e.kind else {
                    return ": write `[Header(name: …, value: …)]`, with `use std.http.{Header}` (spec 14.11)".to_string();
                };
                let each: Vec<String> = (entries.iter())
                    .map(|(k, v)| format!("Header(name: {}, value: {})", text(k), text(v)))
                    .collect();
                format!(
                    ": write `[{}]`, with `use std.http.{{Header}}` (spec 14.11)",
                    each.join(", ")
                )
            }
            _ => String::new(),
        }
    }

    /// Whether `t` is type `name` of standard library module `module`.
    pub(crate) fn is_std(&self, t: &Ty, module: &str, name: &str) -> bool {
        let Ty::Adt(def, _) = self.inf.resolve(t) else {
            return false;
        };
        let d = &self.res.defs[def];
        d.name == name
            && d.span
                .is_some_and(|s| self.res.modules[self.res.module_at(s.start)].name == module)
    }

    /// `http.get(url, headers: …)`: `http.request` is the one that takes
    /// them (14.11). Empty for any other function.
    pub(crate) fn request_help(&self, callee: Callee, arg: &str) -> String {
        // `t.wait(timeout: d)`.
        if arg == "timeout" {
            return ": a time limit goes after the call, as in `f(x).timeout(5.seconds)` (spec 9.6)".to_string();
        }
        let Callee::Fn(def) = callee else {
            return String::new();
        };
        let d = &self.res.defs[def];
        let http = (d.span)
            .is_some_and(|s| self.res.modules[self.res.module_at(s.start)].name == "std.http");
        if http && d.name == "post" && matches!(arg, "json" | "data" | "body") {
            return ": to send JSON and read the answer as a `T`, write `http.post_json<T>(url, body)` (spec 14.11)".to_string();
        }
        let method = match d.name.as_str() {
            "get" | "get_json" => "GET",
            "post" | "post_json" => "POST",
            _ => return String::new(),
        };
        match http && arg == "headers" {
            true => format!(
                ": write `http.request(\"{method}\", url, headers: [Header(name: …, value: …)])`, with `use std.http.{{Header}}` (spec 14.11)"
            ),
            false => String::new(),
        }
    }

    /// What to write for `l op r`, where `l` is of a library's type with
    /// no such operator: the days between two dates, the number a `Json`
    /// holds.
    pub(crate) fn library_operator(
        &self,
        op: BinaryOp,
        l: &Expr,
        r: &Expr,
        lt: &Ty,
    ) -> Option<String> {
        let a = self.with_module(l, receiver(l));
        let b = self.with_module(r, receiver(r));
        let compares = matches!(
            op,
            BinaryOp::Lt | BinaryOp::Le | BinaryOp::Gt | BinaryOp::Ge
        );
        if self.is_std(lt, "std.time", "Date") {
            let days = format!("{b}.days_until({})", text(l));
            return match op {
                BinaryOp::Sub => Some(format!(
                    "write `{days}` for the days between them (spec 14.4)"
                )),
                _ if compares => Some(format!("write `{days} {} 0` (spec 14.4)", op.as_str())),
                _ => None,
            };
        }
        if self.is_std(lt, "std.time", "Time") && compares {
            return Some(format!(
                "write `{a}.iso() {} {b}.iso()` (spec 14.4)",
                op.as_str()
            ));
        }
        let dated = self.is_std(lt, "std.time", "DateTime");
        if dated && matches!(r.kind, ExprKind::Int(_)) {
            return Some(format!(
                "a moment is a number of milliseconds, so write `time.now_ms() {} {}_000` for seconds (spec 14.4)",
                op.as_str(),
                text(r)
            ));
        }
        if dated && (compares || op == BinaryOp::Sub) {
            let what = match op {
                BinaryOp::Sub => " for the milliseconds between them",
                _ => "",
            };
            return Some(format!(
                "write `{a}.utc_ms() {} {b}.utc_ms()`{what} (spec 14.4)",
                op.as_str()
            ));
        }
        if *lt != self.builtin_ty("Json") {
            return None;
        }
        let (read, none) = match &r.kind {
            ExprKind::Float(_) => ("float", "0.0"),
            ExprKind::Str(_) => ("text", "\"\""),
            _ => ("int", "0"),
        };
        let known = matches!(
            r.kind,
            ExprKind::Int(_) | ExprKind::Float(_) | ExprKind::Str(_)
        );
        let other = match known {
            true => text(r),
            false => "…".to_string(),
        };
        Some(format!(
            "read what it holds first, as `({a}.{read}() ?? {none}) {} {other}` (spec 2.12)",
            op.as_str()
        ))
    }

    /// What to write for method `name` called on `base`, whose type
    /// `recv` is optional or a `Char` and lacks it, when the value inside,
    /// or a `String`, has it.
    pub(crate) fn unwrapped_method(
        &mut self,
        recv: &Ty,
        base: &Expr,
        name: &str,
        args: &[Arg],
    ) -> Option<String> {
        let call = |on: &str| {
            let given: Option<Vec<String>> = (args.iter())
                .map(|a| written(&a.value).filter(|_| a.name.is_none()))
                .collect();
            format!(
                "{on}.{name}({})",
                given.map_or("…".into(), |g| g.join(", "))
            )
        };
        match recv {
            Ty::Prim(Prim::Char) if self.has_method(&Ty::Prim(Prim::String), name) => {
                let made = call(&format!("String({})", text(base)));
                Some(format!(
                    "a `Char` is one character, not text: write `{made}` (spec 2.1)"
                ))
            }
            Ty::Optional(inner) if self.has_method(inner, name) => {
                let b = text(base);
                // `if n != none { … }` was the usual try (4.1).
                Some(format!(
                    "it may be `none`, and a check such as `{b} != none` doesn't change its type. Write `{}`, or `if let value = {b} {{ {} }}` (spec 2.7)",
                    call(&format!("{}?", receiver(base))),
                    call("value"),
                ))
            }
            _ => None,
        }
    }

    fn has_method(&mut self, t: &Ty, name: &str) -> bool {
        let t = self.inf.resolve(t);
        let own = match &t {
            Ty::Adt(def, _) => self.methods.get(def).is_some_and(|m| m.contains_key(name)),
            Ty::Prim(p) => (self.ext_methods.get(p.name())).is_some_and(|m| m.contains_key(name)),
            _ => false,
        };
        own || self.builtin_method(&t, name).is_some()
    }
}

impl Checker<'_> {
    /// The error for call `e` on a line of its own, whose value of type
    /// `t` is thrown away (spec 3.7).
    pub(crate) fn unused_result(&self, e: &Expr, t: &Ty) -> String {
        let what = format!("the result of {} is unused: ", self.describe(e));
        match self.inf.resolve(t) {
            // `time.after(1.seconds, f)`: `const _ = …` would cancel it.
            Ty::Builtin("Task", _) => format!(
                "{what}it is a task, which is cancelled when this function returns. Wait for it: `try {}.wait()` (spec 9.2)",
                text(e)
            ),
            t => match self.changed_copy(e, &t) {
                Some(x) => format!(
                    "{what}it is a new value, and `{x}` stays as it is. Keep it with `{x} = {}`",
                    self.with_module(e, text(e))
                ),
                None => format!("{what}use it, or write `const _ = …` to throw it away"),
            },
        }
    }

    /// `random.shuffle(cards)`: the name given to the call when what it
    /// gives has that name's type, so its caller meant to change it.
    fn changed_copy(&self, e: &Expr, gives: &Ty) -> Option<String> {
        let ExprKind::Call { args, .. } = &e.kind else {
            return None;
        };
        let [Arg { value, .. }] = &args[..] else {
            return None;
        };
        let ExprKind::Name(id) = &value.kind else {
            return None;
        };
        let given = self.type_at(value.type_span())?;
        let list = matches!(gives, Ty::List(_) | Ty::Map(..) | Ty::Set(_));
        (list && self.inf.resolve(&given) == *gives).then(|| id.name.clone())
    }

    /// After `return value` in a function: when it has no `->`, so the
    /// error told at `told` says only that nothing was expected, what to
    /// write (spec 3.1).
    pub(crate) fn no_arrow_help(&mut self, told: usize, ret: &Ty, given: &Ty) {
        let name = self.ctx.as_ref().map_or("", |c| c.name.as_str());
        if !matches!(ret, Ty::Unit) || matches!(name, "" | "main" | "this lambda") {
            return;
        }
        let name = name.to_string();
        let ty = self.show(given);
        if let Some(e) = self.errors.get_mut(told) {
            let help = format!(
                ": `{name}` has no `->`, so it returns nothing: write `-> {ty}` (spec 3.1)"
            );
            e.message.push_str(&help);
        }
    }

    /// Adds to the error at `told`, about a dict literal's value of
    /// another type, the record to write when its keys are names.
    pub(crate) fn record_help(&mut self, told: usize, entries: &[(Expr, Expr)]) {
        if let (Some(e), Some(record)) = (self.errors.get_mut(told), as_record(entries)) {
            let help = format!(
                ": a dict's values are of one type. For an object with fields, write a record, `{record}` (spec 2.14)"
            );
            e.message.push_str(&help);
        }
    }

    /// `user.name` on a dict with text keys: how to read the value.
    pub(crate) fn dict_field(&self, t: &Ty, base: &Expr, name: &str) -> String {
        match t {
            Ty::Map(k, _) if self.inf.resolve(k) == Ty::Prim(Prim::String) => format!(
                ": a dict's value is read by its key, `{}[\"{name}\"]` (spec 2.2). To read it as a field, make a record, `({name}: …)`, not a dict (spec 2.14)",
                receiver(base)
            ),
            _ => String::new(),
        }
    }

    /// `b.onClick` of a record with `on_click`: the field meant, spelled
    /// but for capitals and `_` as `name` is (spec 1.5).
    pub(crate) fn field_spelled(&self, t: &Ty, name: &str) -> String {
        // `e.message`, other languages' error text.
        if matches!(t, Ty::Builtin("Error", _)) && crate::other_names::is_error_text(name) {
            return ": the error is its message: write `print(e)`, or `String(e)` for the text (spec 5.5)".to_string();
        }
        let names: Vec<String> = match t {
            Ty::Adt(def, _) => match self.types.get(def).map(|t| &t.shape) {
                Some(crate::checker::Shape::Record(fields)) => {
                    fields.iter().map(|f| f.name.clone()).collect()
                }
                _ => Vec::new(),
            },
            Ty::Anon(fields, _) => fields.iter().map(|(n, _)| n.clone()).collect(),
            _ => Vec::new(),
        };
        kavach_resolver::same_but_case(name, names.iter().map(String::as_str))
            .map_or(String::new(), |m| format!("; did you mean `{m}`?"))
    }
}

/// `{name: "Ana", age: 3}` whose values have several
/// types: the record to write for a dict with names for keys (spec 2.14).
/// `None` when a key isn't a name.
pub(crate) fn as_record(entries: &[(Expr, Expr)]) -> Option<String> {
    let name = |t: &&str| {
        t.starts_with(|c: char| c.is_ascii_lowercase())
            && t.chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
            && Keyword::lookup(t).is_none()
    };
    let fields: Option<Vec<String>> = (entries.iter())
        .map(|(k, v)| {
            plain_text(k)
                .filter(name)
                .map(|k| format!("{k}: {}", text(v)))
        })
        .collect();
    let fields = fields.filter(|f| !f.is_empty())?;
    Some(format!("({})", fields.join(", ")))
}

/// What to write for `xs.sort((a, b) => a.age - b.age)`, the comparing
/// function of other languages, and for `xs.sort(reverse: true)` and
/// `xs.sort(key: f)`: Kavach's `sort_by` takes the key (spec 14.2).
pub(crate) fn sort_call(base: &Expr, method: &str, args: &[Arg]) -> Option<String> {
    let [first, ..] = args else { return None };
    let xs = receiver(base);
    let named = first.name.as_ref().map(|n| n.name.as_str());
    if method == "sort" && named == Some("reverse") {
        return Some(format!(
            "`sort` sorts the smallest first: write `{xs}.sort()[::-1]` for the largest first (spec 2.19)"
        ));
    }
    if method == "sort" && named == Some("key") {
        let key = text(&first.value);
        return Some(format!(
            "`sort` takes no key: write `{xs}.sort_by({key})` (spec 14.2)"
        ));
    }
    let compares = match &first.value.kind {
        ExprKind::Lambda { params, body } => match params.as_slice() {
            [a, b] => Some((a.name.name.as_str(), b.name.name.as_str(), body)),
            _ => None,
        },
        _ => None,
    };
    let Some((a, b, body)) = compares else {
        let given = match first.value.kind {
            ExprKind::Lambda { .. } | ExprKind::DotLambda(_) => text(&first.value),
            _ => return None,
        };
        return (method == "sort").then(|| {
            format!("`sort` takes no function: write `{xs}.sort_by({given})` (spec 14.2)")
        });
    };
    let what = match method {
        "sort" => "`sort` takes no function, and `sort_by` takes one that gives what to sort by",
        _ => "`sort_by` takes a function of one item, which gives what to sort by",
    };
    // `a.age - b.age`, `a.name.localeCompare(b.name)`: the two sides.
    let sides = match &body.kind {
        ExprKind::Binary(BinaryOp::Sub, l, r) => Some((&**l, &**r)),
        ExprKind::Call { callee, args, .. } => match (&callee.kind, args.as_slice()) {
            (ExprKind::Field { base, name, .. }, [x])
                if matches!(name.name.as_str(), "localeCompare" | "compare") =>
            {
                Some((&**base, &x.value))
            }
            _ => None,
        },
        _ => None,
    };
    let key = sides.and_then(|(l, r)| {
        let (l, r) = (written(l)?, written(r)?);
        // `key` with `a` for the item, and whether `r` is it with `b`.
        let of = |side: &str, item: &str| {
            side.strip_prefix(item)
                .filter(|rest| rest.is_empty() || rest.starts_with(['.', '[']))
                .map(str::to_string)
        };
        match (of(&l, a), of(&r, b), of(&l, b), of(&r, a)) {
            (Some(x), Some(y), ..) if x == y => Some((x, false)),
            (_, _, Some(x), Some(y)) if x == y => Some((x, true)),
            _ => None,
        }
    });
    let (down, how) = match key {
        Some((_, down)) => (down, key.map(|(k, _)| k).unwrap_or_default()),
        None => {
            return Some(format!(
                "{what}: write `{xs}.sort_by({a} => {a}.…)`, and `[::-1]` after it for the largest first (spec 14.2)"
            ));
        }
    };
    let sorted = match how.is_empty() {
        true => format!("{xs}.sort()"),
        false => format!("{xs}.sort_by({a} => {a}{how})"),
    };
    Some(match down {
        true => format!("{what}: write `{sorted}[::-1]` for the largest first (spec 14.2)"),
        false => format!(
            "{what}: write `{sorted}`, and `[::-1]` after it for the largest first (spec 14.2)"
        ),
    })
}
