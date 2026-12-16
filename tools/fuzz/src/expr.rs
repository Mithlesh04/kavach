// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Expressions of a given type: literals near the edges of their type,
//! the operators and conversions that may overflow or panic, calls,
//! `if` and `match` values, text templates, lists and lambdas. Every
//! operator is put in parentheses, so precedence never decides.

use crate::program::{Gen, Ty};

/// How deep an expression nests.
const DEEP: usize = 3;

const INTS: &[&str] = &[
    "0",
    "1",
    "(-1)",
    "2",
    "3",
    "7",
    "(-13)",
    "100",
    "255",
    "(-256)",
    "65536",
    "2147483647",
    "(-2147483648)",
    "4294967296",
    "9223372036854775807",
    "(-9223372036854775807)",
    "(-9223372036854775808)",
];
const I8S: &[&str] = &["0", "1", "(-1)", "2", "(-7)", "100", "127", "(-128)"];
const I32S: &[&str] = &[
    "0",
    "1",
    "(-1)",
    "46341",
    "(-46341)",
    "65536",
    "2147483647",
    "(-2147483648)",
];
const U8S: &[&str] = &["0", "1", "2", "16", "127", "128", "200", "255"];
const FLOATS: &[&str] = &[
    "0.0",
    "(-0.0)",
    "1.5",
    "(-2.25)",
    "0.1",
    "0.3",
    "2.0",
    "1e300",
    "(-1e-300)",
    "3.0e10",
    "123456.789",
    "1e21",
    "1e-7",
    "9007199254740993.0",
    "0.5",
];
/// Whole numbers written alone, which a `Float` holds exactly: each fits
/// where one goes and beside one (spec 2.1).
const WHOLES: &[&str] = &[
    "0",
    "1",
    "(-1)",
    "2",
    "3",
    "(-7)",
    "1_000",
    "16777217",
    "9007199254740992",
    "(-9223372036854775808)",
    "1180591620717411303424",
];
const STRS: &[&str] = &[
    "\"\"",
    "\"a\"",
    "\"xy\"",
    "\"Hello, World\"",
    "\"é\"",
    "\"日本\"",
    "\"a b\"",
];

impl Gen {
    /// An expression of type `t`, `depth` levels down.
    pub(crate) fn expr(&mut self, t: Ty, depth: usize) -> String {
        if depth >= DEEP || self.rng.below(4) == 0 {
            return self.leaf(t);
        }
        let d = depth + 1;
        let choice = self.rng.below(12);
        if choice == 0
            && let Some(call) = self.call_returning(t, d)
        {
            return call;
        }
        if choice == 1 && t != Ty::Bool {
            let (c, a, b) = (self.expr(Ty::Bool, d), self.expr(t, d), self.expr(t, d));
            return format!("(if {c} {{ {a} }} else {{ {b} }})");
        }
        if choice == 2 && t != Ty::Bool {
            return self.match_value(t, d);
        }
        match t {
            Ty::Int | Ty::I8 | Ty::I32 | Ty::U8 => self.whole(t, d),
            Ty::Bool => self.boolean(d),
            Ty::Float => self.float(d),
            Ty::Str => self.text(d),
            Ty::List => self.list(d),
        }
    }

    /// A variable or a literal of type `t`.
    pub(crate) fn leaf(&mut self, t: Ty) -> String {
        let vs = self.vars(t, false);
        if !vs.is_empty() && self.rng.below(10) < 7 {
            return vs[self.rng.below(vs.len())].clone();
        }
        self.literal(t)
    }

    /// A literal; a whole number, three times in four, passed through a
    /// function that gives it back, so the compiler doesn't know it and
    /// the arithmetic around it happens while the program runs (spec 1.8).
    pub(crate) fn literal(&mut self, t: Ty) -> String {
        let lit = self.plain_literal(t);
        match t {
            Ty::Int | Ty::I8 | Ty::I32 | Ty::U8 if self.rng.below(4) != 0 => {
                format!("h_{}({lit})", t.name().to_lowercase())
            }
            _ => lit,
        }
    }

    fn plain_literal(&mut self, t: Ty) -> String {
        let pick = |g: &mut Gen, xs: &[&str]| xs[g.rng.below(xs.len())].to_string();
        match t {
            // Arithmetic on literals alone is worked out exactly, as a
            // `BigInt` when it doesn't fit (spec 2.1): only small ones
            // are left bare.
            Ty::Int if self.rng.coin() => format!("Int({})", pick(self, INTS)),
            Ty::Int => match self.rng.below(2001) as i64 - 1000 {
                n if n.abs() >= 10 => format!("Int({n})"),
                n if n < 0 => format!("({n})"),
                n => n.to_string(),
            },
            Ty::I8 => format!("Int8({})", pick(self, I8S)),
            Ty::I32 => format!("Int32({})", pick(self, I32S)),
            Ty::U8 => format!("UInt8({})", pick(self, U8S)),
            Ty::Bool => pick(self, &["true", "false"]),
            Ty::Float => pick(self, FLOATS),
            Ty::Str => pick(self, STRS),
            Ty::List => {
                let n = 1 + self.rng.below(4);
                let items: Vec<String> = (0..n).map(|_| self.literal(Ty::Int)).collect();
                format!("[{}]", items.join(", "))
            }
        }
    }

