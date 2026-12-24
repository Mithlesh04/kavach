// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The shape table as text, so an executable can carry it to the runtime
//! (`kavach build`). One shape per line:
//!
//! ```text
//! str | dec | err | regex | list T | map K V | set T | shared T | opt T | tup T T…
//! fn R P P… (a function value) | clo T T… (a closure's captures)
//! rec Name field:T field:T:s…          (s: secret, jNAME: a JSON name)
//! union Name Variant=field:T,field:T…
//! ```
//!
//! A variant that carries a value (spec 2.6) has it after its name:
//! `NotFound~i404=`, or `Get~t474554=`, the text's UTF-8 bytes in hex.
//!
//! Types are `i8`…`u64`, `f64`, `f32`, `bool`, `char`, `unit`, or `r<id>` for a
//! heap type. Names are identifiers, so they never hold the separators.

use crate::ir::{FieldShape, Shape, Type, VariantShape, VariantValue};

const SCALARS: [(Type, &str); 13] = [
    (Type::I8, "i8"),
    (Type::I16, "i16"),
    (Type::I32, "i32"),
    (Type::I64, "i64"),
    (Type::U8, "u8"),
    (Type::U16, "u16"),
    (Type::U32, "u32"),
    (Type::U64, "u64"),
    (Type::F64, "f64"),
    (Type::F32, "f32"),
    (Type::Bool, "bool"),
    (Type::Char, "char"),
    (Type::Unit, "unit"),
];

fn ty(t: Type) -> String {
    match t {
        Type::Ref(id) => format!("r{id}"),
        t => SCALARS
            .iter()
            .find(|(s, _)| *s == t)
            .map_or("unit", |(_, n)| n)
            .to_string(),
    }
}

fn parse_ty(text: &str) -> Option<Type> {
    if let Some(id) = text.strip_prefix('r') {
        return id.parse().ok().map(Type::Ref);
    }
    SCALARS.iter().find(|(_, n)| *n == text).map(|(t, _)| *t)
}

fn field(f: &FieldShape) -> String {
    let secret = if f.secret { ":s" } else { "" };
    let json: String = (f.json.iter()).map(|j| format!(":j{}", name(j))).collect();
    format!("{}:{}{secret}{json}", f.name, ty(f.ty))
}

fn parse_field(text: &str) -> Option<FieldShape> {
    let mut parts = text.split(':');
    let name = parts.next()?.to_string();
    let ty = parse_ty(parts.next()?)?;
    let (mut secret, mut json) = (false, Vec::new());
    for part in parts {
        match part.strip_prefix('j') {
            Some(name) => json.push(parse_name(name)?),
            None => secret = part == "s",
        }
    }
    Some(FieldShape {
        name,
        ty,
        secret,
        json,
    })
}

/// A variant's value after its name: `~i404`, `~t474554`, or nothing.
fn value(v: &Option<VariantValue>) -> String {
    match v {
        Some(VariantValue::Int(n)) => format!("~i{n}"),
        Some(VariantValue::Text(t)) => {
            let hex: String = t.bytes().map(|b| format!("{b:02x}")).collect();
            format!("~t{hex}")
        }
        None => String::new(),
    }
}

/// A union's or variant's name, with the characters this format splits on
/// written as `%XX`: an inline union is named `String | Int`, and a member
/// may be `{String: Int}` or `(Int, String)`.
fn name(n: &str) -> String {
    let mut out = String::with_capacity(n.len());
    for c in n.chars() {
        match c {
            ' ' | '%' | '=' | ',' | '~' | ':' | '\n' | '\r' => {
                out.push_str(&format!("%{:02x}", c as u8));
            }
            _ => out.push(c),
        }
    }
    out
}

