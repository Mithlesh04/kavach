// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What of C a program needs that no library loaded here has:
//! `kavach run --native` says so before running, instead of crashing
//! (spec 10.7).

use kavach_kir::{ExprKind, Program, RtOp};
use kavach_runtime_native::system_symbol;

/// Fails when `kavach run --native` can't find a C function or variable
/// of `program`, and says which and what to do.
pub(crate) fn check(program: &Program) -> Result<(), String> {
    for f in &program.functions {
        let Some(library) = f.external.as_deref() else {
            continue;
        };
        if system_symbol(&f.name).is_some() {
            continue;
        }
        let why = if library != "c" && library != "m" {
            format!("it is in the library `{library}`, which isn't loaded")
        } else if cfg!(windows) {
            "Windows' C library has it only in its headers".to_string()
        } else {
            "the system's C library has no such function".to_string()
        };
        return Err(format!(
            "the C function `{}` can't be called by `kavach run --native` here: {why}. `kavach build` links it (spec 10.7)",
            f.name
        ));
    }
    match missing_variable(program) {
        Some(name) => Err(format!(
            "the C variable `{name}` isn't in any library `kavach run --native` has loaded; `kavach build` links its library (spec 10.7)"
        )),
        None => Ok(()),
    }
}

/// The first C variable the program reads that no library loaded here
/// has.
fn missing_variable(program: &Program) -> Option<String> {
    let mut missing = None;
    for f in &program.functions {
        kavach_kir::walk::any_in_block(&f.body, &mut |e| {
            if let ExprKind::Rt(RtOp::CVariable, args) = &e.kind
                && let Some(ExprKind::Str(name)) = args.first().map(|a| &a.kind)
                && system_symbol(name).is_none()
            {
                missing = Some(name.clone());
            }
            missing.is_some()
        });
    }
    missing
}
