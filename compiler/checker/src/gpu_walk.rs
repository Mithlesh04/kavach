// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The walk over a `gpu fn`'s body (spec 15.1): what it may use, with a
//! message naming anything else, and the `gpu fn`s it calls.

use crate::checker::Checker;
use crate::gpu::{WHY, gpu_item};
use crate::ty::Ty;
use kavach_ast::*;
use kavach_resolver::{DefId, DefKind};
use std::collections::HashMap;

/// The methods a `gpu fn` may call on its numbers.
const METHODS: [&str; 5] = ["abs", "min", "max", "clamp", "fract"];

/// The methods of `std.random`'s `Key` a `gpu fn` may call (spec 14.15):
/// the GPU has its own code for them (decision 0181).
const KEYED: [&str; 3] = ["fold", "uniform", "normal"];

/// The conversions a `gpu fn` may call.
const CONVERSIONS: [&str; 4] = ["Float32", "Int32", "UInt32", "Bool"];

/// Whether `e` names the module `std.math`.
fn is_math(c: &Checker<'_>, e: &Expr) -> bool {
    is_module(c, e, "math")
}

/// Whether `e` names the standard library's module `module`.
pub(crate) fn is_module(c: &Checker<'_>, e: &Expr, module: &str) -> bool {
    let ExprKind::Name(id) = &e.kind else {
        return false;
    };
    let def = c.res.uses.get(&id.span.start);
    def.and_then(|d| c.std_modules.get(d))
        .is_some_and(|m| m == module)
}

/// Why `math.fwidth` is for fragment fns alone (spec 15.3).
const FWIDTH: &str = "`math.fwidth` works only in a `gpu fragment fn`, where the GPU draws neighbouring pixels together (spec 15.3)";

/// Whether `def` is `std.math`'s `fwidth`, a `gpu fn` written in Kavach
/// that only a fragment fn may call.
fn is_fwidth(c: &Checker<'_>, def: DefId) -> bool {
    let d = &c.res.defs[def];
    d.name == "fwidth"
        && d.span
            .is_some_and(|s| c.res.modules[c.res.module_at(s.start)].name == "std.math")
}

/// Why a `gpu fn` can't touch the world outside it (spec 15.1).
const OUTSIDE: &str = "it reaches outside the program (files, the network, the terminal, time, AI), and on the GPU a `gpu fn` runs alone, item by item, with only its own values";

/// Why a `gpu fn` can't slice (spec 15.4).
const SLICE: &str = "a `gpu fn` can't slice (`x[a:b:step]`): it holds no lists, and a `Slice` method takes a `Part`, whose ends are `Int?`s, which a `gpu fn` can't hold either. Slice the list before the `map` (`xs[a:b].map(f)`), or read the fields you need (spec 15.4)";

/// Whether `index` is a slice, or a key of many dimensions with one.
fn is_slice(index: &Expr) -> bool {
    match &index.kind {
        ExprKind::Part { .. } => true,
        ExprKind::Tuple(keys) => keys.iter().any(is_slice),
        _ => false,
    }
}

/// Built-ins that reach outside the program.
const PRINTS: [&str; 4] = ["print", "debug", "ask", "env"];

/// Whether `base` names a module or capability that reaches outside the
/// program (`fs`, `net`, `Payments`): all but `math`.
fn reaches_outside(c: &Checker<'_>, base: &Expr) -> bool {
    let ExprKind::Name(id) = &base.kind else {
        return false;
    };
    let Some(&def) = c.res.uses.get(&id.span.start) else {
        return false;
    };
    c.std_modules.get(&def).is_some_and(|m| m != "math")
        || c.res.defs[def].kind == DefKind::Capability
}

/// The call reaching outside the program that `e` is, through `try` and
/// `catch`: `fs.read_text`, `print`.
fn outside_call(c: &Checker<'_>, e: &Expr) -> Option<String> {
    match &e.kind {
        ExprKind::Try { expr, .. } | ExprKind::Catch { expr, .. } => outside_call(c, expr),
        ExprKind::Call { callee, .. } => match &callee.kind {
            ExprKind::Name(id) if PRINTS.contains(&id.name.as_str()) => Some(id.name.clone()),
            // A kernel's atomics, subgroups and barriers stay in the
            // program (spec 15.7, 15.8, 15.9).
            ExprKind::Field { base, name, .. }
                if (crate::gpu_kernel::ATOMICS.contains(&name.name.as_str())
                    || crate::gpu_subgroup::is_subgroup(&name.name)
                    || crate::gpu_group::group_name(&name.name))
                    && is_module(c, base, "gpu") =>
            {
                None
            }
            ExprKind::Field { base, name, .. } if reaches_outside(c, base) => match &base.kind {
                ExprKind::Name(m) => Some(format!("{}.{}", m.name, name.name)),
                _ => None,
            },
            _ => None,
        },
        _ => None,
    }
}

