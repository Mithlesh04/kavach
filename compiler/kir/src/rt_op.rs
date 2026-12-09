// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Built-in operations, carried out by the run-time library (`kv_rt`).

mod codes;
mod groups;
mod never_panic;

// `RtOp` and `RtOp::ALL`, made by `build.rs` from the op lists in
// `rt_op/ops/`, one file per family.
include!(concat!(env!("OUT_DIR"), "/rt_op.rs"));

impl RtOp {
    /// A kernel's subgroup calls (spec 15.8), numbered for `GpuSubgroup`
    /// by their place here.
    pub const SUBGROUP_CALLS: [&'static str; 6] = [
        "subgroup_add",
        "subgroup_exclusive_add",
        "subgroup_min",
        "subgroup_max",
        "subgroup_all",
        "subgroup_any",
    ];
}
