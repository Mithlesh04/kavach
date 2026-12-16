// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach build --lib` (decision 0026): the program's functions in an
//! object file with one exported C function per export, each in front of
//! the Kavach function: it sets up the runtime (`kv_lib_enter`), turns C
//! text into Kavach text, calls it, turns a text result into C text, and
//! writes out what it printed (`kv_lib_leave`). A function that can fail
//! returns its error's number instead, its value through one more
//! parameter (`kv_lib_error`), and a panic in it is an error too
//! (`library_guard.rs`). Records C passes by value come and go as
//! the export's descriptor says (`c_abi::export_descriptor`, decision
//! 0228). With `free` and `last_error`, the object is linked into a
//! shared library.

use crate::abi::signature;
use crate::blobs::place_text;
use crate::{compile, new_isa};
use cranelift_codegen::ir::{
    AbiParam, ArgumentPurpose, InstBuilder, MemFlags, StackSlotData, StackSlotKind, Value, types,
};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_module::{DataId, Linkage, Module, default_libcall_names};
use cranelift_object::{ObjectBuilder, ObjectModule};
use kavach_kir::c_abi::Part;
use kavach_kir::{Program, Shape, Type, encode_shapes};
use kavach_link as link;
use kavach_runtime_native::rt::type_code;
use std::path::Path;

/// Compiles `program` and writes the shared library `out`, exporting
/// `program.exports` under their C names, `free_name`, which frees text
/// the library gave, and `last_error_name`, which gives the last error.
pub fn build_library(
    program: &Program,
    out: &Path,
    free_name: &str,
    last_error_name: &str,
) -> Result<(), String> {
    // A shared library on Linux and macOS is position-independent.
    let isa = new_isa(!cfg!(windows), false)?;
    let builder = ObjectBuilder::new(isa.clone(), "kavach_library", default_libcall_names())
        .map_err(|e| e.to_string())?;
    let mut module = ObjectModule::new(builder);
    // A library runs no `main`, which starts the workers (spec 9.8).
    let mut unwinds = crate::unwind::Unwinds::default();
    compile(&mut module, program, false, Some(&mut unwinds), false)?;
    let path = place_text(&mut module, &program.path);
    let shapes_text = encode_shapes(&program.shapes);
    let shapes = place_text(&mut module, &shapes_text);
    let texts = [(path, program.path.len()), (shapes, shapes_text.len())];
    for (id, name, shape) in &program.exports {
        if program.functions[*id as usize].fails {
            crate::library_guard::body(&mut module, program, *id as usize, name, &mut unwinds)?;
        }
        export(&mut module, program, (*id as usize, name, shape), texts)?;
    }
    pass_on(&mut module, free_name, "kv_lib_free", (1, false))?;
    pass_on(&mut module, last_error_name, "kv_lib_last_error", (0, true))?;
    let mut product = module.finish();
    crate::unwind::write(&mut product, &*isa, unwinds)?;
    let bytes = product.emit().map_err(|e| e.to_string())?;

    let dir = link::build_folder("kavach-lib");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let object = dir.join(if cfg!(windows) {
        "library.obj"
    } else {
        "library.o"
    });
    std::fs::write(&object, bytes).map_err(|e| e.to_string())?;
    let mut libs: Vec<String> = program
        .functions
        .iter()
        .filter_map(|f| f.external.clone())
        .collect();
    libs.sort();
    libs.dedup();
    let mut names: Vec<&str> = (program.exports.iter())
        .map(|(_, n, _)| n.as_str())
        .collect();
    names.push(free_name);
    names.push(last_error_name);
    let linked = link::link_library(&object, out, &names, &libs);
    let _ = std::fs::remove_dir_all(&dir);
    linked
}