fn parse_name(text: &str) -> Option<String> {
    let mut out = Vec::with_capacity(text.len());
    let mut bytes = text.bytes();
    while let Some(b) = bytes.next() {
        if b == b'%' {
            let hex = [bytes.next()?, bytes.next()?];
            out.push(u8::from_str_radix(std::str::from_utf8(&hex).ok()?, 16).ok()?);
        } else {
            out.push(b);
        }
    }
    String::from_utf8(out).ok()
}

fn parse_value(text: &str) -> Option<VariantValue> {
    if let Some(n) = text.strip_prefix('i') {
        return whole(n).map(VariantValue::Int);
    }
    let hex = text.strip_prefix('t')?.as_bytes();
    let bytes = hex
        .chunks(2)
        .map(|b| u8::from_str_radix(std::str::from_utf8(b).ok()?, 16).ok())
        .collect::<Option<Vec<u8>>>()?;
    String::from_utf8(bytes).ok().map(VariantValue::Text)
}

/// A whole number written in decimal, read digit by digit: every program's
/// runtime reads the shape table, and `str::parse::<i128>` would link
/// 128-bit parsing into each of them (decision 0024).
fn whole(text: &str) -> Option<i128> {
    let (minus, digits) = match text.strip_prefix('-') {
        Some(d) => (true, d),
        None => (false, text),
    };
    if digits.is_empty() {
        return None;
    }
    let mut n: i128 = 0;
    for b in digits.bytes() {
        let d = i128::from(b.checked_sub(b'0').filter(|d| *d < 10)?);
        n = n.checked_mul(10)?.checked_add(d)?;
    }
    Some(if minus { -n } else { n })
}

pub fn encode_shapes(shapes: &[Shape]) -> String {
    let line = |s: &Shape| match s {
        Shape::Str => "str".to_string(),
        Shape::Bytes => "bytes".to_string(),
        Shape::Socket => "socket".to_string(),
        Shape::Reader(t) => format!("reader {}", ty(*t)),
        Shape::Decimal => "dec".to_string(),
        Shape::BigInt => "bigint".to_string(),
        Shape::Error => "err".to_string(),
        Shape::Regex => "regex".to_string(),
        Shape::Num(n) => format!("num {n}"),
        Shape::Whole { lo, hi, bits } => format!("whole {lo} {hi} {bits}"),
        Shape::List(t) => format!("list {}", ty(*t)),
        Shape::Map(k, v) => format!("map {} {}", ty(*k), ty(*v)),
        Shape::Set(t) => format!("set {}", ty(*t)),
        Shape::Shared(t) => format!("shared {}", ty(*t)),
        Shape::Task(t) => format!("task {}", ty(*t)),
        Shape::Channel(t) => format!("chan {}", ty(*t)),
        Shape::Func(params, ret, err) => {
            let params: Vec<String> = params.iter().map(|t| ty(*t)).collect();
            let word = match err {
                Some(e) => format!("fnf {}", ty(*e)),
                None => "fn".to_string(),
            };
            format!("{word} {} {}", ty(*ret), params.join(" "))
                .trim_end()
                .to_string()
        }
        Shape::Closure(ts) => {
            let items: Vec<String> = ts.iter().map(|t| ty(*t)).collect();
            format!("clo {}", items.join(" ")).trim_end().to_string()
        }
        Shape::Optional(t) => format!("opt {}", ty(*t)),
        Shape::Tuple(ts) => {
            let items: Vec<String> = ts.iter().map(|t| ty(*t)).collect();
            format!("tup {}", items.join(" ")).trim_end().to_string()
        }
        Shape::Record {
            name,
            fields,
            drop,
            columns,
        } => {
            let fields: Vec<String> = fields.iter().map(field).collect();
            // `Drop` and `Columns` never go together (spec 2.26).
            let tag = match (drop, columns) {
                (true, _) => "drec",
                (_, true) => "crec",
                _ => "rec",
            };
            format!("{tag} {name} {}", fields.join(" "))
                .trim_end()
                .to_string()
        }
        Shape::Iface { name, methods } => {
            let ms: Vec<String> = methods
                .iter()
                .map(|(n, t)| format!("{n}:{}", ty(*t)))
                .collect();
            format!("iface {name} {}", ms.join(" "))
                .trim_end()
                .to_string()
        }
        Shape::Union { name, variants } => {
            let vs: Vec<String> = variants
                .iter()
                .map(|v| {
                    let fields: Vec<String> = v.fields.iter().map(field).collect();
                    format!(
                        "{}{}={}",
                        self::name(&v.name),
                        value(&v.value),
                        fields.join(",")
                    )
                })
                .collect();
            format!("union {} {}", self::name(name), vs.join(" "))
                .trim_end()
                .to_string()
        }
    };
    shapes.iter().map(line).collect::<Vec<_>>().join("\n")
}

