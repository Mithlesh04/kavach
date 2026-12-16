// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Generates small, well-typed Kavach programs that always end: a few
//! functions, each calling only those before it (no recursion), loops
//! over short known ranges, and a cost budget that keeps every run
//! short. The same seed always gives the same program.

use crate::rng::Rng;

/// The types generated values have.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ty {
    Int,
    I8,
    I32,
    U8,
    Bool,
    Float,
    Str,
    List,
}

impl Ty {
    pub fn name(self) -> &'static str {
        match self {
            Ty::Int => "Int",
            Ty::I8 => "Int8",
            Ty::I32 => "Int32",
            Ty::U8 => "UInt8",
            Ty::Bool => "Bool",
            Ty::Float => "Float",
            Ty::Str => "String",
            Ty::List => "[Int]",
        }
    }

    /// Width in bits of a whole-number type.
    pub fn bits(self) -> u32 {
        match self {
            Ty::I8 | Ty::U8 => 8,
            Ty::I32 => 32,
            _ => 64,
        }
    }
}

/// Every type, weighted: `Int` most often.
const TYPES: &[Ty] = &[
    Ty::Int,
    Ty::Int,
    Ty::Int,
    Ty::I8,
    Ty::I32,
    Ty::U8,
    Ty::Bool,
    Ty::Float,
    Ty::Float,
    Ty::Str,
    Ty::List,
];

#[derive(Clone)]
pub(crate) struct Var {
    pub name: String,
    pub ty: Ty,
    /// A `let` the body may set; parameters and loop names may not be.
    pub settable: bool,
}

#[derive(Clone)]
pub(crate) struct Fn {
    pub name: String,
    pub params: Vec<Ty>,
    pub ret: Option<Ty>,
    /// The most steps one call may take, roughly.
    pub cost: u64,
}

/// The most steps one function's body may take, calls included.
pub(crate) const MAX_COST: u64 = 3000;

pub struct Gen {
    pub(crate) rng: Rng,
    out: String,
    indent: usize,
    pub(crate) scopes: Vec<Vec<Var>>,
    pub(crate) fns: Vec<Fn>,
    names: usize,
    /// How many times the current statement runs per call: the product
    /// of the enclosing loops' rounds.
    pub(crate) mult: u64,
    /// The steps the current function takes so far.
    pub(crate) cost: u64,
    loops: usize,
    ret: Option<Ty>,
    /// Inside a lambda: no calls, whose cost would repeat per item.
    pub(crate) no_calls: bool,
    /// Inside a template's `{…}`: text is a name or a literal.
    pub(crate) in_template: usize,
    /// The function being written: its index in `fns`, `None` in `main`.
    cur_fn: Option<usize>,
    /// Every place a statement starts, for `mutate` (README).
    pub(crate) slots: Vec<Slot>,
}

/// A place a statement starts: where in the text, how deep, the names
/// in scope, and the function it is in (`None` for `main`).
pub(crate) struct Slot {
    pub at: usize,
    pub indent: usize,
    pub vars: Vec<Var>,
    pub func: Option<usize>,
}

/// The program for `seed`.
pub fn generate(seed: u64) -> String {
    generate_full(seed).out
}

/// The program for `seed`, with its slots and functions kept.
pub(crate) fn generate_full(seed: u64) -> Gen {
    let mut g = Gen::new(seed);
    g.line("use std.math");
    g.line("");
    // What `Gen::literal` hides whole numbers behind.
    for t in ["Int", "Int8", "Int32", "UInt8"] {
        let h = format!("h_{}", t.to_lowercase());
        g.line(&format!("fn {h}(x: {t}) -> {t} {{ x }}"));
    }
    g.line("");
    for _ in 0..1 + g.rng.below(5) {
        g.function();
        g.line("");
    }
    g.main();
    g
}

impl Gen {
    /// A generator with nothing written yet.
    pub(crate) fn new(seed: u64) -> Gen {
        Gen {
            rng: Rng::new(seed),
            out: String::new(),
            indent: 0,
            scopes: Vec::new(),
            fns: Vec::new(),
            names: 0,
            mult: 1,
            cost: 0,
            loops: 0,
            ret: None,
            no_calls: false,
            in_template: 0,
            cur_fn: None,
            slots: Vec::new(),
        }
    }

    pub(crate) fn source(&self) -> &str {
        &self.out
    }

    pub(crate) fn fresh(&mut self, prefix: &str) -> String {
        self.names += 1;
        format!("{prefix}{}", self.names)
    }