/// The exported C function `name` in front of program function `i`,
/// whose records C passes as `shape` says.
fn export(
    module: &mut ObjectModule,
    program: &Program,
    (i, name, shape): (usize, &str, &str),
    texts: [(DataId, usize); 2],
) -> Result<(), String> {
    let f = &program.functions[i];
    let params: Vec<_> = f.params.iter().map(|p| f.locals[*p as usize]).collect();
    let (parts, words) = words(shape, params.len());
    // The Kavach function follows the C calling convention already. One
    // that can fail also returns its error; the C function returns the
    // error's number instead, and the value through one more parameter.
    let inner_sig = signature(module, &params, f.ret, f.fails);
    let inner = module
        .declare_function(&format!("kv_fn_{i}"), Linkage::Local, &inner_sig)
        .map_err(|e| e.to_string())?;
    let mut sig = c_side(module, &params, f.ret, &words, &parts);
    if f.fails {
        if f.ret != Type::Unit {
            sig.params.push(AbiParam::new(types::I64));
        }
        sig.returns = vec![AbiParam::new(types::I32)];
    }
    let outer = module
        .declare_function(name, Linkage::Export, &sig)
        .map_err(|e| e.to_string())?;
    let mut enter_sig = module.make_signature();
    enter_sig.params.extend([AbiParam::new(types::I64); 4]);
    let enter = module
        .declare_function("kv_lib_enter", Linkage::Import, &enter_sig)
        .map_err(|e| e.to_string())?;
    let leave_sig = module.make_signature();
    let leave = module
        .declare_function("kv_lib_leave", Linkage::Import, &leave_sig)
        .map_err(|e| e.to_string())?;

    let mut ctx = module.make_context();
    ctx.func.signature = sig;
    let mut fctx = FunctionBuilderContext::new();
    let mut b = FunctionBuilder::new(&mut ctx.func, &mut fctx);
    let block = b.create_block();
    b.append_block_params_for_function_params(block);
    b.switch_to_block(block);
    let mut given = b.block_params(block).to_vec().into_iter();
    let mut out = None;
    let mut args = Vec::new();
    for w in &words {
        if let Some(size) = w.strip_prefix('m') {
            // Room for the record the function gives, read back in parts.
            let size = size.parse().unwrap_or(16);
            let slot = StackSlotData::new(StackSlotKind::ExplicitSlot, size, 4);
            let slot = b.create_sized_stack_slot(slot);
            let at = b.ins().stack_addr(types::I64, slot, 0);
            out = Some(at);
            args.push(at);
        } else {
            args.extend(given.next());
        }
    }
    args.extend(given);
    let result_at = (f.fails && f.ret != Type::Unit)
        .then(|| args.pop())
        .flatten();
    let mut setup = Vec::new();
    for (id, len) in texts {
        let gv = module.declare_data_in_func(id, b.func);
        setup.push(b.ins().symbol_value(types::I64, gv));
        setup.push(b.ins().iconst(types::I64, len as i64));
    }
    let enter = module.declare_func_in_func(enter, b.func);
    b.ins().call(enter, &setup);
    let leave = module.declare_func_in_func(leave, b.func);
    let is_text = |t: Type| is_text(program, t);
    let mut results = match f.fails {
        // Through its body, so a panic in it comes back as an error.
        true => crate::library_guard::call(module, &mut b, program, (i, name), &args, leave)?,
        false => {
            text_in(module, program, &mut b, &params, &mut args)?;
            let inner = module.declare_func_in_func(inner, b.func);
            let call = b.ins().call(inner, &args);
            b.inst_results(call).to_vec()
        }
    };
    let error = if f.fails { results.pop() } else { None };
    if let Some(error) = error {
        // Failed: the error's number, from the runtime, which keeps its
        // text for `last_error`.
        let (failed, done) = (b.create_block(), b.create_block());
        b.ins().brif(error, failed, &[], done, &[]);
        b.switch_to_block(failed);
        let to_code = runtime(module, "kv_lib_error", 1, true)?;
        let to_code = module.declare_func_in_func(to_code, b.func);
        let call = b.ins().call(to_code, &[error]);
        let code = b.inst_results(call)[0];
        let code = b.ins().ireduce(types::I32, code);
        b.ins().call(leave, &[]);
        b.ins().return_(&[code]);
        b.switch_to_block(done);
    }
    if is_text(f.ret) {
        let text_out = runtime(module, "kv_lib_text_out", 1, true)?;
        let text_out = module.declare_func_in_func(text_out, b.func);
        let call = b.ins().call(text_out, &results);
        results = b.inst_results(call).to_vec();
    }
    if let (Some(at), Some(value)) = (result_at, results.first().copied()) {
        // The value goes where `result` points, unless it is null; text
        // nobody takes is freed.
        let (store, skip, done) = (b.create_block(), b.create_block(), b.create_block());
        b.ins().brif(at, store, &[], skip, &[]);
        b.switch_to_block(store);
        b.ins().store(MemFlags::new(), value, at, 0);
        b.ins().jump(done, &[]);
        b.switch_to_block(skip);
        if is_text(f.ret) {
            let free = runtime(module, "kv_lib_free", 1, false)?;
            let free = module.declare_func_in_func(free, b.func);
            b.ins().call(free, &[value]);
        }
        b.ins().jump(done, &[]);
        b.switch_to_block(done);
    }
    if let Some(out) = out {
        results = (Part::offsets(&parts).into_iter())
            .map(|(p, offset)| {
                let t = crate::abi::cl_type(p.ty()).unwrap_or(types::I64);
                b.ins().load(t, MemFlags::trusted(), out, offset as i32)
            })
            .collect();
    }
    b.ins().call(leave, &[]);
    if f.fails {
        let ok = b.ins().iconst(types::I32, 0);
        results = vec![ok];
    }
    b.ins().return_(&results);
    b.seal_all_blocks();
    b.finalize();
    module
        .define_function(outer, &mut ctx)
        .map_err(|e| format!("{name}: {e:?}"))
}

