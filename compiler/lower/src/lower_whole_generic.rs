// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A generic function or method given whole numbers with their own limits
//! (spec 2.1, 2.9): `twice(UInt<bits: 12>(7))`. Such values are kept in
//! an `Int`, so the copy made for `Int` would not check their limits.
//! Each set of such types a call gives its type parameters makes a copy
//! of its own, and inside it an operator on a `T` checks `T`'s limits
//! (`lower_whole.rs`), as the interpreter does. So does reading a `T`
//! from JSON or text, where `T` may be a type that holds such numbers: a
//! list, or a record with a `Decimal<digits: 6, places: 2>` field
//! (`lower_json_wholes.rs`).

use crate::lower::{Lowered, Lowerer};
use crate::lower_json_wholes::substitute;
use kavach_ast as ast;
use kavach_checker::{Prim, Ty};
use kavach_kir::ir::{self, FuncId, Type};
use kavach_resolver::{DefId, DefKind};
use std::cell::OnceCell;
use std::collections::{HashMap, HashSet};

/// Type parameter → the type it stands for, when that is or holds a number
/// with its own limits.
pub(crate) type Wholes = HashMap<DefId, Ty>;

/// What lowering knows of the types that hold such a number.
#[derive(Default)]
pub(crate) struct Limits {
    /// The limits each generic type's values have, for the methods that
    /// run with no call of them.
    kept: HashMap<Type, Kept>,
    /// While the types of a noted type's fields are noted too.
    inside: bool,
    /// Each record's and union's field types, worked out once.
    fields: OnceCell<HashMap<DefId, Vec<Ty>>>,
    /// The `display`s and `drop`s the runtime calls (`note_served`).
    served: Vec<Served>,
    /// The types whose invariants, which calculate, one function checks
    /// for every value decoded (`lower_json_checks.rs`).
    one_check: Vec<Type>,
    /// Those of the value being put in an interface's (`lower_iface.rs`).
    pub(crate) iface: Wholes,
    /// The records and unions whose fields hold such a number, worked out
    /// once (`lower_json_wholes.rs`).
    pub(crate) types: OnceCell<HashSet<DefId>>,
}

/// The limits of a type's type arguments, which its kept form doesn't
/// say: a `Box<Int<range: 1..=6>>` is kept as a `Box<Int>` is.
#[derive(Default)]
struct Kept {
    /// Each set of them the program has values with.
    all: Vec<Wholes>,
    /// Those seen last, by their place in `all`.
    last: usize,
}

/// Method `name` of generic type `def`, which the runtime calls for every
/// value kept as `ty`, whatever its limits are.
struct Served {
    def: DefId,
    ty: Type,
    name: &'static str,
    /// The copy made for each set of limits: the first is the one that
    /// runs.
    copies: Vec<(Wholes, FuncId)>,
}

impl<'a> Lowerer<'a> {
    /// The whole-number type with its own limits `t` is: the type itself,
    /// or a type parameter of the copy being made that stands for one.
    pub(crate) fn narrow(&self, t: &Ty) -> Option<Prim> {
        match t {
            Ty::Prim(p) if p.is_narrow() => Some(*p),
            Ty::Param(d) => self.wholes.get(d).and_then(|t| self.narrow(t)),
            _ => None,
        }
    }

    /// `T(arg)` in a generic function: `arg` converted to `ty`, which
    /// this copy's type parameter `def` stands for, with its own limits.
    pub(crate) fn param_convert(
        &mut self,
        def: DefId,
        arg: &'a ast::Expr,
        ty: Type,
        line: u32,
    ) -> Lowered<ir::Expr> {
        if let Some(p) = self.narrow(&Ty::Param(def)) {
            return self.whole_convert(arg, p, ty, line, false);
        }
        if let Some(p) = self.places_param(def) {
            return self.places_convert(arg, p, false, line);
        }
        let v = self.expr(arg)?;
        Ok(self.at(ir::ExprKind::Convert(Box::new(v), true), ty, line))
    }

    /// `t`, in the copy being made, when it is or holds a number with its
    /// own limits.
    fn limited(&self, t: &Ty) -> Option<Ty> {
        (self.holds_whole(t, true)).then(|| substitute(t, &self.wholes))
    }