/// A walk over one `gpu fn`'s body, collecting what it may not use.
pub(crate) struct Walk<'t> {
    pub(crate) types: &'t HashMap<(u32, u32), Ty>,
    /// Whether each plain function would fit the GPU (`gpu_fit.rs`), for
    /// the message when one is called.
    fits: &'t crate::gpu_fit::Fits,
    pub(crate) calls: Vec<DefId>,
    pub(crate) errors: Vec<(Span, String)>,
    /// The types already said to be wrong for the GPU, in the signature
    /// or earlier in the body: each is told once.
    pub(crate) told: Vec<Ty>,
    /// Whether it walks a `gpu fragment fn`, where `math.fwidth` works.
    pub(crate) fragment: bool,
    /// A kernel's lists, and whether each is `inout` (spec 15.7).
    pub(crate) lists: crate::gpu_kernel::KernelLists,
    /// A kernel's textures, which it stores into (spec 15.7).
    pub(crate) textures: Vec<DefId>,
    /// The lists of a draw's shared value a vertex or fragment fn reads:
    /// its parameter and the field's name (spec 15.3).
    pub(crate) fields: Vec<(DefId, String)>,
    /// Each texture read so far, by name, and how: `sample` (or
    /// `sample_dir`) or `sample_compare` (spec 15.3).
    read_as: HashMap<String, String>,
}

impl<'t> Walk<'t> {
    pub(crate) fn new(types: &'t HashMap<(u32, u32), Ty>, fits: &'t crate::gpu_fit::Fits) -> Self {
        Walk {
            types,
            fits,
            calls: Vec::new(),
            errors: Vec::new(),
            told: Vec::new(),
            fragment: false,
            lists: Vec::new(),
            textures: Vec::new(),
            fields: Vec::new(),
            read_as: HashMap::new(),
        }
    }

    fn no(&mut self, span: Span, what: &str) {
        self.errors
            .push((span, format!("a `gpu fn` can't use {what} (spec 15.1)")));
    }

    pub(crate) fn block(&mut self, c: &Checker<'_>, b: &Block) {
        for s in &b.stmts {
            match &s.kind {
                // Group memory, a list of the kernel's (spec 15.9).
                StmtKind::Let { value, .. }
                    if crate::gpu_group::group_call(c, value) == Some(false) => {}
                StmtKind::Let { pattern, value, .. } => {
                    // `const _ = gpu.atomic_add(…)` drops what it gives.
                    if !matches!(
                        pattern.kind,
                        PatternKind::Binding(_) | PatternKind::Wildcard
                    ) {
                        self.no(pattern.span, "patterns: name one value");
                    }
                    self.expr(c, value);
                }
                StmtKind::Assign { target, value, .. } => {
                    if matches!(target.kind, ExprKind::Tuple(_)) {
                        self.no(
                            target.span,
                            "several places set at once: set each on its own line",
                        );
                    } else if !matches!(target.kind, ExprKind::Name(_))
                        && !self.kernel_write(c, target)
                    {
                        self.no(target.span, "fields or items: assign to a variable");
                    }
                    self.expr(c, value);
                }
                StmtKind::For {
                    pattern,
                    iter,
                    body,
                    ..
                } => {
                    if !matches!(
                        pattern.kind,
                        PatternKind::Binding(_) | PatternKind::Wildcard
                    ) {
                        self.no(pattern.span, "patterns: name one value");
                    }
                    match &iter.kind {
                        ExprKind::Binary(BinaryOp::Range | BinaryOp::RangeInclusive, l, r) => {
                            self.expr(c, l);
                            self.expr(c, r);
                        }
                        _ => self.no(iter.span, "a loop over anything but a range (`0..n`)"),
                    }
                    self.block(c, body);
                }
                StmtKind::While { cond, body, .. } => {
                    self.expr(c, cond);
                    self.block(c, body);
                }
                StmtKind::Assert(e) => self.no(e.span, "`assert`: a GPU can't stop the program"),
                StmtKind::Expr(e) => self.expr(c, e),
            }
        }
    }

