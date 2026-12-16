// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The forms each kind of mistake takes, as statements with the mistake
//! and their twins written right. Values come from the generator, made
//! as they could be at the statement's place, so a mistake sits inside
//! the program's own expressions, loops and branches.

use crate::body_forms::{ending, self_change};
use crate::flow_forms::{capability, secret};
use crate::mutate::{Form, Kind};
use crate::number_forms::number;
use crate::program::{Fn, Gen, Slot, Ty};

const ALL: [Ty; 8] = [
    Ty::Int,
    Ty::I8,
    Ty::I32,
    Ty::U8,
    Ty::Bool,
    Ty::Float,
    Ty::Str,
    Ty::List,
];

/// The statements of one mistake of `kind`, put at `slot`; `None` when
/// the place has nothing the chosen form needs.
pub(crate) fn make(kind: Kind, g: &mut Gen, slot: &Slot, fns: &[Fn]) -> Option<Form> {
    match kind {
        Kind::Type => wrong_type(g, slot, fns),
        Kind::Private => Some(private(g)),
        Kind::PubRead => Some(pub_read(g)),
        Kind::Capability => Some(capability(g)),
        Kind::Secret => Some(secret(g, slot)),
        Kind::Variant => Some(variant(g)),
        Kind::Ending => Some(ending(g)),
        Kind::SelfChange => Some(self_change(g)),
        Kind::Number => Some(number(g)),
    }
}

pub(crate) fn form(
    name: &'static str,
    code: &'static str,
    bad: Vec<String>,
    good: Vec<String>,
) -> Form {
    Form {
        name,
        code,
        bad,
        good,
        decls: None,
    }
}

/// A form whose two sides differ only where `{}` is: `bad` there in
/// the mistake, `good` in its twin.
pub(crate) fn swap(
    name: &'static str,
    code: &'static str,
    lines: &[&str],
    bad: &str,
    good: &str,
) -> Form {
    let fill = |with: &str| lines.iter().map(|l| l.replace("{}", with)).collect();
    form(name, code, fill(bad), fill(good))
}

/// A type other than `t`.
fn other(g: &mut Gen, t: Ty) -> Ty {
    let rest: Vec<Ty> = ALL.iter().copied().filter(|u| *u != t).collect();
    rest[g.rng.below(rest.len())]
}

/// A name or a literal of type `t` whose type is fixed: a whole number
/// goes through its `h_` function, so a bare literal can't take another
/// number type (spec 2.1). Never worked-out arithmetic, which could
/// always panic and be refused for that alone (spec 1.8).
pub(crate) fn fixed(g: &mut Gen, t: Ty) -> String {
    let e = g.leaf(t);
    match t {
        Ty::Int | Ty::I8 | Ty::I32 | Ty::U8 => format!("h_{}({e})", t.name().to_lowercase()),
        _ => e,
    }
}

/// An expression of a type other than `t`, and one of type `t`.
fn pair(g: &mut Gen, t: Ty) -> (String, String) {
    let u = other(g, t);
    (fixed(g, u), g.expr(t, 1))
}