    /// What the call or the function value at `span` gives the type
    /// parameters of a generic function, or of the generic type a method
    /// belongs to: those that are or hold a number with its own limits.
    pub(crate) fn given_wholes(&self, span: ast::Span) -> Wholes {
        let given = self.c.numbers.given.get(&(span.start, span.end));
        let limited = |(d, t): &(DefId, Ty)| Some((*d, self.limited(t)?));
        given.into_iter().flatten().filter_map(limited).collect()
    }

    /// The same for call `call` of a method of generic type `owner`. An
    /// operator of a program's own type was made a call after checking:
    /// its receiver's type says it.
    pub(crate) fn method_wholes(&self, owner: DefId, call: &ast::Expr) -> Wholes {
        let mut out = self.given_wholes(call.span);
        if let ast::ExprKind::Call { callee, .. } = &call.kind
            && let ast::ExprKind::Field { base, .. } = &callee.kind
            && let Some(t) = self.value_ty(base)
        {
            for (d, t) in self.owner_wholes(owner, t) {
                out.entry(d).or_insert(t);
            }
        }
        out
    }

    /// Notes the limits in `ty`, of record or union `def` and kept as
    /// `made`, and those in its fields' types: a value in a field may
    /// never be named.
    pub(crate) fn note_kept_limits(&mut self, made: Type, def: DefId, ty: &Ty) {
        let wholes = self.owner_wholes(def, ty);
        let kept = self.limits.kept.entry(made).or_default();
        let (at, new) = match kept.all.iter().position(|w| *w == wholes) {
            Some(at) => (at, false),
            None => (kept.all.len(), true),
        };
        if new {
            kept.all.push(wholes);
        }
        if !self.limits.inside {
            kept.last = at;
        }
        let Ty::Adt(_, args) = ty else { return };
        if !new || !self.limits_matter() {
            return;
        }
        let params = self
            .type_generics(def)
            .into_iter()
            .zip(args.iter().cloned());
        let params: HashMap<DefId, Ty> = params.collect();
        let c = self.c;
        let fields = self.limits.fields.get_or_init(|| fields_of(c));
        let fields: Vec<Ty> = (fields.get(&def).into_iter().flatten())
            .map(|t| substitute(t, &params))
            .collect();
        let outer = std::mem::replace(&mut self.limits.inside, true);
        for t in &fields {
            // One that can't be lowered is refused where it is used.
            let _ = self.kir_type(t, ast::Span::new(0, 0));
        }
        self.limits.inside = outer;
    }

    /// Whether the runtime calls a method of a generic type by itself.
    fn limits_matter(&self) -> bool {
        let own = |types: &HashSet<DefId>, name: &str| {
            (types.iter()).any(|d| self.generic_methods.contains_key(&(*d, name.to_string())))
        };
        own(&self.c.display_types, "display") || own(&self.c.drop_types, "drop")
    }

    /// Lowers the type of the value at `span` again, so that its limits
    /// are the ones `ordered_limits` gives for what comes next.
    pub(crate) fn note_type_at(&mut self, span: ast::Span) {
        if let Some(t) = self.c.expr_types.get(&(span.start, span.end)) {
            // One that can't be lowered is refused where it is used.
            let _ = self.kir_type(t, span);
        }
    }

    /// The limits for `compare` of values kept as `t`, which are being
    /// ordered: those of the type lowered last, the values' own.
    pub(crate) fn ordered_limits(&self, t: Type) -> Wholes {
        let last = (self.limits.kept.get(&t)).and_then(|k| k.all.get(k.last));
        last.cloned().unwrap_or_default()
    }

    /// The `display` or `drop` of the values of generic type `def` kept
    /// as `ty`, for the runtime to call.
    pub(crate) fn served(&mut self, def: DefId, ty: Type, name: &'static str) -> Option<FuncId> {
        let wholes = (self.limits.kept.get(&ty)).and_then(|k| k.all.first());
        let wholes = wholes.cloned().unwrap_or_default();
        let f = self.generic_method_for(def, ty, name, wholes.clone())?;
        let copies = vec![(wholes, f)];
        let served = Served {
            def,
            ty,
            name,
            copies,
        };
        self.limits.served.push(served);
        Some(f)
    }

    /// Notes that one function checks the invariants of every decoded
    /// value kept as `ty`.
    pub(crate) fn note_one_check(&mut self, ty: Type) {
        self.limits.one_check.push(ty);
    }