    pub(crate) fn expr(&mut self, c: &Checker<'_>, e: &Expr) {
        // A kernel's 64-bit values (spec 15.8).
        if self.kernel_wide(c, e) {
            return;
        }
        if !(self.lists.is_empty() && self.fields.is_empty()) && self.kernel_read(c, e) {
            return;
        }
        // `fs.read_text(p) catch _ => ""`: the call is the reason, not the
        // `String` it gives.
        if let Some(what) = outside_call(c, e) {
            self.no(e.span, &format!("`{what}`: {OUTSIDE}"));
            return;
        }
        if let ExprKind::Index { index, .. } = &e.kind
            && is_slice(index)
        {
            self.errors.push((e.span, SLICE.to_string()));
            return;
        }
        if let Some(t) = self.types.get(&(e.span.start, e.span.end))
            && !gpu_item(c, t)
            && !matches!(t, Ty::Unit | Ty::Never | Ty::Error | Ty::Range(_))
        {
            if *t == c.builtin_ty("Texture") {
                let why = "a `gpu fn` reads a `Texture` only with `t.sample(u, v)` or `t.sample_dir(x, y, z)` (spec 15.3)";
                self.errors.push((e.span, why.to_string()));
                return;
            }
            let shown = c.show(t);
            // `m.inverse()` without its `?? fallback` (spec 15.1).
            if self.vec_inverse(c, e) {
                let mat = if shown.starts_with("Mat3") {
                    "Mat3"
                } else {
                    "Mat4"
                };
                let a = crate::op_impls::a_shown(&shown);
                let why = format!(
                    "this is {a}, and a `gpu fn` uses `m.inverse()` only with `?? fallback`, the value when the matrix has no inverse: write `m.inverse() ?? {mat}.identity()` (spec 15.1)"
                );
                self.errors.push((e.span, why));
                return;
            }
            if self.told.contains(t) {
                return;
            }
            self.told.push(t.clone());
            self.errors.push((
                e.span,
                format!(
                    "this is {}, and {WHY}: write the type, as `const k: Float32 = 0.5`",
                    crate::op_impls::a_shown(&shown)
                ),
            ));
            return;
        }
        match &e.kind {
            ExprKind::Int(_) | ExprKind::Float(_) | ExprKind::Bool(_) => {}
            ExprKind::Break(_) | ExprKind::Continue(_) | ExprKind::Return(None) => {}
            ExprKind::Name(id) => {
                let kind = c.res.uses.get(&id.span.start).map(|d| c.res.defs[*d].kind);
                if !matches!(kind, Some(DefKind::Local { .. } | DefKind::Param)) {
                    self.no(
                        e.span,
                        &format!("`{}` here: only its own parameters and variables", id.name),
                    );
                }
            }
            ExprKind::Unary(UnaryOp::Neg | UnaryOp::Not | UnaryOp::BitNot, x)
            | ExprKind::Return(Some(x)) => self.expr(c, x),
            // `m.inverse() ?? fallback` on a `Mat3` or `Mat4` (spec 15.1):
            // the only optional a `gpu fn` uses, chosen by its determinant.
            ExprKind::Binary(BinaryOp::Default, l, r) if self.vec_inverse(c, l) => {
                if let ExprKind::Call { callee, args, .. } = &l.kind {
                    self.call(c, l, callee, args);
                }
                self.expr(c, r);
            }
            ExprKind::Binary(op, l, r) => {
                if matches!(
                    op,
                    BinaryOp::Default | BinaryOp::Range | BinaryOp::RangeInclusive
                ) {
                    self.no(e.span, &format!("`{}` here", op.as_str()));
                }
                let float32 = Ty::Prim(crate::ty::Prim::Float32);
                if *op == BinaryOp::Pow
                    && let Some(t) = self.types.get(&(e.span.start, e.span.end))
                    && *t != float32
                    && *t != Ty::Error
                {
                    let what = format!("`**` on `{}`: only on `Float32`", c.show(t));
                    self.no(e.span, &what);
                }
                self.expr(c, l);
                self.expr(c, r);
            }
            ExprKind::Compare(first, links) => {
                self.expr(c, first);
                links.iter().for_each(|(_, x)| self.expr(c, x));
            }
            ExprKind::If {
                cond,
                then,
                otherwise,
            } => {
                self.expr(c, cond);
                self.block(c, then);
                if let Some(o) = otherwise {
                    self.expr(c, o);
                }
            }
            ExprKind::Block(b) => self.block(c, b),
            // A record's or tuple's fields: read, or made into a new one.
            ExprKind::Field { base, .. } | ExprKind::TupleField { base, .. } => self.expr(c, base),
            ExprKind::Tuple(items) => items.iter().for_each(|x| self.expr(c, x)),
            ExprKind::Call { callee, args, .. } => self.call(c, e, callee, args),
            // A `gpu fn` can't fail: on the GPU there's no error to give
            // back, only a panic (spec 15.1).
            ExprKind::Try { .. } | ExprKind::Catch { .. } | ExprKind::Fail(_) => self.no(
                e.span,
                "`try`, `catch` or `fail`: it can't fail, since on the GPU there is no error to give back. Check the value first with `if`, and give a result for every item",
            ),
            _ => self.no(
                e.span,
                "this: only numbers, `Bool`, records and tuples of them, operators, `if`, loops and calls to other `gpu fn`s",
            ),
        }
    }

