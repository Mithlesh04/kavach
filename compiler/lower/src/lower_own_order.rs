// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A program's own type with `Comparable` has the order of its `compare`
//! (spec 1.8, 2.16): `sort`, `min` and `max` of a list of them, and the
//! keys of `sort_by`, `min_by` and `max_by`. The runtime's sorts know
//! only built-in values, so this is a merge sort in KIR of the items'
//! positions, calling `compare`, stable and sure to end whatever
//! `compare` gives. The interpreter does the same
//! (`interp/src/own_order.rs`).

use crate::lower::{Lowered, Lowerer, Owner};
use kavach_kir::RtOp;
use kavach_kir::ir::{self, BinOp, Block, ExprKind as K, FuncId, Local, Stmt, Type};

fn at(kind: K, ty: Type, line: u32) -> ir::Expr {
    ir::Expr { kind, ty, line }
}

fn int(n: i128, line: u32) -> ir::Expr {
    at(K::Int(n), Type::I64, line)
}

fn local(l: Local, ty: Type, line: u32) -> ir::Expr {
    at(K::Local(l), ty, line)
}

fn bin(op: BinOp, a: ir::Expr, b: ir::Expr, ty: Type) -> ir::Expr {
    let line = a.line;
    at(K::Binary(op, Box::new(a), Box::new(b)), ty, line)
}

fn set(l: Local, e: ir::Expr) -> Stmt {
    let line = e.line;
    Stmt::Expr(at(K::Assign(l, Box::new(e)), Type::Unit, line))
}

fn block(stmts: Vec<Stmt>) -> Block {
    Block { stmts, value: None }
}

/// `if cond { then } else { other }`, as a statement.
fn when(cond: ir::Expr, then: Vec<Stmt>, other: Vec<Stmt>) -> Stmt {
    let line = cond.line;
    Stmt::Expr(at(
        K::If(Box::new(cond), block(then), block(other)),
        Type::Unit,
        line,
    ))
}

/// The locals and types the order works on.
struct Order {
    keys: Local,
    keys_ty: Type,
    key: Type,
    cmp: FuncId,
    line: u32,
}

impl Order {
    /// `keys[i]`.
    fn key_at(&self, i: ir::Expr) -> ir::Expr {
        let keys = local(self.keys, self.keys_ty, self.line);
        at(K::Index(Box::new(keys), Box::new(i)), self.key, self.line)
    }

    /// `keys[a].compare(keys[b]) <op> 0`.
    fn compared(&self, op: BinOp, a: ir::Expr, b: ir::Expr) -> ir::Expr {
        let (a, b) = (self.key_at(a), self.key_at(b));
        let call = at(K::Call(self.cmp, vec![a, b]), Type::I64, self.line);
        bin(op, call, int(0, self.line), Type::Bool)
    }
}

impl<'a> Lowerer<'a> {
    /// The `compare` of values of type `t`, when it is a program's own
    /// type with `Comparable`; for a generic type, the one made for `t`'s
    /// type arguments. A type with a `compare` never falls back to the
    /// runtime's sort, which would order its values by their fields:
    /// when its `compare` can't be made, that is an error.
    pub(crate) fn own_compare(&mut self, t: Type, line: u32) -> Lowered<Option<FuncId>> {
        self.own_method(t, "compare", line)
    }

    /// As `own_compare`, for operator method `name`.
    pub(crate) fn own_method(&mut self, t: Type, name: &str, line: u32) -> Lowered<Option<FuncId>> {
        let Some(def) = self.shapes.def_of(t) else {
            return Ok(None);
        };
        let key = (def, name.to_string());
        if let Some(&f) = (self.method_ids).get(&(Owner::Adt(def), key.1.clone())) {
            return Ok(Some(f));
        }
        if !self.generic_methods.contains_key(&key) {
            return Ok(None);
        }
        match self.generic_method_for(def, t, name, self.ordered_limits(t)) {
            Some(f) => Ok(Some(f)),
            None => Err(crate::Unsupported {
                feature: format!("ordering this generic type by its `{name}`"),
                line,
            }),
        }
    }

