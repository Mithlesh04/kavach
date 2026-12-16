// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A kernel's subgroup calls (spec 15.8) as WGSL's own: `subgroupAdd`
//! and its kin. A kernel that makes one says so in its header, `// needs
//! subgroups`, so the runtime runs it only on a GPU that has them.
//!
//! A sum is checked as `+` is, though the GPU's wraps: it adds each
//! number's high and low 16 bits apart, which can't overflow in a
//! subgroup of at most 128, and stops the item when their total doesn't
//! fit.

use crate::expr::{Body, Writer};
use kavach_kir::{Expr, ExprKind as K, Type};

/// The header line of a kernel that makes subgroup calls.
pub(crate) const NEEDS: &str = "// needs subgroups";

/// The functions that put a sum's two halves together, or stop the item
/// with `code` when it doesn't fit.
pub(crate) const HELPERS: &str = "fn sg_sum_i(hi: i32, lo: i32, code: u32, line: u32) -> i32 {
    let h = hi + (lo >> 16u);
    if (h < -32768 || h > 32767) { halt(code, 0u, 0u, line); return 0; }
    return (h << 16u) | (lo & 0xffff);
}
fn sg_sum_u(hi: u32, lo: u32, code: u32, line: u32) -> u32 {
    let h = hi + (lo >> 16u);
    if (h > 65535u) { halt(code, 0u, 0u, line); return 0u; }
    return (h << 16u) | (lo & 0xffffu);
}
";

impl<'p> Body<'p> {
    /// `GpuSubgroup(x, which)` in a kernel's own function: call `which`
    /// of `RtOp::SUBGROUP_CALLS` on `x`. `None` anywhere else.
    pub(crate) fn subgroup(
        &mut self,
        w: &mut Writer<'p>,
        e: &Expr,
        args: &[Expr],
    ) -> Option<String> {
        let [x, which] = args else {
            return None;
        };
        let K::Int(which) = which.kind else {
            return None;
        };
        if !self.kernel {
            return None;
        }
        let v = self.expr(w, x)?;
        w.subgroups = true;
        Some(match (which, x.ty) {
            (0 | 1, Type::I32 | Type::U32) => {
                // `x` is read twice: once into a temporary.
                let t = self.temp(x.ty)?;
                self.line(&format!("{t} = {v};"));
                let (f, mask, name) = match x.ty {
                    Type::I32 => ("sg_sum_i", "0xffff", "Int32"),
                    _ => ("sg_sum_u", "0xffffu", "UInt32"),
                };
                let add = if which == 0 {
                    "subgroupAdd"
                } else {
                    "subgroupExclusiveAdd"
                };
                w.panics.push(format!(
                    "integer overflow: a subgroup's sum doesn't fit in {name}"
                ));
                let code = 99 + w.panics.len();
                format!(
                    "{f}({add}({t} >> 16u), {add}({t} & {mask}), {code}u, {}u)",
                    self.program.written(e.line)
                )
            }
            (2, Type::I32 | Type::U32) => format!("subgroupMin({v})"),
            (3, Type::I32 | Type::U32) => format!("subgroupMax({v})"),
            (4, Type::Bool) => format!("subgroupAll({v})"),
            (5, Type::Bool) => format!("subgroupAny({v})"),
            _ => return None,
        })
    }
}