    pub(crate) fn pick_ty(&mut self) -> Ty {
        TYPES[self.rng.below(TYPES.len())]
    }

    fn line(&mut self, text: &str) {
        if !text.is_empty() {
            self.out.push_str(&"    ".repeat(self.indent));
        }
        self.out.push_str(text);
        self.out.push('\n');
    }

    pub(crate) fn declare(&mut self, name: &str, ty: Ty, settable: bool) {
        let scope = self.scopes.last_mut().expect("a scope");
        scope.push(Var {
            name: name.to_string(),
            ty,
            settable,
        });
    }

    /// One statement's worth of steps, as many times as it runs.
    fn step(&mut self) {
        self.cost += self.mult;
    }

    fn function(&mut self) {
        let name = format!("f{}", self.fns.len());
        let params: Vec<Ty> = (0..self.rng.below(4)).map(|_| self.pick_ty()).collect();
        let ret = (self.rng.below(5) != 0).then(|| self.pick_ty());
        let mut sig = Vec::new();
        self.scopes.push(Vec::new());
        for (i, t) in params.iter().enumerate() {
            let p = format!("p{i}");
            sig.push(format!("{p}: {}", t.name()));
            self.declare(&p, *t, false);
        }
        let arrow = ret.map_or(String::new(), |t| format!(" -> {}", t.name()));
        self.line(&format!("fn {name}({}){arrow} {{", sig.join(", ")));
        (self.cost, self.mult, self.ret) = (0, 1, ret);
        self.cur_fn = Some(self.fns.len());
        self.indent += 1;
        let n = 1 + self.rng.below(6);
        self.statements(n, 0);
        if let Some(t) = ret {
            let e = self.given(t, 0);
            self.line(&e);
        }
        self.indent -= 1;
        self.line("}");
        self.scopes.pop();
        let cost = self.cost.max(1);
        self.fns.push(Fn {
            name,
            params,
            ret,
            cost,
        });
    }

    fn main(&mut self) {
        self.line("fn main() {");
        (self.cost, self.mult, self.ret) = (0, 1, None);
        self.cur_fn = None;
        self.indent += 1;
        self.scopes.push(Vec::new());
        for i in 0..self.fns.len() {
            for _ in 0..1 + self.rng.below(2) {
                if let Some(call) = self.call_of(i, 0) {
                    let ret = self.fns[i].ret;
                    self.line(&if ret.is_some() {
                        format!("print({call})")
                    } else {
                        call
                    });
                }
            }
        }
        let n = self.rng.below(4);
        self.statements(n, 0);
        self.scopes.pop();
        self.indent -= 1;
        self.line("}");
    }

    fn statements(&mut self, n: usize, depth: usize) {
        for _ in 0..n {
            self.statement(depth);
        }
    }

    fn block(&mut self, head: &str, depth: usize, setup: impl FnOnce(&mut Self)) {
        self.line(&format!("{head} {{"));
        self.indent += 1;
        self.scopes.push(Vec::new());
        setup(self);
        let n = 1 + self.rng.below(4);
        self.statements(n, depth + 1);
        self.scopes.pop();
        self.indent -= 1;
    }

    fn statement(&mut self, depth: usize) {
        self.slots.push(Slot {
            at: self.out.len(),
            indent: self.indent,
            vars: self.scopes.iter().flatten().cloned().collect(),
            func: self.cur_fn,
        });
        self.step();
        let nested = depth < 3;
        match self.rng.below(16) {
            0..=3 => {
                let t = self.pick_ty();
                let name = self.fresh("v");
                let e = self.given(t, 0);
                self.line(&format!("let {name}: {} = {e}", t.name()));
                self.declare(&name, t, true);
            }
            4..=5 => self.set(),
            6..=7 => {
                let t = self.pick_ty();
                let e = self.expr(t, 0);
                self.line(&format!("print({e})"));
            }
            8..=9 if nested => {
                let c = self.expr(Ty::Bool, 0);
                self.block(&format!("if {c}"), depth, |_| {});
                if self.rng.coin() {
                    self.line("} else {");
                    self.indent += 1;
                    self.scopes.push(Vec::new());
                    let n = 1 + self.rng.below(3);
                    self.statements(n, depth + 1);
                    self.scopes.pop();
                    self.indent -= 1;
                }
                self.line("}");
            }
            10 if nested => self.for_loop(depth),
            11 if nested => self.while_loop(depth),
            12 if self.loops > 0 => {
                let c = self.expr(Ty::Bool, 1);
                let word = if self.rng.coin() { "break" } else { "continue" };
                self.line(&format!("if {c} {{ {word} }}"));
            }
            13 if self.ret.is_some() => {
                let t = self.ret.unwrap();
                let c = self.expr(Ty::Bool, 1);
                let e = self.given(t, 1);
                self.line(&format!("if {c} {{ return {e} }}"));
            }
            14 => self.call_statement(),
            _ => {
                let lists: Vec<String> = self.vars(Ty::List, true);
                if lists.is_empty() {
                    let e = self.expr(Ty::Int, 0);
                    self.line(&format!("print({e})"));
                } else {
                    let l = lists[self.rng.below(lists.len())].clone();
                    let e = self.expr(Ty::Int, 0);
                    self.line(&format!("{l}.push({e})"));
                }
            }
        }
    }

