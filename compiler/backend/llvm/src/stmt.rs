// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Statements: `let`, loops, `return`, `print` and contracts. Loops keep
//! the semantics of the Cranelift backend (`cranelift/src/loops.rs`): a
//! range's end is computed once, and `..=` stops before `+ 1` overflows.

use crate::func::FnEmit;
use crate::module::llvm_type;
use kavach_kir::{BinOp, Block, Expr, ExprKind, FastOp, Local, PrintPart, Stmt, Type, walk};
use kavach_runtime_native::heap::{CAP, LEN, LIMIT, PTR, RC};

/// Whether `b` has a loop inside, at any depth. `any_in_block` reaches
/// every block inside, so only each block's own statements are looked
/// at (looking at a branch's whole depth again for each `if` would take
/// time doubling with each arm of a `match`).
fn contains_loop(b: &Block) -> bool {
    let has_loop = |b: &Block| {
        b.stmts.iter().any(|s| {
            matches!(
                s,
                Stmt::While { .. } | Stmt::ForRange { .. } | Stmt::ForEach { .. }
            )
        })
    };
    has_loop(b)
        || walk::any_in_block(b, &mut |e| match &e.kind {
            ExprKind::If(_, t, o) | ExprKind::Fallback(t, o) => has_loop(t) || has_loop(o),
            ExprKind::Block(x) => has_loop(x),
            _ => false,
        })
}

