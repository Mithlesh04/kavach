// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Tensors on the GPU (spec 15.10, decision 0255), over the whole
//! program, after dropping what no root reaches.
//!
//! - **A program with no other GPU work** (no `gpu fn` it calls, no
//!   `std.gpu`) keeps its tensors on the CPU: `matrix.gpu_id` becomes
//!   `none`, `checked_id` its list, and a slice the CPU's (`GpuSlice` is
//!   written wherever the standard library has a GPU `map`, reached or
//!   not), so the program never calls the GPU runtime and its executable
//!   doesn't carry it.
//! - **Otherwise**, a tensor's numbers may be only in GPU memory, where an
//!   operation left them. Every read of a tensor's `items` fetches them
//!   first (`GpuFetch`), once before a loop that reads them and doesn't
//!   change the tensor; but not the reads that keep them where they are:
//!   another operation's on the GPU, a new tensor made of them
//!   (`reshape`), their length, and setting items (which `written.rs`
//!   sends there). A value that holds a tensor, which the runtime reads
//!   itself (printing, equality, hashing, sending to a task), brings back
//!   every such list first (`GpuFetchAll`).

use kavach_kir::RtOp;
use kavach_kir::ir::{Block, Expr, ExprKind as K, Function, Local, PrintPart, Shape, Stmt, Type};
use kavach_kir::walk::{self, Part};
use std::collections::{HashMap, HashSet};

/// The pass: see the module's comment.
pub fn tensors_on_gpu(functions: &mut [Function], shapes: &[Shape]) {
    if !uses_gpu(functions) {
        for f in functions.iter_mut() {
            walk::exprs_mut(&mut f.body, &mut cpu_only);
        }
        return;
    }
    let t = Tensors::new(shapes);
    if t.items.is_empty() {
        return;
    }
    for f in functions.iter_mut() {
        let types = f.locals.clone();
        block(&mut f.body, &t, &HashSet::new(), &types);
    }
}

/// The ops of tensors on the GPU, which alone don't make a program use it.
fn tensor_op(op: RtOp) -> bool {
    matches!(op, RtOp::GpuTensor | RtOp::GpuTensorWhere | RtOp::GpuCheck)
}

/// Whether any function calls the GPU runtime for more than tensors, and
/// slices, which the GPU takes only from a `map` (15.4): a program with a
/// GPU `map` anywhere, the standard library's too, slices that way.
fn uses_gpu(functions: &[Function]) -> bool {
    functions.iter().any(|f| {
        walk::any_in_block(&f.body, &mut |e| match &e.kind {
            K::Rt(RtOp::GpuSlice | RtOp::GpuSliceStay, _) => false,
            K::Rt(op, _) => op.entry() == "kv_rt_gpu" && !tensor_op(*op),
            _ => false,
        })
    })
}

/// A tensor's operation left to the CPU: `none`, its operands still
/// worked out (and let go of); a check of the CPU's numbers, those; a
/// slice, the CPU's.
fn cpu_only(e: &mut Expr) {
    if let K::Rt(op @ (RtOp::GpuSlice | RtOp::GpuSliceStay), _) = &mut e.kind {
        *op = RtOp::ListSlicePart;
        return;
    }
    let K::Rt(op @ (RtOp::GpuTensor | RtOp::GpuTensorWhere | RtOp::GpuCheck), args) = &mut e.kind
    else {
        return;
    };
    if *op == RtOp::GpuCheck {
        if let Some(list) = args.pop() {
            *e = list;
        }
        return;
    }
    let stmts = std::mem::take(args).into_iter().map(Stmt::Expr).collect();
    let none = Expr {
        kind: K::None,
        ty: e.ty,
        line: e.line,
    };
    e.kind = K::Block(Block {
        stmts,
        value: Some(Box::new(none)),
    });
}

/// The program's tensor types: for each, its `items` field and that
/// field's type; and which types hold a tensor, at any depth.
struct Tensors {
    items: HashMap<u32, (u32, Type)>,
    holds: Vec<bool>,
}