    /// Names of the variables of type `t` in scope; only settable ones
    /// when `settable`.
    pub(crate) fn vars(&self, t: Ty, settable: bool) -> Vec<String> {
        let all = self.scopes.iter().flatten();
        all.filter(|v| v.ty == t && (v.settable || !settable))
            .map(|v| v.name.clone())
            .collect()
    }

    /// Sets a number `let`: `v = e` or `v op= e`. Text and lists are never
    /// set from themselves, so nothing doubles in a loop.
    fn set(&mut self) {
        let t = [
            Ty::Int,
            Ty::Int,
            Ty::I8,
            Ty::I32,
            Ty::U8,
            Ty::Float,
            Ty::Bool,
        ][self.rng.below(7)];
        let vs = self.vars(t, true);
        if vs.is_empty() {
            return self.line("");
        }
        let v = vs[self.rng.below(vs.len())].clone();
        let e = self.given(t, 1);
        let op = match t {
            Ty::Bool => "=",
            Ty::Float => ["=", "+=", "-=", "*="][self.rng.below(4)],
            _ => ["=", "+=", "-=", "*=", "/=", "%=", "&=", "^="][self.rng.below(8)],
        };
        // A whole-number division by a literal 0 never compiles.
        let e = if matches!(op, "/=" | "%=") {
            self.nonzero(t, e)
        } else {
            e
        };
        self.line(&format!("{v} {op} {e}"));
    }

    fn for_loop(&mut self, depth: usize) {
        let start = self.rng.below(5) as i64 - 2;
        let rounds = self.rng.below(7) as i64;
        let (end, word) = if self.rng.coin() {
            (start + rounds, "..")
        } else {
            (start + rounds - 1, "..=")
        };
        let i = self.fresh("i");
        self.loop_body(
            rounds.max(1) as u64,
            depth,
            &format!("for {i} in {start}{word}{end}"),
            |g| g.declare(&i, Ty::Int, false),
        );
    }

    fn while_loop(&mut self, depth: usize) {
        let w = self.fresh("w");
        let rounds = 1 + self.rng.below(5);
        self.line(&format!("let {w} = 0"));
        self.loop_body(
            rounds as u64,
            depth,
            &format!("while {w} < {rounds}"),
            |g| {
                g.line(&format!("{w} += 1"));
                g.declare(&w, Ty::Int, false);
            },
        );
    }

    /// A loop of at most `rounds` rounds; its body only if the budget
    /// leaves room for it.
    fn loop_body(&mut self, rounds: u64, depth: usize, head: &str, setup: impl FnOnce(&mut Self)) {
        if self.cost + self.mult * rounds * 8 > MAX_COST {
            return self.line("");
        }
        let saved = self.mult;
        self.mult *= rounds;
        self.loops += 1;
        self.block(head, depth, setup);
        self.line("}");
        self.loops -= 1;
        self.mult = saved;
    }

    fn call_statement(&mut self) {
        let n = self.fns.len();
        if n == 0 {
            return self.line("");
        }
        let i = self.rng.below(n);
        if let Some(call) = self.call_of(i, 1) {
            let line = match self.fns[i].ret {
                Some(_) => format!("print({call})"),
                None => call,
            };
            self.line(&line);
        }
    }

    /// A call of function `i` with generated arguments, if the budget
    /// has room for it.
    pub(crate) fn call_of(&mut self, i: usize, depth: usize) -> Option<String> {
        let add = self.mult.saturating_mul(self.fns[i].cost);
        if self.cost + add > MAX_COST {
            return None;
        }
        self.cost += add;
        let params = self.fns[i].params.clone();
        let args: Vec<String> = params.iter().map(|t| self.given(*t, depth + 1)).collect();
        Some(format!("{}({})", self.fns[i].name, args.join(", ")))
    }
}