    fn call(&mut self, c: &Checker<'_>, e: &Expr, callee: &Expr, args: &[Arg]) {
        // A kernel's atomics (spec 15.7) and subgroups (15.8), and its
        // barriers (15.9), whose place the checker sees to.
        if self.kernel_atomic(c, callee, args)
            || self.kernel_subgroup(c, callee, args)
            || crate::gpu_group::group_call(c, e).is_some()
        {
            return;
        }
        // WGSL has no rounding to places, nor this choice of how a half
        // rounds: they are for the CPU only (14.5).
        if let ExprKind::Field { base, name, .. } = &callee.kind
            && is_math(c, base)
            && name.name == "round"
            && args.len() > 1
        {
            return self.no(
                e.span,
                "`math.round(x, places)` or `math.round(x, even: true)`, which are for the CPU only (14.5)",
            );
        }
        // `fold` takes the number a `gpu fn` counts items in.
        if let ExprKind::Field { base, name, .. } = &callee.kind
            && name.name == "fold"
            && self.random_key(c, base)
            && let Some(a) = args.first()
            && self.types.get(&(a.value.span.start, a.value.span.end))
                != Some(&Ty::Prim(crate::ty::Prim::UInt32))
        {
            return self.no(
                e.span,
                "`key.fold(i)` with an `i` that isn't a `UInt32`: write `key.fold(UInt32(i))`",
            );
        }
        let before = self.errors.len();
        self.callee(c, e, callee);
        // A call that isn't allowed says so once, not again for its arguments.
        if self.errors.len() == before {
            for a in args {
                self.expr(c, &a.value);
            }
        }
    }