fn wrong_type(g: &mut Gen, slot: &Slot, fns: &[Fn]) -> Option<Form> {
    const MISMATCH: &str = "type-mismatch";
    let t = ALL[g.rng.below(ALL.len())];
    match g.rng.below(8) {
        0 => {
            // An argument of a function before this one.
            let with: Vec<usize> = (0..g.fns.len())
                .filter(|i| !g.fns[*i].params.is_empty())
                .collect();
            if with.is_empty() {
                return wrong_type(g, slot, fns);
            }
            let f = g.fns[with[g.rng.below(with.len())]].clone();
            let k = g.rng.below(f.params.len());
            let args: Vec<String> = f.params.iter().map(|p| g.expr(*p, 1)).collect();
            let (bad, _) = pair(g, f.params[k]);
            let mut wrong = args.clone();
            wrong[k] = bad;
            let call = |a: &[String]| {
                let c = format!("{}({})", f.name, a.join(", "));
                if f.ret.is_some() {
                    format!("print({c})")
                } else {
                    c
                }
            };
            Some(form(
                "argument",
                MISMATCH,
                vec![call(&wrong)],
                vec![call(&args)],
            ))
        }
        1 => {
            let (bad, good) = pair(g, t);
            let lines = [&format!("const m_v: {} = {{}}", t.name()), "print(m_v)"];
            Some(swap("typed-const", MISMATCH, &lines, &bad, &good))
        }
        2 => {
            // A `let` of the program set to a value of another type.
            let vs: Vec<(String, Ty)> = (slot.vars.iter())
                .filter(|v| v.settable)
                .map(|v| (v.name.clone(), v.ty))
                .collect();
            if vs.is_empty() {
                return wrong_type(g, slot, fns);
            }
            let (v, t) = vs[g.rng.below(vs.len())].clone();
            let (bad, good) = pair(g, t);
            Some(swap(
                "assign",
                MISMATCH,
                &[&format!("{v} = {{}}")],
                &bad,
                &good,
            ))
        }
        3 => {
            let ret = slot.func.and_then(|f| fns[f].ret);
            let Some(t) = ret else {
                return wrong_type(g, slot, fns);
            };
            let c = g.expr(Ty::Bool, 1);
            let (bad, good) = pair(g, t);
            let line = format!("if {c} {{ return {{}} }}");
            Some(swap("return", MISMATCH, &[&line], &bad, &good))
        }
        4 => {
            let (bad, good) = pair(g, Ty::Int);
            let lines = ["let m_xs: [Int] = []", "m_xs.push({})", "print(m_xs)"];
            Some(swap("push", MISMATCH, &lines, &bad, &good))
        }
        5 => {
            let t = [Ty::Int, Ty::I8, Ty::I32, Ty::U8][g.rng.below(4)];
            let a = fixed(g, t);
            let (bad, good) = pair(g, t);
            let line = format!("print({a}.min({{}}))");
            Some(swap("method-argument", MISMATCH, &[&line], &bad, &good))
        }
        6 => {
            let (bad, good) = pair(g, Ty::Bool);
            let lines = ["if {} {", "    print(1)", "}"];
            Some(swap("condition", MISMATCH, &lines, &bad, &good))
        }
        _ => {
            let xs = g.expr(Ty::List, 1);
            let n = g.expr(Ty::Int, 1);
            let line = format!("print({xs}.filter(m_x => {{}}))");
            let (bad, good) = (format!("(m_x + {n})"), format!("(m_x > {n})"));
            Some(swap("filter", MISMATCH, &[&line], &bad, &good))
        }
    }
}

/// Another module's private field `note`, beside its `pub` field `name`.
fn private(g: &mut Gen) -> Form {
    const CODE: &str = "private";
    let s = g.expr(Ty::Str, 1);
    let open = "let m_a = acct.open(\"m\")";
    match g.rng.below(11) {
        0 => swap("read", CODE, &[open, "print(m_a.{})"], "note", "name"),
        1 => swap("read-method", CODE, &[open, "print(m_a.{}.len())"], "note", "name"),
        2 => swap("template", CODE, &[open, "print(`n={m_a.{}}`)"], "note", "name"),
        3 => swap("write", CODE, &[open, &format!("m_a.{{}} = {s}"), "print(m_a.level)"], "note", "name"),
        4 => swap("add-to", CODE, &[open, &format!("m_a.{{}} += {s}"), "print(m_a.level)"], "note", "name"),
        5 => swap("with", CODE, &[open, &format!("const m_b = m_a with {{ {{}}: {s} }}"), "print(m_b.level)"], "note", "name"),
        6 => swap("lambda", CODE, &[open, "print([m_a].map(m_x => m_x.{}))"], "note", "name"),
        7 => swap("holder", CODE, &["let m_h = MHolder(a: acct.open(\"m\"))", &format!("m_h.a.{{}} = {s}"), "print(m_h.a.level)"], "note", "name"),
        8 => swap("list-item", CODE, &["let m_l = [acct.open(\"m\")]", &format!("m_l[0].{{}} = {s}"), "print(m_l[0].level)"], "note", "name"),
        9 => form(
            "make",
            CODE,
            vec![
                "const m_b = acct.Account(name: \"a\", level: 1, marks: [], balance: 0, history: [], note: \"\")".into(),
                "print(m_b.level)".into(),
            ],
            vec!["const m_b = acct.open(\"a\")".into(), "print(m_b.level)".into()],
        ),
        _ => decode(CODE, "Account", "acct.open(\"x\")", "name"),
    }
}