/// `read` on each of `words`, or none when one can't be read. A plain
/// loop, as every program links this table's reader (decision 0024):
/// made of iterators, it was twice the code.
fn each<T>(words: &[&str], read: fn(&str) -> Option<T>) -> Option<Vec<T>> {
    let mut out = Vec::with_capacity(words.len());
    for w in words {
        out.push(read(w)?);
    }
    Some(out)
}

fn parse_method(text: &str) -> Option<(String, Type)> {
    let (n, t) = text.split_once(':')?;
    Some((n.to_string(), parse_ty(t)?))
}

fn parse_variant(text: &str) -> Option<VariantShape> {
    let (name, fields) = text.split_once('=')?;
    let (name, value) = match name.split_once('~') {
        Some((name, v)) => (name, Some(parse_value(v)?)),
        None => (name, None),
    };
    let mut out = VariantShape {
        name: parse_name(name)?,
        value,
        fields: Vec::new(),
    };
    for f in fields.split(',') {
        if !f.is_empty() {
            out.fields.push(parse_field(f)?);
        }
    }
    Some(out)
}

pub fn decode_shapes(text: &str) -> Option<Vec<Shape>> {
    let mut shapes = Vec::new();
    let mut words: Vec<&str> = Vec::new();
    for line in text.split('\n') {
        if line.is_empty() {
            continue;
        }
        words.clear();
        for w in line.split(' ') {
            words.push(w);
        }
        shapes.push(decode_shape(words[0], &words[1..])?);
    }
    Some(shapes)
}