/// Whether `t` is text.
fn is_text(program: &Program, t: Type) -> bool {
    matches!(t, Type::Ref(id) if program.shapes.get(id as usize) == Some(&Shape::Str))
}

/// C text in: a new Kavach text in place of each C text among `args`,
/// which the function they are for owns.
pub(crate) fn text_in(
    module: &mut ObjectModule,
    program: &Program,
    b: &mut FunctionBuilder,
    params: &[Type],
    args: &mut [Value],
) -> Result<(), String> {
    for (arg, t) in args.iter_mut().zip(params) {
        if is_text(program, *t) {
            let text_in = runtime(module, "kv_lib_text_in", 2, true)?;
            let text_in = module.declare_func_in_func(text_in, b.func);
            let code = b.ins().iconst(types::I64, type_code(*t));
            let call = b.ins().call(text_in, &[*arg, code]);
            *arg = b.inst_results(call)[0];
        }
    }
    Ok(())
}

/// The parts of the record result an export gives back (none when it
/// gives its function's own value), and one word per parameter of the
/// function, from its descriptor (`c_abi::export_descriptor`).
fn words(shape: &str, params: usize) -> (Vec<Part>, Vec<String>) {
    let Some((result, words)) = shape.split_once('|') else {
        return (Vec::new(), vec!["n".into(); params]);
    };
    let parts = result.chars().filter_map(Part::from_letter).collect();
    let words = words.split(',').filter(|w| !w.is_empty());
    (parts, words.map(str::to_string).collect())
}

/// The signature C calls an export with: its parameters as `words` say,
/// and its result, or the `parts` of the record it gives.
fn c_side(
    module: &ObjectModule,
    params: &[Type],
    ret: Type,
    words: &[String],
    parts: &[Part],
) -> cranelift_codegen::ir::Signature {
    let mut sig = signature(module, &[], ret, false);
    for (w, t) in words.iter().zip(params) {
        let size = w[1..].parse().unwrap_or(0);
        match &w[..1] {
            "m" => {}
            "s" => (sig.params).push(AbiParam::special(
                types::I64,
                ArgumentPurpose::StructArgument(size),
            )),
            "h" => (sig.params).push(AbiParam::special(types::I64, ArgumentPurpose::StructReturn)),
            _ => sig
                .params
                .extend(crate::abi::cl_type(*t).map(AbiParam::new)),
        }
    }
    if !parts.is_empty() {
        sig.returns = (parts.iter())
            .filter_map(|p| crate::abi::cl_type(p.ty()))
            .map(AbiParam::new)
            .collect();
    }
    sig
}

/// The runtime function `name` with `params` 64-bit parameters, giving a
/// 64-bit result or nothing.
pub(crate) fn runtime(
    module: &mut ObjectModule,
    name: &str,
    params: usize,
    gives: bool,
) -> Result<cranelift_module::FuncId, String> {
    let mut sig = module.make_signature();
    sig.params.extend(vec![AbiParam::new(types::I64); params]);
    if gives {
        sig.returns.push(AbiParam::new(types::I64));
    }
    module
        .declare_function(name, Linkage::Import, &sig)
        .map_err(|e| e.to_string())
}

/// The exported `name`, which calls runtime function `inner`, with
/// `shape`: how many 64-bit parameters, and whether it gives a result.
fn pass_on(
    module: &mut ObjectModule,
    name: &str,
    inner: &str,
    (params, gives): (usize, bool),
) -> Result<(), String> {
    let inner = runtime(module, inner, params, gives)?;
    let mut sig = module.make_signature();
    sig.params.extend(vec![AbiParam::new(types::I64); params]);
    if gives {
        sig.returns.push(AbiParam::new(types::I64));
    }
    let outer = module
        .declare_function(name, Linkage::Export, &sig)
        .map_err(|e| e.to_string())?;
    let mut ctx = module.make_context();
    ctx.func.signature = sig;
    let mut fctx = FunctionBuilderContext::new();
    let mut b = FunctionBuilder::new(&mut ctx.func, &mut fctx);
    let block = b.create_block();
    b.append_block_params_for_function_params(block);
    b.switch_to_block(block);
    let args = b.block_params(block).to_vec();
    let inner = module.declare_func_in_func(inner, b.func);
    let call = b.ins().call(inner, &args);
    let results = b.inst_results(call).to_vec();
    b.ins().return_(&results);
    b.seal_all_blocks();
    b.finalize();
    module
        .define_function(outer, &mut ctx)
        .map_err(|e| format!("{name}: {e:?}"))
}
