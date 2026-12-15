// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The forms of the two mistakes about where things flow: a capability
//! reaching a function that may not use it (spec 8.1), and a secret
//! reaching `print` or a parameter that isn't secret (spec 8.7).

use crate::forms::{form, swap};
use crate::mutate::Form;
use crate::program::{Gen, Slot, Ty};

/// A use of `Random` in a function whose first line doesn't allow it;
/// the twin's first line does (`mutate::cap_headers`), so both sides
/// have the same statements.
pub(crate) fn capability(g: &mut Gen) -> Form {
    let (name, lines): (&str, &[&str]) = match g.rng.below(9) {
        0 => ("direct", &["print(random.int(1, 7))"]),
        1 => ("call", &["print(m_roll())"]),
        2 => ("inferred", &["print(m_helper())"]),
        3 => ("fn-value", &["const m_f = m_roll", "print(m_f())"]),
        4 => ("lambda", &["print([1, 2].map(m_x => m_x + m_roll()))"]),
        5 => ("field-default", &["print(MDie().n)"]),
        6 => (
            "interface",
            &["const m_c: MRoller = MCup(n: 3)", "print(m_c.roll())"],
        ),
        7 => ("bound", &["print(m_twice(MCup(n: 2)))"]),
        _ => ("condition", &["if random.bool() {", "    print(1)", "}"]),
    };
    let lines: Vec<String> = lines.iter().map(|l| l.to_string()).collect();
    form(name, "capability", lines.clone(), lines)
}

/// A secret, `m_c.number`, where a secret may not go; the twin has the
/// card's plain field, `m_c.holder`, in its place.
pub(crate) fn secret(g: &mut Gen, slot: &Slot) -> Form {
    let s = g.expr(Ty::Str, 1);
    let b = g.expr(Ty::Bool, 1);
    let n = g.expr(Ty::Int, 1);
    let var = |op: &str| {
        vec![
            "let m_t = \"\"".into(),
            format!("m_t {op} {{}}"),
            "print(m_t)".into(),
        ]
    };
    let (name, lines): (&str, Vec<String>) = match g.rng.below(28) {
        0 => ("print", vec!["print({})".into()]),
        1 => ("method", vec!["print({}.upper())".into()]),
        2 => ("length", vec!["print({}.len())".into()]),
        3 => ("join", vec![format!("print(({{}} + {s}))")]),
        4 => ("template", vec!["print(`n={{}}`)".into()]),
        5 => ("list", vec!["print([{}])".into()]),
        6 => ("tuple", vec!["print(({}, 1))".into()]),
        7 => (
            "if",
            vec![format!("print((if {b} {{ {{}} }} else {{ \"\" }}))")],
        ),
        8 => (
            "match",
            vec![format!("print((match {n} {{ 0 => {{}}, _ => \"\" }}))")],
        ),
        9 => ("into-variable", var("=")),
        10 => ("add-to-variable", var("+=")),
        11 => return into_program_variable(g, slot),
        12 => return argument(g),
        19 => (
            "plain-field",
            vec!["const m_n = MNote(text: {})".into(), "print(m_n)".into()],
        ),
        // Through a change of type (decision 0292).
        23 => {
            return field(
                "plain-record",
                &["const m_r: ({}: String) = m_c.only({})", "print(m_r)"],
            );
        }
        24 => {
            return field(
                "record-in-a-list",
                &["const m_r: [({}: String)] = [m_c.only({})]", "print(m_r)"],
            );
        }
        25 => {
            return field(
                "field-pattern",
                &["const {{}: m_v} = m_c.only({})", "print(m_v)"],
            );
        }
        26 => ("own-method", vec!["{}.m_shout()".into()]),
        27 => (
            "error",
            vec![
                "const m_n = Int({}) catch m_e => {".into(),
                "    print(m_e)".into(),
                "    0".into(),
                "}".into(),
                "print(m_n)".into(),
            ],
        ),
        20 => ("dict", vec!["print({\"k\": {}})".into()]),
        21 => (
            "optional",
            vec![
                "const m_o: String? = {}".into(),
                "print(m_o ?? \"\")".into(),
            ],
        ),
        13 => ("compare", vec![format!("print(({{}} == {s}))")]),
        14 => (
            "method-argument",
            vec![format!("print({s}.contains({{}}))")],
        ),
        15 => (
            "push",
            vec![
                "let m_l: [String] = []".into(),
                "m_l.push({})".into(),
                "print(m_l)".into(),
            ],
        ),
        16 => ("lambda", vec!["print([{}].map(m_x => m_x.upper()))".into()]),
        17 => ("debug", vec!["debug({})".into()]),
        18 => (
            "loop",
            vec![
                "for m_x in [{}] {".into(),
                "    print(m_x)".into(),
                "}".into(),
            ],
        ),
        _ => (
            "destructure",
            vec![
                "const (m_p, m_q) = ({}, 1)".into(),
                "print(m_p)".into(),
                "print(m_q)".into(),
            ],
        ),
    };
    card(name, lines)
}

/// The card, then `lines` with the secret or the plain field for `{}`.
fn card(name: &'static str, lines: Vec<String>) -> Form {
    let mut all = vec!["const m_c = MCard(holder: \"h\", number: \"4111\")".to_string()];
    all.extend(lines);
    let all: Vec<&str> = all.iter().map(String::as_str).collect();
    swap(name, "secret", &all, "m_c.number", "m_c.holder")
}

/// The card, then `lines` with the name of the secret or the plain field
/// for `{}`.
fn field(name: &'static str, lines: &[&str]) -> Form {
    let mut all = vec!["const m_c = MCard(holder: \"h\", number: \"4111\")"];
    all.extend(lines);
    swap(name, "secret", &all, "number", "holder")
}

/// A `String` variable of the program given the secret, then printed.
fn into_program_variable(g: &mut Gen, slot: &Slot) -> Form {
    let vs: Vec<&str> = (slot.vars.iter())
        .filter(|v| v.settable && v.ty == Ty::Str)
        .map(|v| v.name.as_str())
        .collect();
    if vs.is_empty() {
        return card("print", vec!["print({})".into()]);
    }
    let v = vs[g.rng.below(vs.len())];
    card(
        "program-variable",
        vec![format!("{v} = {{}}"), format!("print({v})")],
    )
}

/// The secret as an argument of a function of the program whose
/// parameter is a plain `String`.
fn argument(g: &mut Gen) -> Form {
    let with: Vec<usize> = (0..g.fns.len())
        .filter(|i| g.fns[*i].params.contains(&Ty::Str))
        .collect();
    if with.is_empty() {
        return card("print", vec!["print({})".into()]);
    }
    let f = g.fns[with[g.rng.below(with.len())]].clone();
    let at = f.params.iter().position(|p| *p == Ty::Str).unwrap_or(0);
    let args: Vec<String> = (f.params.iter().enumerate())
        .map(|(i, p)| if i == at { "{}".into() } else { g.expr(*p, 1) })
        .collect();
    let call = format!("{}({})", f.name, args.join(", "));
    let line = if f.ret.is_some() {
        format!("print({call})")
    } else {
        call
    };
    card("argument", vec![line])
}
