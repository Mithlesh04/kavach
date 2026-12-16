// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Every pair of number types, checked against the two tables of spec 2.1
//! (decision 0268), which are read from the spec itself: each operator
//! and comparison on each pair, written or held in a variable, and each
//! value given where each type is expected, a list's items and a dict's
//! values included, with a type written and with none. What a table
//! allows must give that type and the right value in the interpreter,
//! with Cranelift and with LLVM; what it refuses must be one error with
//! its code, naming both types, and the line the error says to write must
//! compile. And a line added later never changes what an earlier one
//! prints (1.7).

#[path = "common/number_tables.rs"]
mod number_tables;

use number_tables::{CLASS, Operand, Table, code_of, errors, operands, run_everywhere, value};

const ARITHMETIC: [&str; 6] = ["+", "-", "*", "/", "%", "**"];
const COMPARE: [&str; 6] = ["==", "!=", "<", "<=", ">", ">="];

/// Checks each item of `all` on several threads; the failures, joined.
fn each<T: Sync>(all: &[T], check: impl Fn(&T) -> Result<(), String> + Sync) -> Vec<String> {
    let workers = std::thread::available_parallelism().map_or(4, |n| n.get().min(8));
    let failed = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for part in all.chunks(all.len().div_ceil(workers).max(1)) {
            let (check, failed) = (&check, &failed);
            s.spawn(move || {
                for x in part {
                    if let Err(e) = check(x) {
                        failed.lock().unwrap().push(e);
                    }
                }
            });
        }
    });
    failed.into_inner().unwrap()
}

/// What the table says of `l op r`: the type it gives, or `None`.
fn expected(t: &Table, l: &Operand, r: &Operand) -> Option<String> {
    let two = l.ty.is_some() && r.ty.is_some() && l.class == r.class && l.ty != r.ty;
    match t.cell(l.class, r.class) {
        "error" => None,
        // Two types of one class: `Int8` and `Int16`.
        _ if two => None,
        c if CLASS.contains(&c) => {
            let own = [l, r].iter().find(|o| o.class == c).and_then(|o| o.ty);
            Some(own.expect("a typed side").to_string())
        }
        c => Some(c.to_string()),
    }
}

#[test]
fn operators_take_the_pairs_of_the_table_and_no_others() {
    let table = Table::read("left");
    let all = operands();
    let pairs: Vec<(&Operand, &Operand)> = (all.iter())
        .flat_map(|l| all.iter().map(move |r| (l, r)))
        .collect();
    let mut failed = each(&pairs, |(l, r)| {
        let gives = expected(&table, l, r);
        let decimal = |o: &Operand| o.class == "Decimal";
        for op in ARITHMETIC.iter().chain(&COMPARE) {
            let power = *op == "**" && (decimal(l) || decimal(r));
            let want = match (power, &gives) {
                (true, _) => Some("operators"),
                (_, None) => Some("type-mismatch"),
                _ => None,
            };
            let line = |code: &str| {
                let sig = match (l.ty, r.ty) {
                    (Some(a), Some(b)) => format!("l: {a}, r: {b}"),
                    (Some(a), None) => format!("l: {a}"),
                    (None, Some(b)) => format!("r: {b}"),
                    _ => String::new(),
                };
                format!("fn f({sig}) {{\n    print({code})\n}}\n\nfn main() {{}}\n")
            };
            let code = format!("{} {op} {}", l.text("l", op), r.text("r", op));
            let found = errors(&line(&code));
            let at = format!("{} {op} {}", l.name(), r.name());
            match (want, &found[..]) {
                (None, []) => continue,
                (Some(c), [(_, got, _)]) if c == *got => {}
                _ => return Err(format!("{at}: wanted {want:?}, found {found:#?}")),
            }
            if power {
                continue;
            }
            let text = &found[0].2;
            for o in [l, r] {
                if !text.contains(&format!("`{}`", o.type_name())) {
                    return Err(format!("{at}: `{}` isn't named: {text}", o.type_name()));
                }
            }
            // A `Decimal` is never told to become a float beside one.
            if text.contains("Float(l)") && decimal(l) || text.contains("Float(r)") && decimal(r) {
                return Err(format!("{at}: money told to be a float: {text}"));
            }
            if let Some(fix) = code_of(text, &l.text("l", op), op) {
                let left = errors(&line(&fix));
                if !left.is_empty() {
                    return Err(format!("{at}: `{fix}`, as it says, gives {left:#?}"));
                }
            } else if !text.contains("where it is first made") {
                return Err(format!("{at}: no line to write: {text}"));
            }
        }
        Ok(())
    });
    failed.sort();
    let n = failed.len();
    failed.truncate(12);
    assert!(n == 0, "{n} pairs:\n{}", failed.join("\n"));
}