    fn callee(&mut self, c: &Checker<'_>, e: &Expr, callee: &Expr) {
        match &callee.kind {
            ExprKind::Name(id) => {
                let def = c.res.uses.get(&id.span.start).copied();
                match def {
                    Some(d) if is_fwidth(c, d) && !self.fragment => {
                        self.errors.push((id.span, FWIDTH.into()));
                    }
                    Some(d) if c.gpu_fns.contains(&d) => self.calls.push(d),
                    Some(d)
                        if c.res.defs[d].kind == DefKind::Builtin
                            && CONVERSIONS.contains(&id.name.as_str()) => {}
                    // A record made of its fields (`Particle(x: x, y: y)`).
                    Some(d) if c.res.defs[d].kind == DefKind::Type => {}
                    // A plain function: whether it could be a `gpu fn`.
                    Some(d) if self.fits.contains_key(&d) => {
                        let name = &id.name;
                        let why = match &self.fits[&d] {
                            None => format!(
                                "`{name}`: it isn't a `gpu fn`, but it fits the GPU's rules. Mark it `gpu fn {name}`; it still runs on the CPU when called there"
                            ),
                            Some(reason) => format!(
                                "`{name}`: it isn't a `gpu fn`, and can't be one, since {reason}"
                            ),
                        };
                        self.no(e.span, &why);
                    }
                    _ => self.no(
                        e.span,
                        &format!(
                            "`{}`: it isn't a `gpu fn`, and a `gpu fn` calls only other `gpu fn`s",
                            id.name
                        ),
                    ),
                }
            }
            ExprKind::Field { base, name, .. }
                if is_math(c, base) && crate::std_math::GPU_MATH.contains(&name.name.as_str()) => {}
            // A function of floats WGSL has no form of (14.5).
            ExprKind::Field { base, name, .. }
                if is_math(c, base) && crate::std_math::CPU_ONLY.contains(&name.name.as_str()) =>
            {
                let why = format!("`math.{}`, which is for the CPU only (14.5)", name.name);
                self.no(e.span, &why);
            }
            // A key's numbers (spec 14.15); a `Float` draw's type is told
            // as any `Float` is.
            ExprKind::Field { base, name, .. }
                if KEYED.contains(&name.name.as_str()) && self.random_key(c, base) =>
            {
                self.expr(c, base)
            }
            ExprKind::Field { base, name, .. } if METHODS.contains(&name.name.as_str()) => {
                self.expr(c, base)
            }
            // `std.vec`'s methods and its types' own functions (spec 14.28):
            // `a.dot(b)`, `Mat4.identity()`.
            ExprKind::Field { base, .. } if self.std_vec(c, base) => {
                if !matches!(base.kind, ExprKind::Name(_)) || self.types.contains_key(&(base.span.start, base.span.end)) {
                    self.expr(c, base)
                }
            }
            // A kernel's texture, stored into (spec 15.7); `store`
            // anywhere else is the checker's error (`methods.rs`).
            ExprKind::Field { base, name, .. }
                if name.name == "store"
                    && self.types.get(&(base.span.start, base.span.end))
                        == Some(&c.builtin_ty("Texture")) => {}
            // A fragment fn's texture, read, as a picture or as depths;
            // one texture is read one way (spec 15.3).
            ExprKind::Field { base, name, .. }
                if matches!(name.name.as_str(), "sample" | "sample_dir" | "sample_compare")
                    && self.types.get(&(base.span.start, base.span.end))
                        == Some(&c.builtin_ty("Texture")) =>
            {
                let ExprKind::Name(id) = &base.kind else { return };
                if (c.res.uses.get(&id.span.start)).is_some_and(|d| self.textures.contains(d)) {
                    let why = format!("`{}` is a kernel's texture, which it only stores into: a `gpu fragment fn` reads textures (spec 15.7)", id.name);
                    return self.errors.push((e.span, why));
                }
                // `sample_dir` reads a picture, as `sample` does.
                let kind = match name.name.as_str() {
                    "sample_compare" => "sample_compare",
                    _ => "sample",
                };
                let how = self.read_as.entry(id.name.clone()).or_insert(kind.into());
                if how != kind {
                    let why = format!("`{}` is read with both `sample` and `sample_compare`: a texture is a picture or a canvas's depths, not both (spec 15.3)", id.name);
                    self.errors.push((e.span, why));
                }
            }
            _ => self.no(
                e.span,
                "this call: only other `gpu fn`s, conversions, `abs`, `min`, `max`, `clamp`, and a texture's `sample`, `sample_dir` or `sample_compare`",
            ),
        }
    }
}

impl Walk<'_> {
    /// Whether `base` is a value of `std.random`'s `Key`.
    fn random_key(&self, c: &Checker<'_>, base: &Expr) -> bool {
        let key = c.res.builtin_type("std.random", "Key");
        matches!(self.types.get(&(base.span.start, base.span.end)), Some(Ty::Adt(d, _)) if Some(*d) == key)
    }

    /// Whether `e` is `m.inverse()` on a value `m` of `std.vec`'s types.
    fn vec_inverse(&self, c: &Checker<'_>, e: &Expr) -> bool {
        let ExprKind::Call { callee, args, .. } = &e.kind else {
            return false;
        };
        let ExprKind::Field { base, name, .. } = &callee.kind else {
            return false;
        };
        name.name == "inverse"
            && args.is_empty()
            && self.types.contains_key(&(base.span.start, base.span.end))
            && self.std_vec(c, base)
    }

    /// Whether `base` is a value of one of `std.vec`'s types, or names one.
    fn std_vec(&self, c: &Checker<'_>, base: &Expr) -> bool {
        if let Some(Ty::Adt(def, _)) = self.types.get(&(base.span.start, base.span.end)) {
            return c.std_vec_def(*def);
        }
        match &base.kind {
            ExprKind::Name(id) => {
                (c.res.uses.get(&id.span.start)).is_some_and(|d| c.std_vec_def(*d))
            }
            _ => false,
        }
    }
}
