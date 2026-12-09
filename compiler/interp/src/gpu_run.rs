// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `gpu.run(f, n, …)` in the interpreter (spec 15.7): the `gpu kernel fn`
//! runs on the CPU once for each number from 0 to `n - 1`, in order, as it
//! does with no GPU. Each `inout` list is lent to the run, so the kernel
//! changes it in place, and goes back to its place at the end.

use crate::interp::Interp;
use crate::value::{Eval, Value};
use kavach_ast::{Arg, Expr, ExprKind};
use kavach_checker::Prim;

impl<'a> Interp<'a> {
    /// `gpu.run(…)` run; `None` for any other call.
    pub(crate) fn gpu_run(
        &mut self,
        e: &'a Expr,
        callee: &'a Expr,
        args: &'a [Arg],
    ) -> Option<Eval<'a>> {
        let ExprKind::Field { base, name, .. } = &callee.kind else {
            return None;
        };
        let ExprKind::Name(m) = &base.kind else {
            return None;
        };
        let module = self.c.resolution.uses.get(&m.span.start)?;
        if self.std_modules.get(module).map(String::as_str) != Some("gpu") {
            return None;
        }
        match name.name.as_str() {
            "run" => Some(self.run_kernel(e, args)),
            "atomic_add" | "atomic_min" | "atomic_max" | "compare_exchange" => {
                Some(self.atomic(e, &name.name, args))
            }
            n if kavach_kir::RtOp::SUBGROUP_CALLS.contains(&n) => Some(self.subgroup(e, n, args)),
            "barrier" => Some(Ok(Value::Unit)),
            "group_memory" => Some(Ok(self.group_memory(e, args))),
            _ => None,
        }
    }

    /// `gpu.atomic_add(xs[j], v)` and the like (spec 15.7): on the CPU,
    /// where a kernel's numbers run one after another, the item is read,
    /// set, and its old value given; `compare_exchange` gives whether it
    /// set it too.
    fn atomic(&mut self, e: &'a Expr, name: &str, args: &'a [Arg]) -> Eval<'a> {
        let span = e.span;
        let Some(item) = args.first() else {
            return Err(self.panic("an atomic takes an item first", span));
        };
        let place = self.place(&item.value, span)?;
        let mut values = Vec::new();
        for a in &args[1..] {
            values.push(self.eval(&a.value)?);
        }
        let old = self.read_place(&place, &item.value)?;
        // On `Int`s and `UInt64`s, behind the GPU's 64-bit atomics (15.8).
        if matches!(old, Value::Int(_, Prim::Int | Prim::UInt64)) && !gpu_has(1) {
            let why = kavach_runtime_core::gpu_feature_panic(name, "atomics64");
            return Err(self.panic(&why, span));
        }
        let int = |v: &Value<'a>| match v {
            Value::Int(n, _) => *n,
            _ => 0,
        };
        let (new, given) = match (name, &values[..]) {
            ("atomic_add", [v]) => {
                let sum = self.arith(kavach_ast::BinaryOp::Add, old.clone(), v.clone(), span)?;
                (sum, old.clone())
            }
            ("atomic_min", [v]) if int(v) < int(&old) => (v.clone(), old.clone()),
            ("atomic_max", [v]) if int(v) > int(&old) => (v.clone(), old.clone()),
            ("compare_exchange", [expected, new]) => {
                let same = int(expected) == int(&old);
                let set = if same { new.clone() } else { old.clone() };
                (set, Value::Tuple(vec![old.clone(), Value::Bool(same)]))
            }
            _ => (old.clone(), old.clone()),
        };
        self.store(&place, new, span)?;
        Ok(given)
    }

    /// `gpu.subgroup_add(x)` and its kin (spec 15.8): on the CPU each
    /// number is a subgroup of one, so `x`, or 0 for an exclusive sum; a
    /// panic when the program's GPU has no subgroups.
    fn subgroup(&mut self, e: &'a Expr, name: &str, args: &'a [Arg]) -> Eval<'a> {
        let Some(x) = args.first() else {
            return Err(self.panic("a subgroup call takes a value", e.span));
        };
        let x = self.eval(&x.value)?;
        if !gpu_has(0) {
            let why = kavach_runtime_core::gpu_feature_panic(name, "subgroups");
            return Err(self.panic(&why, e.span));
        }
        Ok(match (name, x) {
            ("subgroup_exclusive_add", Value::Int(_, p)) => Value::Int(0, p),
            (_, x) => x,
        })
    }

    /// `xs.len()` in a kernel, which is an `Int32` there (spec 15.7):
    /// `v`, the length, as one; any other method's value as it is.
    pub(crate) fn kernel_len(&self, e: &Expr, name: &str, v: Value<'a>) -> Value<'a> {
        let int32 = Some(&kavach_checker::Ty::Prim(Prim::Int32));
        match v {
            Value::Int(n, Prim::Int)
                if name == "len" && self.c.expr_types.get(&(e.span.start, e.span.end)) == int32 =>
            {
                Value::Int(n, Prim::Int32)
            }
            v => v,
        }
    }

    fn run_kernel(&mut self, e: &'a Expr, args: &'a [Arg]) -> Eval<'a> {
        let span = e.span;
        let f = match args.first().map(|a| &a.value.kind) {
            Some(ExprKind::Name(id)) => (self.c.resolution.uses.get(&id.span.start))
                .and_then(|d| self.fns.get(d))
                .copied(),
            _ => None,
        };
        let (Some(f), Some(n)) = (f, args.get(1)) else {
            return Err(self.panic("`gpu.run` takes a `gpu kernel fn`", span));
        };
        let n = match self.eval(&n.value)? {
            Value::Int(n, _) => n,
            _ => -1,
        };
        if !(0..=i128::from(i32::MAX)).contains(&n) {
            return Err(self.panic(kavach_runtime_core::GPU_RUN_COUNT, span));
        }
        // The other arguments, worked out once, in order, each with its
        // parameter's name; an `inout` list leaves its place for the run.
        let params: Vec<&'a kavach_ast::Param> = (f.params.iter())
            .filter(|p| p.name.name != "self")
            .collect();
        let first = params.first().map_or("", |p| p.name.name.as_str());
        let mut values: Vec<(&'a str, Value<'a>)> = vec![(first, Value::Unit)];
        let mut lent = Vec::new();
        // An unsafe kernel takes its group second; `group:`, last, its size.
        let (mut k, mut group) = (1 + usize::from(f.is_unsafe), None);
        for a in args.iter().skip(2) {
            let p = match &a.name {
                Some(name) if name.name == "group" && f.is_unsafe => {
                    group = Some(self.eval(&a.value)?);
                    continue;
                }
                Some(name) => params.iter().find(|p| p.name.name == name.name),
                None => params.get(k),
            };
            k += usize::from(a.name.is_none());
            let Some(p) = p else { continue };
            let value = match p.is_inout {
                true => {
                    let place = self.place(&a.value, span)?;
                    let v = self.read_place(&place, &a.value)?;
                    self.store(&place, Value::Unit, span)?;
                    lent.push((values.len(), place));
                    v
                }
                false => self.eval(&a.value)?,
            };
            values.push((p.name.name.as_str(), value));
        }
        if let Some(size) = group {
            self.run_groups(f, &mut values, (n, size), span)?;
        }
        for i in (0..n).filter(|_| !f.is_unsafe) {
            values[0].1 = Value::Int(i, Prim::Int32);
            let given = (values.iter_mut().enumerate())
                .map(|(k, (name, v))| {
                    let v = match lent.iter().any(|(at, _)| *at == k) {
                        true => std::mem::replace(v, Value::Unit),
                        false => v.clone(),
                    };
                    (Some(*name), v)
                })
                .collect();
            self.call_fn(f, None, given, span)?;
            // Each `inout` list as the run left it, for the next number.
            for (name, _, v) in std::mem::take(&mut self.inout_out) {
                if let Some(slot) = values.iter_mut().find(|(n, _)| *n == name) {
                    slot.1 = v;
                }
            }
        }
        for (at, place) in lent {
            let v = std::mem::replace(&mut values[at].1, Value::Unit);
            self.store(&place, v, span)?;
        }
        Ok(Value::Unit)
    }
}

/// Whether the program's GPU has feature `k` of `GpuFeatures` (spec
/// 15.8): none in a build without the system's parts.
fn gpu_has(k: usize) -> bool {
    #[cfg(feature = "system")]
    let flags = kavach_runtime_gpu::features::features();
    #[cfg(not(feature = "system"))]
    let flags: Vec<i64> = Vec::new();
    flags.get(k) == Some(&1)
}