#[test]
fn allowed_pairs_give_their_type_and_value_in_every_engine() {
    let table = Table::read("left");
    let all = operands();
    // Values known while compiling, and passed in, so worked out then.
    for known in [false, true] {
        let mut parts = Vec::new();
        for (i, (l, r)) in (all.iter())
            .flat_map(|l| all.iter().map(move |r| (l, r)))
            .enumerate()
        {
            let Some(gives) = expected(&table, l, r) else {
                continue;
            };
            for (p, ops) in [(0, &ARITHMETIC[..5]), (1, &ARITHMETIC[5..])] {
                let power = p == 1;
                if power && gives.starts_with("Decimal") {
                    continue;
                }
                let op = ops[0];
                let (mut body, mut want) = (String::new(), String::new());
                for (k, op) in ops.iter().enumerate() {
                    let e = format!("{} {op} {}", l.text("l", op), r.text("r", op));
                    body += &format!("    const c{k}: {gives} = {e}\n    print(c{k})\n");
                    want += &format!("{}\n", value(&gives, l, op, r));
                }
                if !power {
                    let es: Vec<String> = (COMPARE.iter())
                        .map(|op| format!("{} {op} {}", l.text("l", op), r.text("r", op)))
                        .collect();
                    body += &format!("    print({})\n", es.join(", "));
                    let (a, b) = (l.number("l", op), r.number("r", op));
                    let cmp = [a == b, a != b, a < b, a <= b, a > b, a >= b].map(|x| x.to_string());
                    want += &format!("{}\n", cmp.join(" "));
                }
                let typed: Vec<(&str, &Operand)> = [("l", l), ("r", r)]
                    .into_iter()
                    .filter(|(_, o)| o.ty.is_some())
                    .collect();
                let name = format!("f{i}_{p}");
                if known {
                    let consts: String = (typed.iter())
                        .map(|(n, o)| {
                            format!("    const {n}: {} = {}\n", o.ty.unwrap(), o.written(n, op))
                        })
                        .collect();
                    let code = format!("fn {name}() {{\n{consts}{body}}}\n\n");
                    parts.push((code, format!("{name}()"), want));
                } else {
                    let sig: Vec<String> = (typed.iter())
                        .map(|(n, o)| format!("{n}: {}", o.ty.unwrap()))
                        .collect();
                    let args: Vec<String> = typed.iter().map(|(n, o)| o.written(n, op)).collect();
                    let code = format!("fn {name}({}) {{\n{body}}}\n\n", sig.join(", "));
                    parts.push((code, format!("{name}({})", args.join(", ")), want));
                }
            }
        }
        assert!(parts.len() > 60, "{} parts", parts.len());
        run_everywhere(&parts);
    }
}