    /// `items` ordered by `keys`, two locals of the same length, keys
    /// compared with `cmp`: a sorted copy for `ListSortBy`, the first
    /// item of the smallest or largest key for `ListMinBy` and
    /// `ListMaxBy`, as an optional.
    pub(crate) fn own_order(
        &mut self,
        op: RtOp,
        items: Local,
        keys: Local,
        cmp: FuncId,
        ty: Type,
        line: u32,
    ) -> ir::Expr {
        let (items_ty, keys_ty) = (self.locals[items as usize], self.locals[keys as usize]);
        let item = self.item_of(items_ty);
        let key = self.item_of(keys_ty);
        let o = Order {
            keys,
            keys_ty,
            key,
            cmp,
            line,
        };
        let n = self.new_local(Type::I64);
        let len = at(
            K::Rt(RtOp::ListLen, vec![local(keys, keys_ty, line)]),
            Type::I64,
            line,
        );
        let mut stmts = vec![Stmt::Let(n, len)];
        let pick = |at_pos: ir::Expr| {
            let items = local(items, items_ty, line);
            at(K::Index(Box::new(items), Box::new(at_pos)), item, line)
        };
        let value = if op == RtOp::ListSortBy {
            let order = self.positions(&o, n, &mut stmts);
            let ints = self.list_type(Type::I64);
            let (out, k) = (self.new_local(ty), self.new_local(Type::I64));
            let pos = at(
                K::Index(
                    Box::new(local(order, ints, line)),
                    Box::new(local(k, Type::I64, line)),
                ),
                Type::I64,
                line,
            );
            let next = pick(pos);
            let pushed = at(
                K::Rt(RtOp::ListPush, vec![local(out, ty, line), next]),
                ty,
                line,
            );
            stmts.push(Stmt::Let(out, at(K::List(Vec::new()), ty, line)));
            stmts.push(Stmt::Let(k, int(0, line)));
            stmts.push(Stmt::While {
                cond: bin(
                    BinOp::Lt,
                    local(k, Type::I64, line),
                    local(n, Type::I64, line),
                    Type::Bool,
                ),
                body: block(vec![
                    set(out, pushed),
                    set(
                        k,
                        bin(
                            BinOp::Add,
                            local(k, Type::I64, line),
                            int(1, line),
                            Type::I64,
                        ),
                    ),
                ]),
            });
            local(out, ty, line)
        } else {
            let (best, k) = (self.new_local(Type::I64), self.new_local(Type::I64));
            let way = if op == RtOp::ListMaxBy {
                BinOp::Gt
            } else {
                BinOp::Lt
            };
            let better = o.compared(way, local(k, Type::I64, line), local(best, Type::I64, line));
            stmts.push(Stmt::Let(best, int(0, line)));
            stmts.push(Stmt::Let(k, int(1, line)));
            stmts.push(Stmt::While {
                cond: bin(
                    BinOp::Lt,
                    local(k, Type::I64, line),
                    local(n, Type::I64, line),
                    Type::Bool,
                ),
                body: block(vec![
                    when(
                        better,
                        vec![set(best, local(k, Type::I64, line))],
                        Vec::new(),
                    ),
                    set(
                        k,
                        bin(
                            BinOp::Add,
                            local(k, Type::I64, line),
                            int(1, line),
                            Type::I64,
                        ),
                    ),
                ]),
            });
            let empty = bin(
                BinOp::Eq,
                local(n, Type::I64, line),
                int(0, line),
                Type::Bool,
            );
            let found = at(
                K::Some(Box::new(pick(local(best, Type::I64, line)))),
                ty,
                line,
            );
            at(
                K::If(
                    Box::new(empty),
                    Block {
                        stmts: Vec::new(),
                        value: Some(Box::new(at(K::None, ty, line))),
                    },
                    Block {
                        stmts: Vec::new(),
                        value: Some(Box::new(found)),
                    },
                ),
                ty,
                line,
            )
        };
        at(
            K::Block(Block {
                stmts,
                value: Some(Box::new(value)),
            }),
            ty,
            line,
        )
    }