impl FnEmit<'_> {
    pub(crate) fn stmt(&mut self, s: &Stmt) {
        // A value on its way never outlives its statement (`unwind.rs`).
        let on_way = self.in_flight.len();
        self.statement(s);
        self.in_flight.truncate(on_way);
    }

    fn statement(&mut self, s: &Stmt) {
        match s {
            // A capture a closure's function borrows: read in place.
            Stmt::Let(local, e) if self.borrowed[*local as usize] && self.is_place(e) => {
                let v = self.place(e);
                self.store_local(*local, &v);
            }
            Stmt::Let(local, e) => {
                if let Some(v) = self.expr(e) {
                    self.set_local(*local, &v);
                }
            }
            // Evaluated for its effects; a heap result is released.
            Stmt::Expr(e) => {
                if let Some(v) = self.expr(e)
                    && e.ty.is_ref()
                {
                    self.release(&v);
                }
            }
            Stmt::While { cond, body } => {
                let (test, body_label, exit) = (self.label(), self.label(), self.label());
                self.br(&test);
                self.start(&test);
                let c = self.expr(cond).expect("a condition");
                self.cond_br(&c, &body_label, &exit);
                self.start(&body_label);
                self.loops.push((test.clone(), exit.clone()));
                self.block(body);
                self.loops.pop();
                let back = self.loop_hint(body);
                self.ins(format!("br label %{test}{back}"));
                self.start(&exit);
            }
            Stmt::ForRange {
                var,
                start,
                end,
                inclusive,
                body,
            } => self.for_range(*var, start, end, *inclusive, body),
            Stmt::Return(value) => {
                let v = value.as_ref().and_then(|e| self.expr(e));
                self.ret(v);
            }
            Stmt::Break | Stmt::Continue => {
                let (next, exit) = self.loops.last().cloned().expect("inside a loop");
                self.br(if matches!(s, Stmt::Break) {
                    &exit
                } else {
                    &next
                });
                self.dead();
            }
            Stmt::Print(parts) => {
                for part in parts {
                    match part {
                        PrintPart::Text(t) => self.print_text(t),
                        PrintPart::Value(e) => self.print_value(e),
                    }
                }
                self.call_rt("kv_print_end", "void", &[], false);
            }
            Stmt::Check {
                cond,
                message,
                line,
            } => {
                let c = self.expr(cond).expect("a condition");
                let (ok, fail) = (self.label(), self.label());
                self.cond_br(&c, &ok, &fail);
                self.start(&fail);
                self.panic(message, *line);
                self.start(&ok);
            }
            Stmt::ForEach {
                var,
                index,
                list,
                body,
            } => self.for_each(*var, *index, *list, body),
            Stmt::LetResult { value, error, call } => self.let_result(*value, *error, call),
        }
    }

    fn for_range(&mut self, var: u32, start: &Expr, end: &Expr, inclusive: bool, body: &Block) {
        let ty = start.ty;
        let t = llvm_type(ty);
        let (s, e) = (
            self.expr(start).expect("a start"),
            self.expr(end).expect("an end"),
        );
        let last = self.slot(ty);
        self.ins(format!("store {t} {e}, ptr {last}"));
        self.store_local(var, &s);
        let held = self.hold_steady(body);
        let safe = self.safe_indexes(var, ty, body);
        // The checks below count in `i64`: a range of 32-bit numbers
        // (`(0..n).map(f)` of `Int32`s, spec 2.2) runs as written.
        let wide = ty == Type::I64;
        let sets = match wide {
            true => self.raw_set_targets(var, body),
            false => Vec::new(),
        };
        let pushes = if inclusive || !wide {
            Vec::new()
        } else {
            self.raw_push_targets(var, body)
        };
        if safe.is_empty() && sets.is_empty() && pushes.is_empty() {
            self.range_loop(var, &last, ty, inclusive, body);
            return self.let_go(held);
        }
        // Check once that every `list[var]` stays in range for the whole
        // loop (and that a list written by `var` is unshared, so stores
        // go in place); then run a copy of the loop without those checks.
        let cc = if inclusive { "slt" } else { "sle" };
        let mut ok = self.val(format!("icmp sge i64 {s}, 0"));
        for &list in &safe {
            let (_, len) = self.steady[list as usize].clone().expect("a steady list");
            let len = self.val(format!("load i64, ptr {len}"));
            let fits = self.val(format!("icmp {cc} i64 {e}, {len}"));
            ok = self.val(format!("and i1 {ok}, {fits}"));
        }
        let mut raw = Vec::new();
        for &list in &sets {
            let value = self.load_local(list).expect("a list");
            let rc = self.load_at(&value, RC);
            let alone = self.val(format!("icmp eq i64 {rc}, 1"));
            // Not a view of a mapped file (`cap` 0, decision 0184).
            let cap = self.load_at(&value, CAP);
            let room = self.val(format!("icmp ne i64 {cap}, 0"));
            let alone = self.val(format!("and i1 {alone}, {room}"));
            let len = self.load_at(&value, LEN);
            let fits = self.val(format!("icmp {cc} i64 {e}, {len}"));
            let both = self.val(format!("and i1 {alone}, {fits}"));
            ok = self.val(format!("and i1 {ok}, {both}"));
            let ptr = self.load_at(&value, PTR);
            raw.push((list, var, ptr));
        }
        if !pushes.is_empty() {
            // The pushes run once per round, so the loop must count up.
            let counts = self.val(format!("icmp sle i64 {s}, {e}"));
            ok = self.val(format!("and i1 {ok}, {counts}"));
            ok = self.pushes_alone(&pushes, ok);
        }
        let (fast, slow, done) = (self.label(), self.label(), self.label());
        self.cond_br(&ok, &fast, &slow);
        self.start(&fast);
        // Room for the whole loop once; then the stores need no checks,
        // and the length is written once at the end.
        let count = self.val(format!("sub i64 {e}, {s}"));
        let grown = self.reserve_pushes(&pushes, var, &s, &count);
        let before = self.unchecked.len();
        self.unchecked.extend(safe.iter().map(|&l| (l, var)));
        let before_raw = self.raw_sets.len();
        let held_raw = self.hold_raw_sets(&raw);
        self.raw_sets.extend(raw);
        self.range_loop(var, &last, ty, inclusive, body);
        self.end_pushes(grown);
        self.raw_sets.truncate(before_raw);
        self.unchecked.truncate(before);
        self.let_go(held_raw);
        self.br(&done);
        self.start(&slow);
        self.range_loop(var, &last, ty, inclusive, body);
        self.br(&done);
        self.start(&done);
        self.let_go(held);
    }

    /// The loop of `for var in …`, its first value already in `var` and
    /// its end in the slot `last`.
    fn range_loop(&mut self, var: u32, last: &str, ty: Type, inclusive: bool, body: &Block) {
        let t = llvm_type(ty);
        let (body_label, step, exit) = (self.label(), self.label(), self.label());
        let cur = self.load_local(var).expect("an integer");
        let end_value = self.val(format!("load {t}, ptr {last}"));
        let go = self.compare(BinOp::Lt, ty, &cur, &end_value, inclusive);
        self.cond_br(&go, &body_label, &exit);
        self.start(&body_label);
        self.loops.push((step.clone(), exit.clone()));
        self.block(body);
        self.loops.pop();
        self.br(&step);
        self.start(&step);
        let cur = self.load_local(var).expect("an integer");
        let end_value = self.val(format!("load {t}, ptr {last}"));
        let next = self.val(format!("add {t} {cur}, 1"));
        self.store_local(var, &next);
        let go = if inclusive {
            // `..=` up to the largest value: stop before `+ 1` overflows.
            self.val(format!("icmp ne {t} {cur}, {end_value}"))
        } else {
            self.compare(BinOp::Lt, ty, &next, &end_value, false)
        };
        let back = self.loop_hint(body);
        self.ins(format!(
            "br i1 {go}, label %{body_label}, label %{exit}{back}"
        ));
        self.start(&exit);
    }

    /// For the branch back to a loop's start: `, !llvm.loop !N` when the
    /// loop divides whole numbers, which then stays scalar
    /// (`Module::scalar_loop`).
    fn loop_hint(&mut self, body: &Block) -> String {
        let divides = |e: &Expr| match &e.kind {
            ExprKind::Binary(BinOp::Div | BinOp::Rem, ..) => e.ty.is_int(),
            ExprKind::Fast(op, ..) => matches!(
                op,
                FastOp::DivPositive | FastOp::RemPositive | FastOp::DivSmall | FastOp::RemSmall
            ),
            _ => false,
        };
        if walk::any_in_block(body, &mut { divides }) {
            format!(", !llvm.loop {}", self.m.scalar_loop())
        } else {
            String::new()
        }
    }

    /// `for var in list`, where `list` is a hidden local that holds the
    /// list and doesn't change during the loop: its buffer and length are
    /// read once. The variable borrows each item unless the body takes it
    /// away or replaces it (as in the Cranelift backend).
    fn for_each(&mut self, var: Local, index: Local, list: Local, body: &Block) {
        let ty = self.f.locals[var as usize];
        let (moves, uses) = crate::records::uses_of(body, var);
        self.borrowed[var as usize] = ty.is_ref() && moves == 0;
        // Over a flat list, the variable is a view of each item when the
        // body only reads its fields; otherwise each item is boxed.
        let width = self.flat_width(self.f.locals[list as usize]);
        if width > 0 && uses > 0 {
            self.borrowed[var as usize] = false;
        }
        // Over a list of text, the variable is the address of each item
        // when the body only asks its length; otherwise each is boxed.
        let text = self.text_list(self.f.locals[list as usize]);
        if text {
            let view = (moves == 0 && uses == 0) || self.text_view_ok(body, var);
            self.text_views[var as usize] = view;
            self.borrowed[var as usize] = view;
        }
        self.store_local(index, "0");
        let l = self.load_local(list).expect("a list");
        let view = (self.load_at(&l, PTR), self.load_at(&l, LEN));
        // A list the body grows by one push a round gets room for every
        // round once, as in `for_range`: the length is known already.
        let pushes = self.raw_push_targets(index, body);
        if pushes.is_empty() {
            return self.each_loop(var, index, list, &view, body);
        }
        let ok = self.pushes_alone(&pushes, "true".into());
        let (fast, slow, done) = (self.label(), self.label(), self.label());
        self.cond_br(&ok, &fast, &slow);
        self.start(&fast);
        let grown = self.reserve_pushes(&pushes, index, "0", &view.1);
        self.each_loop(var, index, list, &view, body);
        self.end_pushes(grown);
        self.br(&done);
        self.start(&slow);
        self.each_loop(var, index, list, &view, body);
        self.br(&done);
        self.start(&done);
    }

    /// The loop of `for var in list`, over the list's buffer and length
    /// `view`, counting rounds in `index` (0 already).
    fn each_loop(
        &mut self,
        var: Local,
        index: Local,
        list: Local,
        view: &(String, String),
        body: &Block,
    ) {
        let ty = self.f.locals[var as usize];
        let width = self.flat_width(self.f.locals[list as usize]);
        let text = self.text_list(self.f.locals[list as usize]);
        // By columns (spec 2.26): an item's fields are a stride apart, and
        // each read of a view in the body knows it (`columns.rs`).
        let stride = self.columns(self.f.locals[list as usize]).then(|| {
            let l = self.load_local(list).expect("a list");
            self.stride(&l)
        });
        if self.borrowed[var as usize] {
            self.col_local(var, stride.clone());
        }
        let (body_label, step, exit) = (self.label(), self.label(), self.label());
        let any = self.val(format!("icmp slt i64 0, {}", view.1));
        self.cond_br(&any, &body_label, &exit);
        self.start(&body_label);
        let i = self.load_local(index).expect("an index");
        let item = if text {
            if self.text_views[var as usize] {
                let width = kavach_runtime_native::text_items::WIDTH;
                self.flat_addr(&view.0, &i, width)
            } else {
                self.text_item(&view.0, &i, ty)
            }
        } else if width > 0 {
            let item = match &stride {
                Some(stride) => self.col_view(&view.0, &i, stride),
                None => {
                    let addr = self.flat_addr(&view.0, &i, width);
                    self.flat_view(&addr)
                }
            };
            if self.borrowed[var as usize] {
                item
            } else {
                self.flat_box(&item, ty, width)
            }
        } else {
            let item = self.item(view.clone(), &i, ty, 0, false);
            if ty.is_ref() && !self.borrowed[var as usize] {
                self.retain(&item);
            }
            item
        };
        match width > 0 && !text && self.borrowed[var as usize] {
            true => self.store_view(var, &item, width),
            false => self.set_local(var, &item),
        }
        self.loops.push((step.clone(), exit.clone()));
        self.block(body);
        self.loops.pop();
        self.br(&step);
        self.start(&step);
        let i = self.load_local(index).expect("an index");
        let next = self.val(format!("add i64 {i}, 1"));
        self.store_local(index, &next);
        let more = self.val(format!("icmp slt i64 {next}, {}", view.1));
        self.cond_br(&more, &body_label, &exit);
        self.start(&exit);
        self.col_local(var, None);
        // A borrowed variable holds no reference. An exit written before
        // this loop, in a loop around it, was made when the variable still
        // counted as owned, and lets go of it: it is emptied here.
        if self.borrowed[var as usize] {
            self.empty_local(var);
        }
    }

    /// The lists that the body of an innermost `for var in …` loop indexes
    /// with `var` itself (`list[var]`) and never changes: one check before
    /// the loop covers all their bounds checks.
    fn safe_indexes(&self, var: Local, ty: Type, body: &Block) -> Vec<Local> {
        if ty != Type::I64 || contains_loop(body) || walk::sets_local(body, var) {
            return Vec::new();
        }
        let mut lists = Vec::new();
        walk::any_in_block(body, &mut |e| {
            if let ExprKind::Index(base, i) = &e.kind
                && let (ExprKind::Local(l), ExprKind::Local(x)) = (&base.kind, &i.kind)
                && *x == var
                && self.steady[*l as usize].is_some()
                && !lists.contains(l)
            {
                lists.push(*l);
            }
            false
        });
        lists.retain(|&l| !walk::sets_local(body, l));
        lists
    }

    pub(crate) fn print_text(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        let (ptr, len) = self.m.text(text);
        self.call_rt(
            "kv_print_str",
            "void",
            &[("i64", ptr), ("i64", len.to_string())],
            false,
        );
    }

    pub(crate) fn print_value(&mut self, e: &Expr) {
        let Some(v) = self.expr(e) else { return };
        match e.ty {
            Type::F64 => {
                self.call_rt("kv_print_f64", "void", &[("double", v)], false);
            }
            Type::Bool => {
                let byte = self.val(format!("zext i1 {v} to i8"));
                self.call_rt("kv_print_bool", "void", &[("i8", byte)], false);
            }
            // The runtime prints it, and releases a heap value.
            Type::Char | Type::Ref(_) | Type::F32 => {
                let slot = self.pack(&v, e.ty);
                let code = Self::code(e.ty);
                let args = [("i64", slot), ("i64", code), ("i32", e.line.to_string())];
                self.call_rt("kv_print_value", "void", &args, false);
            }
            t => {
                let wide = self.widen(&v, t);
                let name = if t.is_signed() {
                    "kv_print_i64"
                } else {
                    "kv_print_u64"
                };
                self.call_rt(name, "void", &[("i64", wide)], false);
            }
        }
    }
}

mod raw;

#[cfg(test)]
mod tests {
    use super::contains_loop;
    use kavach_kir::{Block, Expr, ExprKind, Stmt, Type};

    /// Each block of a long `if` chain (a `match`) is looked at once: a
    /// loop in its last arm is found at once, as is the lack of one (it
    /// took time doubling with each arm).
    #[test]
    fn a_loop_deep_in_a_long_if_chain_is_found_at_once() {
        let at = |kind, ty| Expr { kind, ty, line: 1 };
        let chain = |last: Block| {
            (0..200).fold(last, |rest, _| Block {
                stmts: Vec::new(),
                value: Some(Box::new(at(
                    ExprKind::If(
                        Box::new(at(ExprKind::Bool(true), Type::Bool)),
                        Block::default(),
                        rest,
                    ),
                    Type::Unit,
                ))),
            })
        };
        let a_loop = Block {
            stmts: vec![Stmt::While {
                cond: at(ExprKind::Bool(false), Type::Bool),
                body: Block::default(),
            }],
            value: None,
        };
        assert!(contains_loop(&chain(a_loop)));
        assert!(!contains_loop(&chain(Block::default())));
    }
}
