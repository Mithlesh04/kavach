// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! How run-time values print (spec 1.11).

use crate::frozen::SEALED;
use crate::shown::Shown;
use crate::value::{Field, Value};
use kavach_resolver::DefId;
use kavach_runtime_core::walks;
use std::fmt::Write;

impl Value<'_> {
    /// How `print` shows the value: text as is, everything else like code.
    pub fn display(&self) -> String {
        let mut out = String::new();
        self.write(&mut out, true);
        out
    }

    /// The value written the way code writes it: text in quotes, even at
    /// the top level.
    pub(crate) fn display_code(&self) -> String {
        let mut out = String::new();
        self.write(&mut out, false);
        out
    }

    /// The value as code, each variant written with its union's name, as
    /// a program writes it (decision 0070): for examples and found cases.
    /// `union` gives a union's name.
    pub(crate) fn source_code(&self, union: &dyn Fn(DefId) -> String) -> String {
        let mut out = String::new();
        self.write_as(&mut out, false, Some(union), None);
        out
    }

    fn write(&self, out: &mut String, top: bool) {
        self.write_as(out, top, None, None);
        walks::end_shown(out);
    }

    /// As `display` (`top`) or `display_code`, with the values in `texts`
    /// (by address) shown as their `display()` gave (spec 1.11).
    pub(crate) fn write_shown(&self, top: bool, texts: &Shown) -> String {
        let mut out = String::new();
        self.write_as(&mut out, top, None, Some(texts));
        walks::end_shown(&mut out);
        out
    }

    fn write_as(
        &self,
        out: &mut String,
        top: bool,
        union: Option<&dyn Fn(DefId) -> String>,
        shown: Option<&Shown>,
    ) {
        if let Some(text) = shown.and_then(|m| m.get(&(std::ptr::from_ref(self) as usize))) {
            out.push_str(text);
            return;
        }
        // Past 1 GB of text (spec 5.6), or nested too deeply: what shows
        // it panics (`stack.rs`).
        if walks::too_long(out.len()) || walks::too_deep() {
            return;
        }
        let list = |out: &mut String, items: &[Value<'_>]| {
            for (i, v) in items.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                v.write_as(out, false, union, shown);
            }
        };
        let fields = |out: &mut String, name: &str, fields: &[Field<'_>]| {
            // A `partial` value shows the fields given or cleared (2.24).
            let partial = kavach_kir::is_partial(name);
            if !partial {
                out.push_str(name);
            }
            if fields.is_empty() && !partial {
                return;
            }
            out.push('(');
            let listed = fields.iter().filter(|f| !partial || !f.value.left_out());
            for (i, f) in listed.enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                let _ = write!(out, "{}: ", f.name);
                if f.secret {
                    out.push_str("<secret>");
                } else if f.shows_stream() {
                    out.push_str("<Stream>");
                } else {
                    f.value.write_as(out, false, union, shown);
                }
            }
            out.push(')');
        };
        match self {
            // As its member prints (spec 1.11, 2.6).
            Value::Member(_, v) => v.write_as(out, top, union, shown),
            Value::Unit => out.push_str("()"),
            Value::Int(n, _) => {
                let _ = write!(out, "{n}");
            }
            Value::Float(f) => out.push_str(&kavach_runtime_core::format_float(*f)),
            Value::Float32(f) => out.push_str(&kavach_runtime_core::format_float32(*f)),
            Value::Decimal(d) => {
                let _ = write!(out, "{d}");
            }
            Value::BigInt(n) | Value::Wide(n, _) => {
                let _ = write!(out, "{n}");
            }
            Value::BigDecimal(d) => {
                let _ = write!(out, "{d}");
            }
            Value::Bool(b) => {
                let _ = write!(out, "{b}");
            }
            Value::Char(c) if top => out.push(*c),
            Value::Char(c) => out.push_str(&kavach_runtime_core::quoted(&c.to_string(), '\'')),
            Value::Str(s) if top => walks::push_shown(out, s),
            Value::Str(s) => walks::push_shown(out, &kavach_runtime_core::quoted(s, '"')),
            Value::List(items) => {
                out.push('[');
                list(out, items);
                out.push(']');
            }
            Value::Regex(r) => {
                let _ = write!(out, "Regex({:?})", r.source());
            }
            Value::Ticker(ms) => {
                let _ = write!(out, "time.every_ms({ms})");
            }
            // As `<function>` is: not values to read (spec 1.11).
            Value::Task(_) => out.push_str("<Task>"),
            Value::Tasks(_) => out.push_str("<Tasks>"),
            Value::Bytes(b) => out.push_str(&crate::bytes::show(b)),
            Value::Reader(_) | Value::Stream(_) => out.push_str("<Stream>"),
            Value::Socket(_) | Value::FakeConn(_) => out.push_str("Socket"),
            Value::Channel(_, None) => out.push_str("<Sender>"),
            Value::Channel(_, Some(_)) => out.push_str("<Receiver>"),
            Value::Set(s) => {
                out.push_str("Set.of(");
                for (i, (k, _)) in s.entries().enumerate() {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    k.write_as(out, false, union, shown);
                }
                out.push(')');
            }
            // As a map is written (spec 2.2, decision 0129).
            Value::Map(m) if m.is_empty() => out.push_str("{:}"),
            Value::Map(m) => {
                out.push('{');
                for (i, (k, v)) in m.entries().enumerate() {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    k.write_as(out, false, union, shown);
                    out.push_str(": ");
                    v.write_as(out, false, union, shown);
                }
                out.push('}');
            }
            Value::Tuple(items) => {
                out.push('(');
                list(out, items);
                out.push(')');
            }
            Value::None => out.push_str("none"),
            // A `Json` prints as compact JSON text (spec 2.12).
            Value::Variant { union, .. } if crate::json::is_json(*union) => {
                out.push_str(&kavach_runtime_core::json::write(
                    &crate::json::json_tree(self),
                    0,
                ));
            }
            // As its value: never its key (decision 0169).
            Value::Record { def: SEALED, .. } => self.unsealed().write_as(out, top, union, shown),
            Value::Record {
                name, fields: fs, ..
            } => fields(out, name, fs),
            Value::Variant {
                union: def,
                name,
                fields: fs,
                ..
            } => {
                if let Some(union) = union.map(|u| u(*def)).filter(|u| !u.is_empty()) {
                    out.push_str(&union);
                    out.push('.');
                }
                fields(out, name, fs)
            }
            Value::Closure(_) | Value::Func(..) => out.push_str("<function>"),
            Value::Agent(a) => out.push_str(&format!("<agent {}>", a.decl.name.name)),
            Value::Shared(_) => out.push_str("<Shared>"),
            Value::Weak(_) => out.push_str("<Weak>"),
            // Its end left out, unless that end wouldn't fit the type:
            // `250..=255` of `UInt8`s prints so (spec 2.2).
            Value::Range(r) if r.2.is_int() && crate::ops::fits(r.1, r.2).is_none() => {
                let _ = write!(out, "{}..={}", r.0, r.1 - 1);
            }
            Value::Range(r) => {
                let _ = write!(out, "{}..{}", r.0, r.1);
            }
            Value::BuiltinError(e) => out.push_str(e),
            Value::Context(text, inner) => {
                // An empty `context` adds nothing (spec 5.7).
                if !text.is_empty() {
                    let _ = write!(out, "{text}: ");
                }
                inner.write_as(out, true, union, shown);
            }
            Value::Ok(v) | Value::Err(v) => v.write_as(out, top, union, shown),
        }
    }
}