#[test]
fn values_are_given_as_the_table_says() {
    let table = Table::read("given");
    let mut given = operands();
    given.insert(
        0,
        Operand {
            class: "1 + 1",
            ty: None,
        },
    );
    let types: Vec<Operand> = operands().into_iter().filter(|o| o.ty.is_some()).collect();
    let pairs: Vec<(&Operand, &Operand)> = (given.iter())
        .flat_map(|g| types.iter().map(move |t| (g, t)))
        .collect();
    let fits = |g: &Operand, t: &Operand| {
        // A range has a row of its own: it fits an `Int` (decision 0269).
        if g.ty != t.ty && g.ty.is_some_and(|t| t.starts_with("Int<range")) {
            return table.cell("Int<range: 1..=5>", t.class) == "yes";
        }
        let two = g.ty.is_some() && g.class == t.class && g.ty != t.ty;
        table.cell(g.class, t.class) == "yes" && !two
    };
    let program = |g: &Operand, t: &Operand, i: usize| {
        let (e, t) = (g.text("r", "+"), t.ty.unwrap());
        let x = g.ty.map_or(String::new(), |t| format!("r: {t}"));
        let call = g.ty.map_or("", |_| "r");
        format!(
            "type R{i} {{\n    v: {t}\n}}\n\nfn take{i}(v: {t}) -> {t} {{ v }}\n\nfn give{i}({x}) -> {t} {{\n    {e}\n}}\n\nfn f{i}({x}) {{\n    const a: {t} = {e}\n    let b: {t} = 0\n    b = {e}\n    const c = take{i}({e})\n    const d = R{i}(v: {e})\n    const xs: [{t}] = [{e}]\n    const m: {{String: {t}}} = {{\"k\": {e}}}\n    print(a, b, c, d, xs, m, give{i}({call}))\n}}\n\n"
        )
    };
    let mut failed = each(&pairs, |(g, t)| {
        let found = errors(&format!("{}fn main() {{}}\n", program(g, t, 0)));
        let at = format!("{} where a {} goes", g.name(), t.name());
        if fits(g, t) {
            return match found.is_empty() {
                true => Ok(()),
                false => Err(format!("{at}: {found:#?}")),
            };
        }
        // The result, the `const`, the assignment, the argument, the
        // field, the list item and the dict value: one error each.
        let wrong = found.iter().any(|(_, code, _)| *code != "type-mismatch");
        let lines: std::collections::BTreeSet<usize> = found.iter().map(|f| f.0).collect();
        match found.len() == 7 && lines.len() == 7 && !wrong {
            true => Ok(()),
            false => Err(format!("{at}: wanted 7 errors, found {found:#?}")),
        }
    });
    failed.sort();
    let n = failed.len();
    failed.truncate(12);
    assert!(n == 0, "{n} pairs:\n{}", failed.join("\n"));
    let mut parts = Vec::new();
    for (i, (g, t)) in pairs.iter().enumerate().filter(|(_, (g, t))| fits(g, t)) {
        let arg = g.ty.map_or(String::new(), |_| g.written("r", "+"));
        let v = t.shown(g.number("r", "+"));
        let want = format!("{v} {v} {v} R{i}(v: {v}) [{v}] {{\"k\": {v}}} {v}\n");
        parts.push((program(g, t, i), format!("f{i}({arg})"), want));
    }
    assert!(parts.len() > 40, "{} parts", parts.len());
    run_everywhere(&parts);
}

/// `[l, r]` and `{"a": l, "b": r}` with no type written (spec 2.2): the
/// first value says the type. The pairs are the table's, but for a whole
/// number with a float, which stay two types there.
#[test]
fn a_literal_with_no_type_holds_one_number_type() {
    let table = Table::read("left");
    let all = operands();
    let pairs: Vec<(&Operand, &Operand)> = (all.iter())
        .flat_map(|l| all.iter().map(move |r| (l, r)))
        .collect();
    let float = |o: &Operand| o.class == "2.5" || o.class.starts_with("Float");
    let gives = |l: &Operand, r: &Operand| {
        let mixed = l.class == "2" && float(r) || r.class == "2" && float(l);
        expected(&table, l, r).filter(|_| !mixed)
    };
    let program = |l: &Operand, r: &Operand, i: usize| {
        let typed = |o: &Operand, n: &str| o.ty.map(|t| format!("{n}: {t}"));
        let sig: Vec<String> = [typed(l, "l"), typed(r, "r")]
            .into_iter()
            .flatten()
            .collect();
        let (a, b) = (l.text("l", "+"), r.text("r", "+"));
        let sig = sig.join(", ");
        format!(
            "fn f{i}({sig}) {{\n    print([{a}, {b}])\n    print({{\"a\": {a}, \"b\": {b}}})\n}}\n\n"
        )
    };
    let mut failed = each(&pairs, |(l, r)| {
        let found = errors(&format!("{}fn main() {{}}\n", program(l, r, 0)));
        let at = format!("[{}, {}]", l.name(), r.name());
        let right = match gives(l, r) {
            Some(_) => found.is_empty(),
            None => {
                let lines: Vec<usize> = found.iter().map(|f| f.0).collect();
                lines == [2, 3] && found.iter().all(|f| f.1 == "type-mismatch")
            }
        };
        // A whole number with a float: the message says to write its point.
        let point = gives(l, r).is_some() || l.ty.is_some() || r.class != "2.5" || l.class != "2";
        match right && (point || found.iter().all(|f| f.2.contains("as `1.0`"))) {
            true => Ok(()),
            false => Err(format!("{at}: {found:#?}")),
        }
    });
    failed.sort();
    let n = failed.len();
    failed.truncate(12);
    assert!(n == 0, "{n} pairs:\n{}", failed.join("\n"));
    let mut parts = Vec::new();
    for (i, (l, r)) in pairs.iter().enumerate() {
        let Some(gives) = gives(l, r) else { continue };
        let shown = |v: f64| match gives.starts_with("Float") {
            true => format!("{v:?}"),
            false => format!("{v}"),
        };
        let (a, b) = (shown(l.number("l", "+")), shown(r.number("r", "+")));
        let args: Vec<String> = ([("l", l), ("r", r)].iter())
            .filter(|(_, o)| o.ty.is_some())
            .map(|(n, o)| o.written(n, "+"))
            .collect();
        let want = format!("[{a}, {b}]\n{{\"a\": {a}, \"b\": {b}}}\n");
        parts.push((program(l, r, i), format!("f{i}({})", args.join(", ")), want));
    }
    run_everywhere(&parts);
}