impl Tensors {
    fn new(shapes: &[Shape]) -> Tensors {
        let mut items = HashMap::new();
        for (id, s) in shapes.iter().enumerate() {
            if let Shape::Record { name, fields, .. } = s
                && name == "Tensor"
                && fields.len() == 2
                && fields[0].name == "shape"
                && fields[1].name == "items"
            {
                items.insert(id as u32, (1, fields[1].ty));
            }
        }
        let mut holds: Vec<bool> = (0..shapes.len() as u32)
            .map(|id| items.contains_key(&id))
            .collect();
        // Until nothing changes: a type holds a tensor when a part does.
        loop {
            let mut changed = false;
            for (id, s) in shapes.iter().enumerate() {
                if !holds[id] && parts_of(s).iter().any(|t| held(&holds, *t)) {
                    holds[id] = true;
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        Tensors { items, holds }
    }

    /// The `items` field of tensor type `ty`.
    fn items_of(&self, ty: Type) -> Option<(u32, Type)> {
        let Type::Ref(id) = ty else { return None };
        self.items.get(&id).copied()
    }

    /// Whether `e` reads a tensor's `items`.
    fn is_items(&self, e: &Expr) -> bool {
        matches!(&e.kind, K::GetField(base, k) if self.items_of(base.ty).is_some_and(|i| i.0 == *k))
    }

    fn holds(&self, ty: Type) -> bool {
        held(&self.holds, ty)
    }
}

fn held(holds: &[bool], ty: Type) -> bool {
    matches!(ty, Type::Ref(id) if holds.get(id as usize).copied().unwrap_or(false))
}

/// The types a value of shape `s` holds.
fn parts_of(s: &Shape) -> Vec<Type> {
    match s {
        Shape::List(t)
        | Shape::Set(t)
        | Shape::Shared(t)
        | Shape::Task(t)
        | Shape::Channel(t)
        | Shape::Optional(t) => vec![*t],
        Shape::Map(k, v) => vec![*k, *v],
        Shape::Tuple(ts) | Shape::Closure(ts) => ts.clone(),
        Shape::Record { fields, .. } => fields.iter().map(|f| f.ty).collect(),
        Shape::Union { variants, .. } => variants
            .iter()
            .flat_map(|v| v.fields.iter().map(|f| f.ty))
            .collect(),
        _ => Vec::new(),
    }
}

/// Ops that move or count values without reading what they hold.
fn shallow(op: RtOp) -> bool {
    tensor_op(op)
        || matches!(
            op,
            RtOp::GpuFetch
                | RtOp::GpuFetchAll
                | RtOp::ListLen
                | RtOp::ListIsEmpty
                | RtOp::ListPush
                | RtOp::ListGet
                | RtOp::ListFirst
                | RtOp::ListLast
                | RtOp::ListSet
                | RtOp::ListTruncate
                | RtOp::ListSwap
                | RtOp::ListInsert
                | RtOp::ListRemove
                | RtOp::ListItemsAt
                | RtOp::ListRemoveMany
                | RtOp::ListSkip
                | RtOp::ListCapacity
                | RtOp::ListPrefetch
                | RtOp::ListIsFull
                | RtOp::ListNoLimit
                | RtOp::ListSlicePart
                | RtOp::ListSetPart
                | RtOp::ListRoom
        )
}

/// `e` as `op(e)`, which gives `e`'s value.
fn wrap(e: &mut Expr, op: RtOp) {
    let inner = std::mem::replace(
        e,
        Expr {
            kind: K::Int(0),
            ty: e.ty,
            line: e.line,
        },
    );
    *e = Expr {
        ty: inner.ty,
        line: inner.line,
        kind: K::Rt(op, vec![inner]),
    };
}

/// Fetches the reads in `b` of tensors' `items`, but not of the locals in
/// `fetched`, fetched before a loop already.
fn block(b: &mut Block, t: &Tensors, fetched: &HashSet<Local>, types: &[Type]) {
    let mut out = Vec::with_capacity(b.stmts.len());
    for mut s in std::mem::take(&mut b.stmts) {
        let line = first_line(&s);
        let ahead = ahead(&s, t, fetched, types);
        match &mut s {
            Stmt::While { cond, body } => {
                out.extend(ahead.iter().map(|l| fetch_stmt(*l, t, types, line)));
                let inside: HashSet<Local> = fetched.iter().copied().chain(ahead).collect();
                expr(cond, t, &inside, types);
                block(body, t, &inside, types);
            }
            Stmt::ForRange {
                start, end, body, ..
            } => {
                expr(start, t, fetched, types);
                expr(end, t, fetched, types);
                out.extend(ahead.iter().map(|l| fetch_stmt(*l, t, types, line)));
                let inside: HashSet<Local> = fetched.iter().copied().chain(ahead).collect();
                block(body, t, &inside, types);
            }
            Stmt::ForEach { body, .. } => {
                out.extend(ahead.iter().map(|l| fetch_stmt(*l, t, types, line)));
                let inside: HashSet<Local> = fetched.iter().copied().chain(ahead).collect();
                block(body, t, &inside, types);
            }
            Stmt::Print(parts) => {
                let mut deep = false;
                for p in parts.iter_mut() {
                    if let PrintPart::Value(e) = p {
                        expr(e, t, fetched, types);
                        if !deep && t.holds(e.ty) {
                            wrap(e, RtOp::GpuFetchAll);
                            deep = true;
                        }
                    }
                }
            }
            _ => walk::stmt_parts(&mut s, &mut |p| match p {
                Part::Expr(e) => expr(e, t, fetched, types),
                Part::Block(b) => block(b, t, fetched, types),
            }),
        }
        out.push(s);
    }
    b.stmts = out;
    if let Some(v) = &mut b.value {
        expr(v, t, fetched, types);
    }
}

/// The tensor locals whose `items` loop `s` reads each round and doesn't
/// change, in its body, condition or bounds: fetched once before it.
fn ahead(s: &Stmt, t: &Tensors, fetched: &HashSet<Local>, types: &[Type]) -> Vec<Local> {
    let (cond, body) = match s {
        Stmt::While { cond, body } => (Some(cond), body),
        Stmt::ForRange { body, .. } | Stmt::ForEach { body, .. } => (None, body),
        _ => return Vec::new(),
    };
    let mut read = HashSet::new();
    let mut note = |e: &Expr| {
        if let K::GetField(base, k) = &e.kind
            && let K::Local(l) | K::Move(l) = base.kind
            && t.items_of(types[l as usize]).is_some_and(|i| i.0 == *k)
        {
            read.insert(l);
        }
        false
    };
    walk::any_in_block(body, &mut note);
    if let Some(c) = cond {
        walk::any_expr(c, &mut note);
    }
    let mut ahead: Vec<Local> = read
        .into_iter()
        .filter(|l| !fetched.contains(l) && !walk::stmt_sets_local(s, *l))
        .collect();
    ahead.sort_unstable();
    ahead
}

/// `fetch(l.items)`, its value let go of: the tensor in local `l` with
/// its numbers brought back, before the loop on line `line`.
fn fetch_stmt(l: Local, t: &Tensors, types: &[Type], line: u32) -> Stmt {
    let ty = types[l as usize];
    let (k, items) = t.items_of(ty).expect("a tensor");
    let at = |kind, ty| Expr { kind, ty, line };
    let read = at(K::GetField(Box::new(at(K::Local(l), ty)), k), items);
    Stmt::Expr(at(K::Rt(RtOp::GpuFetch, vec![read]), items))
}

fn expr(e: &mut Expr, t: &Tensors, fetched: &HashSet<Local>, types: &[Type]) {
    // Reads that leave a tensor's numbers where they are.
    let keeps = match &e.kind {
        K::Rt(op, args) if tensor_op(*op) => args.len(),
        K::Rt(RtOp::ListLen | RtOp::ListSet | RtOp::ListSetPart, _) => 1,
        K::Record { .. } if t.items_of(e.ty).is_some() => usize::MAX,
        _ => 0,
    };
    if keeps > 0
        && let K::Rt(_, args) | K::Record { fields: args, .. } = &mut e.kind
    {
        for (k, a) in args.iter_mut().enumerate() {
            if k < keeps
                && t.is_items(a)
                && let K::GetField(base, _) = &mut a.kind
            {
                expr(base, t, fetched, types);
            } else {
                expr(a, t, fetched, types);
            }
        }
        return;
    }
    if t.is_items(e) {
        let K::GetField(base, _) = &mut e.kind else {
            return;
        };
        expr(base, t, fetched, types);
        let before = matches!(base.kind, K::Local(l) | K::Move(l) if fetched.contains(&l));
        if !before {
            wrap(e, RtOp::GpuFetch);
        }
        return;
    }
    walk::parts(e, &mut |p| match p {
        Part::Expr(x) => expr(x, t, fetched, types),
        Part::Block(b) => block(b, t, fetched, types),
    });
    // The runtime reads the whole value: every list there comes back.
    let deep = match &mut e.kind {
        K::Rt(op, args) if !shallow(*op) => args.iter_mut().find(|a| t.holds(a.ty)),
        K::Binary(_, a, _) if t.holds(a.ty) => Some(&mut **a),
        K::Format(parts) => parts.iter_mut().find(|a| t.holds(a.ty)),
        _ => None,
    };
    if let Some(a) = deep {
        wrap(a, RtOp::GpuFetchAll);
    }
}

/// The first line known in `s`: a loop's own line.
fn first_line(s: &Stmt) -> u32 {
    let mut line = 0;
    walk::any_in_stmt(s, &mut |e| {
        line = e.line;
        line != 0
    });
    line
}

#[cfg(test)]
mod tests;