    /// The item type of list type `t`.
    fn item_of(&self, t: Type) -> Type {
        match self.shapes.shape(t) {
            Some(ir::Shape::List(item)) => *item,
            _ => unreachable!("a list"),
        }
    }

    /// Pushes onto `stmts` a bottom-up merge sort of the positions
    /// `0..n` by their keys; gives the local holding the sorted ones.
    fn positions(&mut self, o: &Order, n: Local, stmts: &mut Vec<Stmt>) -> Local {
        let line = o.line;
        let ints = self.list_type(Type::I64);
        let [src, dst] = [self.new_local(ints), self.new_local(ints)];
        let [k, width, lo, mid, hi, i, j] = [(); 7].map(|_| self.new_local(Type::I64));
        let get = |l: Local| local(l, Type::I64, line);
        let list = |l: Local| local(l, ints, line);
        let plus = |a: ir::Expr, b: ir::Expr| bin(BinOp::Add, a, b, Type::I64);
        let below = |a: ir::Expr, b: ir::Expr| bin(BinOp::Lt, a, b, Type::Bool);
        let push = |to: Local, v: ir::Expr| {
            set(to, at(K::Rt(RtOp::ListPush, vec![list(to), v]), ints, line))
        };
        let pos = |l: Local, i: Local| {
            at(
                K::Index(Box::new(list(l)), Box::new(get(i))),
                Type::I64,
                line,
            )
        };
        // `min(a, n)`.
        let capped = |a: ir::Expr| {
            let then = Block {
                stmts: Vec::new(),
                value: Some(Box::new(a.clone())),
            };
            let other = Block {
                stmts: Vec::new(),
                value: Some(Box::new(get(n))),
            };
            at(
                K::If(Box::new(below(a, get(n))), then, other),
                Type::I64,
                line,
            )
        };
        let empty = at(K::List(Vec::new()), ints, line);
        stmts.extend([
            Stmt::Let(src, empty.clone()),
            Stmt::Let(dst, empty.clone()),
            Stmt::Let(k, int(0, line)),
            Stmt::While {
                cond: below(get(k), get(n)),
                body: block(vec![push(src, get(k)), set(k, plus(get(k), int(1, line)))]),
            },
        ]);
        for l in [lo, mid, hi, i, j] {
            stmts.push(Stmt::Let(l, int(0, line)));
        }
        stmts.push(Stmt::Let(width, int(1, line)));
        // Take from the right run when it has items and its next comes
        // first, so equal keys keep their order.
        let right_first = o.compared(BinOp::Lt, pos(src, j), pos(src, i));
        let left_done = bin(BinOp::Ge, get(i), get(mid), Type::Bool);
        let take_right = at(
            K::And(
                Box::new(below(get(j), get(hi))),
                Box::new(at(
                    K::Or(Box::new(left_done), Box::new(right_first)),
                    Type::Bool,
                    line,
                )),
            ),
            Type::Bool,
            line,
        );
        let merge = Stmt::While {
            cond: at(
                K::Or(
                    Box::new(below(get(i), get(mid))),
                    Box::new(below(get(j), get(hi))),
                ),
                Type::Bool,
                line,
            ),
            body: block(vec![when(
                take_right,
                vec![push(dst, pos(src, j)), set(j, plus(get(j), int(1, line)))],
                vec![push(dst, pos(src, i)), set(i, plus(get(i), int(1, line)))],
            )]),
        };
        let twice = bin(BinOp::Mul, get(width), int(2, line), Type::I64);
        let runs = Stmt::While {
            cond: below(get(lo), get(n)),
            body: block(vec![
                set(mid, capped(plus(get(lo), get(width)))),
                set(hi, capped(plus(get(lo), twice.clone()))),
                set(i, get(lo)),
                set(j, get(mid)),
                merge,
                set(lo, get(hi)),
            ]),
        };
        stmts.push(Stmt::While {
            cond: below(get(width), get(n)),
            body: block(vec![
                set(dst, empty),
                set(lo, int(0, line)),
                runs,
                set(src, list(dst)),
                set(width, twice),
            ]),
        });
        src
    }
}