/// Ways a name gets a written number `N`: the lines before its use and
/// after it, and how it is read. Each is a place a later line could once
/// decide the number's type from.
const WAYS: [(&str, &str, &str); 11] = [
    ("let v = N", "", "v"),
    ("const v = N", "", "v"),
    ("for v in [N] {", "}", "v"),
    ("for (_, v) in {\"k\": N} {", "}", "v"),
    ("if let v = [N].first() {", "}", "v"),
    ("match N {\n    v => {", "}\n    }", "v"),
    ("const _ = [N].map(v => {", "0\n    })", "v"),
    ("let vs = []\n    vs.push(N)", "", "vs[0]"),
    ("let vs = none\n    vs = N", "", "(vs ?? N)"),
    ("let vs = {:}\n    vs[\"k\"] = N", "", "(vs[\"k\"] ?? N)"),
    ("const f = n => n * 1", "", "f(N)"),
];

#[test]
fn a_line_added_later_never_changes_an_earlier_result() {
    let types: Vec<Operand> = operands().into_iter().filter(|o| o.ty.is_some()).collect();
    let mut cases = Vec::new();
    for way in WAYS {
        for number in ["0.1", "-0.5", "7", "-2"] {
            for t in &types {
                cases.push((way, number, t));
            }
        }
    }
    let count = std::sync::Mutex::new((0, 0));
    let failed = each(&cases, |((head, end, v), number, t)| {
        let fill = |s: &str| s.replace('N', number);
        let (v, ty) = (fill(v), t.ty.unwrap());
        let program = |later: &str| {
            format!(
                "fn main() {{\n    {}\n    print({v} + {number}, {v} / 2, {v})\n{later}    {}\n}}\n",
                fill(head),
                fill(end)
            )
        };
        let before = number_tables::interpret(&program(""));
        let mut laters = vec![
            format!("print(w * {v})"),
            format!("print({v} < w)"),
            format!("const u: [{ty}] = [{v}]\n    print(u)"),
        ];
        if v.starts_with("vs[0]") {
            laters.push("vs.push(w)".to_string());
        }
        if v.starts_with("f(") {
            laters.push("print(f(w))".to_string());
        }
        for later in laters {
            let src = program(&format!(
                "    const w: {ty} = {}\n    print(w)\n    {later}\n",
                t.written("r", "+")
            ));
            if !errors(&src).is_empty() {
                count.lock().unwrap().1 += 1;
                continue;
            }
            let after = number_tables::interpret(&src);
            if !after.starts_with(&before) {
                return Err(format!("{src}\n{before}\nthen\n{after}"));
            }
            count.lock().unwrap().0 += 1;
        }
        Ok(())
    });
    assert!(
        failed.is_empty(),
        "{}: {}",
        failed.len(),
        failed[..failed.len().min(6)].join("\n")
    );
    let (same, refused) = *count.lock().unwrap();
    assert!(
        same > 100 && refused > 1000,
        "{same} the same, {refused} refused"
    );
}