    /// `e`, unless it is a literal 0: a whole-number division by a
    /// known 0 is a compile error (spec 1.8), so it becomes a 1.
    pub(crate) fn nonzero(&mut self, t: Ty, e: String) -> String {
        let zero = e == "0" || e == format!("{}(0)", t.name());
        if zero { self.literal_one(t) } else { e }
    }

    fn literal_one(&self, t: Ty) -> String {
        if t == Ty::Int {
            "1".into()
        } else {
            format!("{}(1)", t.name())
        }
    }

    fn call_returning(&mut self, t: Ty, d: usize) -> Option<String> {
        if self.no_calls {
            return None;
        }
        let fit: Vec<usize> = (0..self.fns.len())
            .filter(|i| self.fns[*i].ret == Some(t))
            .collect();
        if fit.is_empty() {
            return None;
        }
        let i = fit[self.rng.below(fit.len())];
        self.call_of(i, d)
    }

    /// `match` on a whole number, giving a `t` from each arm.
    fn match_value(&mut self, t: Ty, d: usize) -> String {
        let s = self.expr(Ty::Int, d);
        let lo = self.rng.below(5) as i64 - 2;
        let hi = lo + self.rng.below(4) as i64;
        let (a, b, c) = (self.expr(t, d), self.expr(t, d), self.expr(t, d));
        let lo_hi = if hi > lo + 1 {
            format!("{}..={}", lo + 1, hi)
        } else {
            format!("{}", lo + 50)
        };
        format!("(match {s} {{ {lo} => {a}, {lo_hi} => {b}, _ => {c} }})")
    }

    fn whole(&mut self, t: Ty, d: usize) -> String {
        let signed = t != Ty::U8;
        match self.rng.below(12) {
            0..=3 => {
                let op = ["+", "-", "*", "/", "%", "&", "|", "^"][self.rng.below(8)];
                let a = self.expr(t, d);
                let b = self.expr(t, d);
                let b = if matches!(op, "/" | "%") {
                    self.nonzero(t, b)
                } else {
                    b
                };
                format!("({a} {op} {b})")
            }
            4 => {
                let a = self.expr(t, d);
                let op = if self.rng.coin() { "<<" } else { ">>" };
                let n = if self.rng.coin() {
                    self.rng.below(t.bits() as usize).to_string()
                } else {
                    let mask = [7, 31, 63][self.rng.below(3)];
                    format!("({} & {mask})", self.expr(Ty::Int, d))
                };
                format!("({a} {op} {n})")
            }
            5 if signed => format!("(-{})", self.expr(t, d)),
            5 => format!("(~{})", self.expr(t, d)),
            6 => {
                let a = self.expr(t, d);
                let m = [
                    "min",
                    "max",
                    "wrapping_add",
                    "wrapping_sub",
                    "wrapping_mul",
                    "abs",
                ];
                let m = m[self.rng.below(if signed { 6 } else { 5 })];
                if m == "abs" {
                    format!("{a}.abs()")
                } else {
                    format!("{a}.{m}({})", self.expr(t, d))
                }
            }
            7 => {
                let from = [Ty::Int, Ty::I8, Ty::I32, Ty::U8, Ty::Float][self.rng.below(5)];
                let from = if from == Ty::Float && t != Ty::Int {
                    Ty::Int
                } else {
                    from
                };
                format!("{}({})", t.name(), self.expr(from, d))
            }
            8 => {
                let k = self.rng.below(5).to_string();
                let k = if t == Ty::Int {
                    k
                } else {
                    format!("{}({k})", t.name())
                };
                format!("({} ** {k})", self.expr(t, d))
            }
            9 if t == Ty::Int => {
                let xs = self.expr(Ty::List, d);
                match self.rng.below(4) {
                    0 => format!("{xs}.len()"),
                    1 => format!("{xs}.sum(x => x)"),
                    2 => format!("{}.len()", self.expr(Ty::Str, d)),
                    // `& 7`: never negative, as a known negative index is an error.
                    _ => format!("{xs}[({} & 7)]", self.expr(Ty::Int, d)),
                }
            }
            _ => self.leaf(t),
        }
    }

