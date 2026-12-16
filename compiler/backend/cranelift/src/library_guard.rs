// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The exported C function of a library function that can fail (spec
//! 10.10, decision 0221), as the LLVM backend makes it
//! (`llvm/src/library_guard.rs`): it keeps its arguments, and room for
//! the value and the error, in a record on its stack, and runs a body
//! function through the runtime's `kv_lib_guard`, which catches a panic
//! as a task's start does. So a panic unwinds through Kavach's frames
//! only, and C gets `<PACKAGE>_PANICKED` (-1).

use crate::abi::{cl_type, signature};
use crate::library::{runtime, text_in};
use cranelift_codegen::ir::{
    AbiParam, FuncRef, InstBuilder, MemFlags, StackSlotData, StackSlotKind, Value, types,
};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_module::{FuncId, Linkage, Module};
use cranelift_object::ObjectModule;
use kavach_kir::{Program, Type};

/// The parameters of program function `i`, which its record holds first,
/// eight bytes each; then its value and its error.
fn params(program: &Program, i: usize) -> Vec<Type> {
    let f = &program.functions[i];
    f.params.iter().map(|p| f.locals[*p as usize]).collect()
}

/// The body function of export `name`: takes the record's address.
fn declare(module: &mut ObjectModule, name: &str) -> Result<FuncId, String> {
    let mut sig = module.make_signature();
    sig.params.push(AbiParam::new(types::I64));
    module
        .declare_function(&format!("{name}.body"), Linkage::Local, &sig)
        .map_err(|e| e.to_string())
}

/// Defines `<name>.body(record)`: calls program function `i` with the
/// record's arguments, and writes the value and the error back into it.
pub(crate) fn body(
    module: &mut ObjectModule,
    program: &Program,
    i: usize,
    name: &str,
    unwinds: &mut crate::unwind::Unwinds,
) -> Result<(), String> {
    let (f, params) = (&program.functions[i], params(program, i));
    let body = declare(module, name)?;
    let inner_sig = signature(module, &params, f.ret, true);
    let inner = module
        .declare_function(&format!("kv_fn_{i}"), Linkage::Local, &inner_sig)
        .map_err(|e| e.to_string())?;
    let mut ctx = module.make_context();
    ctx.func.signature.call_conv = module.isa().default_call_conv();
    ctx.func.signature.params.push(AbiParam::new(types::I64));
    let mut fctx = FunctionBuilderContext::new();
    let mut b = FunctionBuilder::new(&mut ctx.func, &mut fctx);
    let block = b.create_block();
    b.append_block_params_for_function_params(block);
    b.switch_to_block(block);
    let record = b.block_params(block)[0];
    let mut args: Vec<Value> = (params.iter().enumerate())
        .map(|(k, t)| {
            let t = cl_type(*t).unwrap_or(types::I64);
            b.ins().load(t, MemFlags::trusted(), record, 8 * k as i32)
        })
        .collect();
    text_in(module, program, &mut b, &params, &mut args)?;
    let inner = module.declare_func_in_func(inner, b.func);
    let call = b.ins().call(inner, &args);
    for (k, v) in b.inst_results(call).to_vec().into_iter().enumerate() {
        let at = 8 * (params.len() + k) as i32;
        b.ins().store(MemFlags::trusted(), v, record, at);
    }
    b.ins().return_(&[]);
    b.seal_all_blocks();
    b.finalize();
    module
        .define_function(body, &mut ctx)
        .map_err(|e| format!("{name}.body: {e:?}"))?;
    if let Some(code) = ctx.compiled_code() {
        unwinds.add(module.isa(), body, code, &[]);
    }
    Ok(())
}

/// In the export itself: program function `i`, run through its body with
/// `args`. Its results, the value (if it has one) and the error; after a
/// panic, the export leaves and returns -1.
pub(crate) fn call(
    module: &mut ObjectModule,
    b: &mut FunctionBuilder,
    program: &Program,
    (i, name): (usize, &str),
    args: &[Value],
    leave: FuncRef,
) -> Result<Vec<Value>, String> {
    let size = 8 * (args.len() as u32 + 2);
    let record = StackSlotData::new(StackSlotKind::ExplicitSlot, size, 3);
    let record = b.create_sized_stack_slot(record);
    for (k, v) in args.iter().enumerate() {
        b.ins().stack_store(*v, record, 8 * k as i32);
    }
    let body = declare(module, name)?;
    let body = module.declare_func_in_func(body, b.func);
    let body = b.ins().func_addr(types::I64, body);
    let at = b.ins().stack_addr(types::I64, record, 0);
    let guard = runtime(module, "kv_lib_guard", 2, true)?;
    let guard = module.declare_func_in_func(guard, b.func);
    let call = b.ins().call(guard, &[body, at]);
    let panicked = b.inst_results(call)[0];
    // The runtime gives an `i32`: its upper half is not set.
    let panicked = b.ins().ireduce(types::I32, panicked);
    let (caught, went) = (b.create_block(), b.create_block());
    b.ins().brif(panicked, caught, &[], went, &[]);
    b.switch_to_block(caught);
    b.ins().call(leave, &[]);
    let code = b.ins().iconst(types::I32, -1);
    b.ins().return_(&[code]);
    b.switch_to_block(went);
    let ret = cl_type(program.functions[i].ret);
    Ok((ret.into_iter().chain([types::I64]).enumerate())
        .map(|(k, t)| b.ins().stack_load(t, record, 8 * (args.len() + k) as i32))
        .collect())
}