/// The shape of kind `kind`, with the words after it.
fn decode_shape(kind: &str, rest: &[&str]) -> Option<Shape> {
    let first = || parse_ty(rest.first()?);
    let name = || rest.first().map(|n| n.to_string());
    Some(match kind {
        "str" => Shape::Str,
        "bytes" => Shape::Bytes,
        "socket" => Shape::Socket,
        "reader" => Shape::Reader(first()?),
        "dec" => Shape::Decimal,
        "bigint" => Shape::BigInt,
        "err" => Shape::Error,
        "regex" => Shape::Regex,
        "num" => Shape::Num(rest.first()?.parse().ok()?),
        "whole" => Shape::Whole {
            lo: rest.first()?.parse().ok()?,
            hi: rest.get(1)?.parse().ok()?,
            bits: rest.get(2)?.parse().ok()?,
        },
        "list" => Shape::List(first()?),
        "map" => Shape::Map(first()?, parse_ty(rest.get(1)?)?),
        "set" => Shape::Set(first()?),
        "shared" => Shape::Shared(first()?),
        "task" => Shape::Task(first()?),
        "chan" => Shape::Channel(first()?),
        "fn" => Shape::Func(each(rest.get(1..)?, parse_ty)?, first()?, None),
        "fnf" => Shape::Func(
            each(rest.get(2..)?, parse_ty)?,
            parse_ty(rest.get(1)?)?,
            Some(first()?),
        ),
        "clo" => Shape::Closure(each(rest, parse_ty)?),
        "opt" => Shape::Optional(first()?),
        "tup" => Shape::Tuple(each(rest, parse_ty)?),
        "rec" | "drec" | "crec" => Shape::Record {
            name: name()?,
            fields: each(rest.get(1..)?, parse_field)?,
            drop: kind == "drec",
            columns: kind == "crec",
        },
        "iface" => Shape::Iface {
            name: name()?,
            methods: each(rest.get(1..)?, parse_method)?,
        },
        "union" => Shape::Union {
            name: parse_name(rest.first()?)?,
            variants: each(rest.get(1..)?, parse_variant)?,
        },
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shapes_survive_encoding() {
        let f = |name: &str, ty, secret| FieldShape {
            name: name.into(),
            ty,
            secret,
            json: Vec::new(),
        };
        // Names in JSON may hold any character (spec 2.12).
        let named = |json: &str, secret| FieldShape {
            json: json.split('|').map(str::to_string).collect(),
            ..f("naam", Type::Ref(0), secret)
        };
        let shapes = vec![
            Shape::Record {
                name: "Named".into(),
                fields: vec![named("s", false), named("a: b,c=d~j%\n|uid", true)],
                drop: false,
                columns: false,
            },
            Shape::Str,
            Shape::Decimal,
            Shape::BigInt,
            Shape::Error,
            Shape::Regex,
            Shape::List(Type::Ref(0)),
            Shape::Map(Type::Ref(0), Type::I64),
            Shape::Set(Type::Char),
            Shape::Shared(Type::Bool),
            Shape::Task(Type::F64),
            Shape::Channel(Type::I64),
            Shape::Func(vec![Type::I64, Type::Ref(0)], Type::Unit, None),
            Shape::Func(vec![Type::Bool], Type::F64, Some(Type::Ref(0))),
            Shape::Closure(vec![Type::Ref(1)]),
            Shape::Closure(Vec::new()),
            Shape::Optional(Type::Char),
            Shape::Tuple(vec![Type::I8, Type::U64, Type::F64]),
            Shape::Tuple(Vec::new()),
            Shape::Record {
                name: "Gebruiker".into(),
                fields: vec![f("naam", Type::Ref(0), false), f("pin", Type::I32, true)],
                drop: false,
                columns: true,
            },
            Shape::Record {
                name: "Empty".into(),
                fields: Vec::new(),
                drop: true,
                columns: false,
            },
            Shape::Union {
                name: "Status".into(),
                variants: vec![
                    VariantShape {
                        name: "Paid".into(),
                        fields: Vec::new(),
                        value: None,
                    },
                    VariantShape {
                        name: "Late".into(),
                        fields: vec![f("days", Type::I64, false), f("note", Type::Ref(0), false)],
                        value: None,
                    },
                ],
            },
            Shape::Union {
                name: "Unit".into(),
                variants: [
                    ("Inch", "\""),
                    ("Space", "a b=c,d~e"),
                    ("Hindi", "हिन्दी"),
                    ("None", ""),
                ]
                .iter()
                .map(|(name, text)| VariantShape {
                    name: (*name).into(),
                    fields: Vec::new(),
                    value: Some(VariantValue::Text((*text).into())),
                })
                .collect(),
            },
            // An inline union (spec 2.6): its names hold spaces and more.
            Shape::Union {
                name: "String | {String: Int} | (Int, String) | 100%".into(),
                variants: ["String", "{String: Int}", "(Int, String)", "a=b~c"]
                    .iter()
                    .map(|n| VariantShape {
                        name: (*n).into(),
                        fields: vec![f("value", Type::Ref(0), false)],
                        value: None,
                    })
                    .collect(),
            },
            Shape::Union {
                name: "Code".into(),
                variants: vec![VariantShape {
                    name: "Low".into(),
                    fields: Vec::new(),
                    value: Some(VariantValue::Int(-1)),
                }],
            },
            // An `Unknown` nothing but `none` goes into has no members.
            Shape::Union {
                name: "Unknown | ".into(),
                variants: Vec::new(),
            },
        ];
        assert_eq!(decode_shapes(&encode_shapes(&shapes)), Some(shapes));
    }
}
