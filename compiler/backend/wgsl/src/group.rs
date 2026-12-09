// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! An unsafe kernel, run in groups (spec 15.9): its `Group`, its group
//! memory and its barriers in WGSL. The kernel's header says `// group`,
//! and its group's size is the constant `group_size`, which the runtime
//! sets to the size `gpu.run` gives before it builds the pipeline
//! (`runtime/gpu/src/run.rs`); the size is also the first of the values
//! in `info`. Its `main` runs every number of every group: a whole group
//! past `n` returns at once, which keeps each group's barriers reached by
//! all of its numbers. Group memory is a `var<workgroup>` of 32-bit
//! words, read and set as a list is (`kernel.rs`). The checks that end a
//! stopped number early are left out, as a number that left early would
//! leave its group waiting at the next barrier.

use crate::expr::{Body, Writer};
use crate::kernel::List;
use crate::prelude::wgsl_type;
use kavach_kir::{Expr, ExprKind as K, Program, RtOp, Shape, Stmt, Type};

/// The line the runtime finds to set the group's size.
pub(crate) const SIZE_LINE: &str = "const group_size: u32 = 256u;";

/// Whether `t` is `std.gpu`'s `Group`, which a kernel run in groups takes
/// second.
pub(crate) fn is_group(program: &Program, t: Type) -> bool {
    let Type::Ref(id) = t else { return false };
    matches!(program.shapes.get(id as usize), Some(Shape::Record { name, .. }) if name == "Group")
}

/// The `Group` a number of the kernel is given: its place and the size.
pub(crate) fn group_value(w: &mut Writer<'_>, t: Type) -> Option<String> {
    Some(format!("{}(i32(local), i32(group_size))", w.name_of(t)?))
}

/// The `main` of a kernel run in groups, calling `call`.
pub(crate) fn group_main(call: &str) -> String {
    format!(
        "{SIZE_LINE}\n@compute @workgroup_size(group_size)\nfn main(@builtin(workgroup_id) group: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>, @builtin(local_invocation_index) local: u32) {{\n    let first = (group.x + group.y * groups.x) * group_size;\n    if (first >= info[0].x) {{ return; }}\n    let i = first + local;\n    {call};\n}}\n"
    )
}

/// The declaration of list `k` when it is group memory.
pub(crate) fn memory(l: &List, k: usize) -> Option<String> {
    let n = l.group?;
    Some(format!(
        "var<workgroup> b{k}: array<u32, {}>;\n",
        n * l.words.len()
    ))
}

/// Group memory of `n` items, `gpu.group_memory<T>(n)`, as lowering
/// writes it: `GpuGroupTake` of its slot with its size.
fn memory_size(v: &Expr) -> Option<usize> {
    match &v.kind {
        K::Rt(RtOp::GpuGroupTake, args) => match args.get(2).map(|a| &a.kind) {
            Some(K::Int(n)) if *n > 0 => usize::try_from(*n).ok(),
            _ => None,
        },
        _ => None,
    }
}

/// The lines of the function `code` without the checks that end a
/// stopped number early.
pub(crate) fn without_early_ends(code: &str) -> String {
    (code.lines())
        .filter(|l| !l.trim_start().starts_with("if (halted) { return"))
        .map(|l| format!("{l}\n"))
        .collect()
}

impl<'p> Body<'p> {
    /// In a kernel run in groups: a barrier, and what the CPU hands from
    /// number to number, which the GPU doesn't; `None` for anything else.
    pub(crate) fn group_expr(&mut self, e: &Expr) -> Option<String> {
        match &e.kind {
            K::Rt(RtOp::GpuBarrier, _) => {
                self.line("storageBarrier();");
                self.line("workgroupBarrier();");
            }
            K::Rt(RtOp::GpuGroupGive, _) => {}
            K::Assign(_, v) if matches!(v.kind, K::Rt(RtOp::GpuGroupTake, _)) => {}
            _ => return None,
        }
        Some(String::new())
    }

    /// `let part = gpu.group_memory<T>(n)`: group memory, a list of the
    /// kernel's from here on. `None` for any other statement.
    pub(crate) fn group_stmt(&mut self, w: &mut Writer<'p>, s: &Stmt) -> Option<Option<()>> {
        let Stmt::Let(l, v) = s else { return None };
        let n = memory_size(v)?;
        Some((|| {
            let Type::Ref(id) = v.ty else { return None };
            let Some(Shape::List(item)) = self.program.shapes.get(id as usize) else {
                return None;
            };
            let item = *item;
            let words = match wgsl_type(item) {
                Some(_) => vec![item],
                None => crate::struct_fields(self.program, item)?,
            };
            self.lists.insert(*l, w.lists.len());
            w.lists.push(List {
                words,
                item,
                written: false,
                atomic: false,
                group: Some(n),
            });
            Some(())
        })())
    }
}
