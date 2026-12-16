// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Unwind tables for code the JIT makes (`kavach run --native`; decision
//! 0065, step 3), as `unwind.rs` writes them into object files: so a
//! panic unwinds through compiled Kavach code to the start of its task.
//! The JIT knows each function's address only once its code is placed,
//! so the tables are built then, and the runtime hands them to the system
//! (`runtime/native/src/unwind_tables.rs`).
//!
//! On Windows a function table holds 32-bit offsets from one base, to the
//! code and to its unwind codes, so the codes go into a data object the
//! JIT places beside the code. If the two land too far apart, nothing is
//! registered, and a panic in that program ends it, as before.

use crate::unwind::{Frame, Unwinds, Unwound};
use cranelift_codegen::isa::TargetIsa;
use cranelift_codegen::isa::unwind::UnwindInfo;
use cranelift_jit::JITModule;
use cranelift_module::{DataDescription, DataId, Linkage, Module};
use gimli::write::{Address, EhFrame, EndianVec, FrameTable};
use kavach_runtime_native as runtime;
use kavach_runtime_native::unwind_tables::{self, RuntimeFunction};

/// What is made before the code is placed, on Windows.
pub(crate) struct Prepared(Option<Codes>);

/// The data object holding every function's unwind codes, where each one
/// starts, the object's length, and where the handler's address goes.
struct Codes {
    id: DataId,
    starts: Vec<u32>,
    length: u64,
    handled: Vec<u64>,
}

/// Before `finalize_definitions`: the unwind codes of Windows functions,
/// in one data object of `module`.
pub(crate) fn prepare(module: &mut JITModule, unwinds: &Unwinds) -> Result<Prepared, String> {
    let mut codes = Vec::new();
    let mut starts = Vec::new();
    let mut handled = Vec::new();
    for f in &unwinds.functions {
        let Some((bytes, handler)) = f.codes() else {
            return Ok(Prepared(None));
        };
        while codes.len() % 4 != 0 {
            codes.push(0);
        }
        starts.push(codes.len() as u32);
        handled.extend(handler.map(|at| codes.len() as u64 + at));
        codes.extend(bytes);
    }
    if starts.is_empty() {
        return Ok(Prepared(None));
    }
    let length = codes.len() as u64;
    // Written to once the code is placed: the handler's address.
    let writable = !handled.is_empty();
    let id = (module.declare_data("kv_unwind_codes", Linkage::Local, writable, false))
        .map_err(|e| e.to_string())?;
    let mut data = DataDescription::new();
    data.define(codes.into_boxed_slice());
    data.set_align(4);
    module.define_data(id, &data).map_err(|e| e.to_string())?;
    Ok(Prepared(Some(Codes {
        id,
        starts,
        length,
        handled,
    })))
}

/// After `finalize_definitions`: registers the tables of every function.
pub(crate) fn register(
    module: &JITModule,
    isa: &dyn TargetIsa,
    unwinds: Unwinds,
    prepared: Prepared,
) {
    let at = |id| module.get_finalized_function(id) as u64;
    let handler = unwinds.handler.map(at);
    let placed: Vec<(u64, Unwound)> = (unwinds.functions.into_iter())
        .map(|f| (at(f.id), f))
        .collect();
    let registered = match prepared.0 {
        Some(codes) => windows(module, &codes, &placed, handler),
        None => system_v(isa, &placed, handler),
    };
    // A panic now frees what its task held: the leak check counts it.
    if registered && handler.is_some() {
        runtime::unwind_cleanup::frees_on_panic();
    }
}

/// `.eh_frame` with each function's absolute address, ended by a zero word.
/// The functions that hold something name the handler, and their places,
/// kept as long as the program runs.
fn system_v(isa: &dyn TargetIsa, placed: &[(u64, Unwound)], handler: Option<u64>) -> bool {
    let Some(mut cie) = isa.create_systemv_cie() else {
        return false;
    };
    let mut table = FrameTable::default();
    let plain = table.add_cie(cie.clone());
    let holding = handler.map(|at| {
        cie.personality = Some((gimli::DW_EH_PE_absptr, Address::Constant(at)));
        cie.lsda_encoding = Some(gimli::DW_EH_PE_absptr);
        table.add_cie(cie)
    });
    for (at, f) in placed {
        if let Frame::SystemV(UnwindInfo::SystemV(u)) = &f.frame {
            let mut fde = u.to_fde(Address::Constant(*at));
            match holding.filter(|_| !f.holds.is_empty()) {
                Some(cie) => {
                    let places = runtime::unwind_cleanup::kept(&f.held());
                    fde.lsda = Some(Address::Constant(places as u64));
                    table.add_fde(cie, fde);
                }
                None => {
                    table.add_fde(plain, fde);
                }
            }
        }
    }
    let mut eh = EhFrame(EndianVec::new(gimli::LittleEndian));
    if table.write_eh_frame(&mut eh).is_err() {
        return false;
    }
    let mut section = eh.0.into_vec();
    section.extend_from_slice(&[0; 4]);
    unwind_tables::register_eh_frame(section);
    true
}

/// A Windows function table: each function's start, end and unwind codes,
/// relative to the lowest of them; and the handler's address in the codes
/// of the functions that hold something. Whether the system took it.
fn windows(
    module: &JITModule,
    made: &Codes,
    placed: &[(u64, Unwound)],
    handler: Option<u64>,
) -> bool {
    let codes = module.get_finalized_data(made.id).0 as u64;
    let lowest = placed
        .iter()
        .map(|(at, ..)| *at)
        .chain([codes])
        .min()
        .unwrap_or(0);
    let highest = (placed.iter().map(|(at, f)| at + u64::from(f.size)))
        .chain([codes + made.length])
        .max()
        .unwrap_or(0);
    if highest - lowest > u64::from(u32::MAX) {
        return false;
    }
    let offset = |at: u64| (at - lowest) as u32;
    let mut table: Vec<RuntimeFunction> = (placed.iter().zip(&made.starts))
        .map(|((at, f), start)| RuntimeFunction {
            begin: offset(*at),
            end: offset(at + u64::from(f.size)),
            unwind: offset(codes) + start,
        })
        .collect();
    table.sort_by_key(|f| f.begin);
    let handled = handler.map(|h| {
        (
            offset(h),
            made.handled.iter().map(|at| codes + at).collect(),
        )
    });
    unwind_tables::add_function_table(table, lowest, handled)
}