    fn boolean(&mut self, d: usize) -> String {
        match self.rng.below(8) {
            0..=2 => {
                let t = [Ty::Int, Ty::I8, Ty::U8, Ty::Float, Ty::Str, Ty::List][self.rng.below(6)];
                let op = ["==", "!=", "<", "<=", ">", ">="];
                let (mut a, mut b) = (self.expr(t, d), self.expr(t, d));
                if t == Ty::Float && self.rng.below(3) == 0 {
                    let n = self.whole_float();
                    *if self.rng.coin() { &mut a } else { &mut b } = n;
                }
                let o = op[self.rng.below(6)];
                if self.rng.below(4) == 0 && t != Ty::List {
                    let c = self.expr(t, d);
                    // `a < b > (c)` reads as a generic call (an open
                    // question in spec 1): never `<` then `>`.
                    let o2 = match op[self.rng.below(6)] {
                        ">" if o == "<" => ">=",
                        o2 => o2,
                    };
                    format!("({a} {o} {b} {o2} {c})")
                } else {
                    format!("({a} {o} {b})")
                }
            }
            3 => format!(
                "({} and {})",
                self.expr(Ty::Bool, d),
                self.expr(Ty::Bool, d)
            ),
            4 => format!("({} or {})", self.expr(Ty::Bool, d), self.expr(Ty::Bool, d)),
            5 => format!("(not {})", self.expr(Ty::Bool, d)),
            6 => format!(
                "{}.contains({})",
                self.expr(Ty::List, d),
                self.expr(Ty::Int, d)
            ),
            _ => self.leaf(Ty::Bool),
        }
    }

    /// A whole number written alone, where a `Float` goes.
    fn whole_float(&mut self) -> String {
        WHOLES[self.rng.below(WHOLES.len())].to_string()
    }

    /// An expression given where a `t` is expected: for a `Float`, now and
    /// then a whole number written alone (spec 2.1).
    pub(crate) fn given(&mut self, t: Ty, depth: usize) -> String {
        match t == Ty::Float && self.rng.below(5) == 0 {
            true => self.whole_float(),
            false => self.expr(t, depth),
        }
    }

    fn float(&mut self, d: usize) -> String {
        match self.rng.below(9) {
            7..=8 => {
                let op = ["+", "-", "*", "/", "%"][self.rng.below(5)];
                let (f, n) = (self.expr(Ty::Float, d), self.whole_float());
                match self.rng.coin() {
                    true => format!("({f} {op} {n})"),
                    false => format!("({n} {op} {f})"),
                }
            }
            0..=2 => {
                let op = ["+", "-", "*", "/"][self.rng.below(4)];
                format!(
                    "({} {op} {})",
                    self.expr(Ty::Float, d),
                    self.expr(Ty::Float, d)
                )
            }
            3 => format!("(-{})", self.expr(Ty::Float, d)),
            4 => {
                let from = [Ty::Int, Ty::I8, Ty::I32, Ty::U8][self.rng.below(4)];
                format!("Float({})", self.expr(from, d))
            }
            5 => {
                let f = ["math.sqrt", "math.floor", "math.ceil"][self.rng.below(3)];
                format!("{f}({})", self.expr(Ty::Float, d))
            }
            _ => format!("{}.abs()", self.expr(Ty::Float, d)),
        }
    }

    fn text(&mut self, d: usize) -> String {
        if self.in_template > 0 {
            return self.leaf(Ty::Str);
        }
        match self.rng.below(4) {
            0 | 1 => {
                self.in_template += 1;
                let mut s = String::from("`");
                for _ in 0..1 + self.rng.below(3) {
                    s.push_str(["", "n=", " ", "/"][self.rng.below(4)]);
                    let t = self.pick_ty();
                    s.push('{');
                    s.push_str(&self.expr(t, d));
                    s.push('}');
                }
                self.in_template -= 1;
                s + "`"
            }
            2 => format!("({} + {})", self.expr(Ty::Str, d), self.expr(Ty::Str, d)),
            _ => format!("{}.upper()", self.expr(Ty::Str, d)),
        }
    }

    fn list(&mut self, d: usize) -> String {
        self.cost += self.mult * 4;
        match self.rng.below(7) {
            0 => {
                let n = 1 + self.rng.below(4);
                let items: Vec<String> = (0..n).map(|_| self.expr(Ty::Int, d)).collect();
                format!("[{}]", items.join(", "))
            }
            1 => format!("({} + {})", self.expr(Ty::List, d), self.expr(Ty::List, d)),
            2 => self.lambda(d, "map", Ty::Int),
            3 => self.lambda(d, "filter", Ty::Bool),
            4 => format!("{}[1:]", self.expr(Ty::List, d)),
            5 => format!("{}[::-1]", self.expr(Ty::List, d)),
            _ => format!("{}.sort()", self.expr(Ty::List, d)),
        }
    }

    /// `xs.map(x => …)` or `xs.filter(x => …)`: a lambda that may read
    /// the names around it, and calls no function.
    fn lambda(&mut self, d: usize, method: &str, body: Ty) -> String {
        let xs = self.expr(Ty::List, d);
        let x = self.fresh("x");
        self.scopes.push(Vec::new());
        self.declare(&x, Ty::Int, false);
        let calls = std::mem::replace(&mut self.no_calls, true);
        let e = self.expr(body, d);
        self.no_calls = calls;
        self.scopes.pop();
        format!("{xs}.{method}({x} => {e})")
    }
}