    /// Makes the copies of each `served` method for the limits noted
    /// since: whether there were any.
    pub(crate) fn more_served(&mut self) -> bool {
        let mut served = std::mem::take(&mut self.limits.served);
        let mut more = false;
        for s in &mut served {
            let all = self.limits.kept.get(&s.ty).map(|k| k.all.clone());
            for wholes in all.unwrap_or_default() {
                if s.copies.iter().all(|(w, _)| *w != wholes)
                    && let Some(f) = self.generic_method_for(s.def, s.ty, s.name, wholes.clone())
                {
                    s.copies.push((wholes, f));
                    more = true;
                }
            }
        }
        self.limits.served = served;
        more
    }

    /// The runtime knows how a value is kept, not its limits, so one
    /// `display` or `drop` serves them all. Where it would check other
    /// limits for some, the program isn't built: an amount past its type
    /// must never go on without a word (spec 2.1).
    pub(crate) fn check_served(&self, functions: &[ir::Function]) -> Lowered<()> {
        for s in &self.limits.served {
            let (_, first) = s.copies[0];
            let same = |(_, f): &(Wholes, FuncId)| alike(functions, first, *f, &mut HashSet::new());
            if !s.copies.iter().all(same) {
                return Err(self.limits_differ(s.def, &format!("`{}`", s.name)));
            }
        }
        for ty in &self.limits.one_check {
            let sets = self.limits.kept.get(ty).map_or(0, |k| k.all.len());
            if let Some(def) = self.shapes.def_of(*ty).filter(|_| sets > 1) {
                return Err(self.limits_differ(def, "the `invariant`s of one read from JSON"));
            }
        }
        Ok(())
    }

    /// `the native compiler doesn't support … yet`.
    fn limits_differ(&self, def: DefId, what: &str) -> crate::Unsupported {
        let def = &self.c.resolution.defs[def];
        let feature = format!(
            "`{}`s whose number types have different limits (spec 2.1), where {what} would check them,",
            def.name
        );
        self.unsupported(feature, def.span.unwrap_or(ast::Span::new(0, 0)))
    }

    /// What a value of type `t`, of generic type `owner`, gives `owner`'s
    /// type parameters.
    pub(crate) fn owner_wholes(&self, owner: DefId, t: &Ty) -> Wholes {
        // Asked of most expressions, and few have any.
        if !self.holds_whole(t, true) {
            return Wholes::new();
        }
        let Ty::Adt(def, args) = substitute(t, &self.wholes) else {
            return Wholes::new();
        };
        if def != owner {
            return Wholes::new();
        }
        let args = self.type_generics(owner).into_iter().zip(args);
        args.filter(|(_, t)| self.holds_whole(t, true)).collect()
    }
}

/// The types of the fields of each record and union of the program.
fn fields_of(c: &kavach_driver::Compiled) -> HashMap<DefId, Vec<Ty>> {
    let mut out: HashMap<DefId, Vec<Ty>> = HashMap::new();
    // In one order, so that each build makes the types in the same one.
    let mut all: Vec<_> = c.field_types.iter().collect();
    all.sort_by_key(|(k, _)| *k);
    for ((d, _), t) in all {
        let owner = match c.resolution.defs[*d].kind {
            DefKind::Variant { of } => of,
            _ => *d,
        };
        out.entry(owner).or_default().push(t.clone());
    }
    out
}

/// Whether functions `a` and `b`, copies of one, do the same: their code
/// is the same but for calls of two functions that are alike too. `met`
/// holds the pairs being compared.
fn alike(
    functions: &[ir::Function],
    a: FuncId,
    b: FuncId,
    met: &mut HashSet<(FuncId, FuncId)>,
) -> bool {
    if a == b || !met.insert((a, b)) {
        return true;
    }
    let text = |f: FuncId| {
        let f = &functions[f as usize];
        format!("{:?}", (&f.params, f.ret, &f.locals, &f.body, f.fails))
    };
    let (x, y) = (text(a), text(b));
    let (xs, ys): (Vec<&str>, Vec<&str>) = (x.split("Call(").collect(), y.split("Call(").collect());
    // `12, [...`: what follows `Call(`.
    let called = |t: &'_ str| {
        let (f, rest) = t.split_once(',')?;
        Some((f.parse::<FuncId>().ok()?, rest.to_string()))
    };
    xs.len() == ys.len()
        && xs.iter().zip(&ys).all(|(x, y)| {
            x == y
                || match (called(x), called(y)) {
                    (Some((f, x)), Some((g, y))) => x == y && alike(functions, f, g, met),
                    _ => false,
                }
        })
}