/// `json.decode` of a type other modules can't make, `ty`, beside one
/// they can; a failed decode gives one its module made, `made`, whose
/// `pub` field `field` is printed.
fn decode(code: &'static str, ty: &str, made: &str, field: &str) -> Form {
    let line =
        |t: &str, m: &str| format!("const m_b = json.decode<acct.{t}>(\"{{}}\") catch _ => {m}");
    form(
        "decode",
        code,
        vec![line(ty, made), format!("print(m_b.{field})")],
        vec![
            line("Tag", "acct.Tag(label: \"x\")"),
            "print(m_b.label)".into(),
        ],
    )
}

/// Another module's `pub(read)` fields `balance` and `history`, beside
/// its `pub` fields `level` and `marks`.
fn pub_read(g: &mut Gen) -> Form {
    const CODE: &str = "private";
    let n = g.expr(Ty::Int, 1);
    let open = "let m_a = acct.open(\"m\")";
    let set = format!("m_a.{{}} = {n}");
    let add = format!("m_a.{{}} += {n}");
    let shown = "print(m_a.name)";
    match g.rng.below(10) {
        0 => swap("assign", CODE, &[open, &set, shown], "balance", "level"),
        1 => swap("add-to", CODE, &[open, &add, shown], "balance", "level"),
        2 => swap(
            "push",
            CODE,
            &[open, &format!("m_a.{{}}.push({n})"), shown],
            "history",
            "marks",
        ),
        3 => swap(
            "item",
            CODE,
            &[open, &format!("m_a.{{}}[0] = {n}"), shown],
            "history",
            "marks",
        ),
        4 => swap(
            "inout",
            CODE,
            &[open, "m_bump(m_a.{})", shown],
            "balance",
            "level",
        ),
        5 => swap(
            "with",
            CODE,
            &[
                open,
                &format!("const m_b = m_a with {{ {{}}: {n} }}"),
                "print(m_b.name)",
            ],
            "balance",
            "level",
        ),
        6 => swap(
            "holder",
            CODE,
            &[
                "let m_h = MHolder(a: acct.open(\"m\"))",
                &format!("m_h.a.{{}} = {n}"),
                "print(m_h.a.name)",
            ],
            "balance",
            "level",
        ),
        7 => swap(
            "list-item",
            CODE,
            &[
                "let m_l = [acct.open(\"m\")]",
                &format!("m_l[0].{{}} += {n}"),
                "print(m_l[0].name)",
            ],
            "balance",
            "level",
        ),
        8 => form(
            "make",
            CODE,
            vec![
                format!("const m_v = acct.Vault(gold: {n}, label: \"v\")"),
                "print(m_v.label)".into(),
            ],
            vec!["const m_v = acct.vault()".into(), "print(m_v.label)".into()],
        ),
        _ => decode(CODE, "Vault", "acct.vault()", "label"),
    }
}

/// A variant of the wrong union, or of none.
fn variant(g: &mut Gen) -> Form {
    const MISMATCH: &str = "type-mismatch";
    let n = g.expr(Ty::Int, 1);
    let circle = format!("MShape.Circle(r: {n})");
    let made = format!("const m_s = {circle}");
    match g.rng.below(8) {
        7 => swap(
            "unknown-enum",
            "unknown-name",
            &["const m_l: MLight = {}", "print(m_l)"],
            "MLight.Blue",
            "MLight.Green",
        ),
        0 => swap(
            "argument",
            MISMATCH,
            &["print(m_area({}))"],
            "MLight.Red",
            &circle,
        ),
        1 => swap(
            "typed-const",
            MISMATCH,
            &["const m_s: MShape = {}", "print(m_area(m_s))"],
            "MLight.Green",
            &circle,
        ),
        2 => swap(
            "list",
            MISMATCH,
            &[
                &format!("const m_l: [MShape] = [{circle}, {{}}]"),
                "print(m_l.len())",
            ],
            "MLight.Red",
            "MShape.Square(side: 2)",
        ),
        3 => swap(
            "pattern",
            MISMATCH,
            &[
                &made,
                "print(match m_s { MShape.Circle(r) => r, {} => 0, _ => 1 })",
            ],
            "MLight.Red",
            "MShape.Square(side)",
        ),
        4 => swap(
            "unknown",
            "unknown-name",
            &["print(m_area({}))"],
            &format!("MShape.Triangle(r: {n})"),
            &circle,
        ),
        5 => swap(
            "field",
            "no-field",
            &["print(m_area({}))"],
            &format!("MShape.Circle(r: {n}, side: 2)"),
            &circle,
        ),
        _ => swap(
            "bare",
            "variant",
            &["print(m_area({}))"],
            &format!("Circle(r: {n})"),
            &circle,
        ),
    }
}
