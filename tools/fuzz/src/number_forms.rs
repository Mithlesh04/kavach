// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The forms of the number mistakes (spec 1.7, 2.1, decision 0268): a
//! whole number that isn't written alone beside a float or given as one,
//! a `Decimal` beside a float, a `let` whose number type a later line
//! would have to decide, and a number a float can't hold.

use crate::forms::{fixed, form, swap};
use crate::mutate::Form;
use crate::program::{Gen, Ty};

const MISMATCH: &str = "type-mismatch";

/// `{a} op {b}`, either way round, printed.
fn beside(g: &mut Gen, other: &str) -> String {
    const OPS: [&str; 12] = [
        "+", "-", "*", "/", "%", "**", "==", "!=", "<", "<=", ">", ">=",
    ];
    let op = OPS[g.rng.below(OPS.len())];
    match g.rng.coin() {
        true => format!("print({{}} {op} {other})"),
        false => format!("print({other} {op} {{}})"),
    }
}

pub(crate) fn number(g: &mut Gen) -> Form {
    let t = [Ty::Int, Ty::I8, Ty::I32, Ty::U8][g.rng.below(4)];
    let n = fixed(g, t);
    let f = g.leaf(Ty::Float);
    match g.rng.below(10) {
        // A whole number held in a variable, or a call's result.
        0 => {
            let line = beside(g, &f);
            swap(
                "whole-beside-float",
                MISMATCH,
                &[&line],
                &n,
                &format!("Float({n})"),
            )
        }
        1 => {
            let line = beside(g, &f);
            let word = if g.rng.coin() { "let" } else { "const" };
            let lines = [
                &format!("{word} m_n{{}} = 7"),
                &line.replace("{}", "m_n")[..],
            ];
            swap("untyped-beside-float", MISMATCH, &lines, "", ": Float")
        }
        2 => {
            let lines = ["const m_f: Float = {}", "print(m_f)"];
            swap("whole-given", MISMATCH, &lines, &n, &format!("Float({n})"))
        }
        3 => {
            let lines = ["let m_f = 1.5", "m_f += {}", "print(m_f)"];
            swap("whole-added", MISMATCH, &lines, &n, &format!("Float({n})"))
        }
        // What arithmetic on whole numbers gives.
        4 => {
            let line = beside(g, &f);
            let (bad, good) = match g.rng.below(3) {
                0 => ("(7 / 2)".to_string(), "(7 / 2.0)".to_string()),
                1 => ("(1 + 2)".to_string(), "Float(1 + 2)".to_string()),
                _ => (format!("({n} / 3)"), format!("(Float({n}) / 3)")),
            };
            swap("division-beside-float", MISMATCH, &[&line], &bad, &good)
        }
        // Money beside a float, or given as one. `**` takes no `Decimal`.
        5 => {
            let line = beside(g, "m_d").replace(" ** ", " * ");
            let lines = ["const m_d: Decimal = 2.50", &line[..]];
            let x = fixed(g, Ty::Float);
            let bad = match g.rng.coin() {
                true => format!("m_float({x})"),
                false => "m_float(0.1)".to_string(),
            };
            swap("decimal-beside-float", MISMATCH, &lines, &bad, "0.1")
        }
        6 => {
            let (bad, good) = match g.rng.coin() {
                true => ("const m_f: Float = m_d", "const m_f: Float = Float(m_d)"),
                false => (
                    "const m_f: Decimal = m_float(0.1)",
                    "const m_f: Decimal = 0.1",
                ),
            };
            let lines = |x: &str| {
                let d = "const m_d: Decimal = 2.50".to_string();
                vec![d, x.to_string(), "print(m_d, m_f)".to_string()]
            };
            form("decimal-given", MISMATCH, lines(bad), lines(good))
        }
        // A later line would decide what an earlier one holds.
        7 => {
            let number = ["0", "0.1", "-3"][g.rng.below(3)];
            let first = format!("let m_t{{}} = {number}");
            let lines = [
                &first,
                "const m_d: Decimal = 2.50",
                "print(m_t)",
                "print(m_d * m_t)",
            ];
            swap("untyped-beside-decimal", MISMATCH, &lines, "", ": Decimal")
        }
        8 => {
            let lines = ["const m_f: Float = {}", "print(m_f)"];
            swap(
                "inexact",
                MISMATCH,
                &lines,
                "9007199254740993",
                "9007199254740992",
            )
        }
        _ => match g.rng.coin() {
            true => swap("mixed-list", MISMATCH, &["print([{}, 2.5])"], "1", "1.0"),
            false => {
                let line = format!("print(m_same({{}}, {f}))");
                swap("type-parameter", MISMATCH, &[&line], "2", "2.0")
            }
        },
    }
}

/// The declarations the forms use.
pub(crate) const NUMBER: &str = "
fn m_float(x: Float) -> Float { x }

fn m_same<T: Number>(a: T, b: T) -> Bool { a == b }
";
