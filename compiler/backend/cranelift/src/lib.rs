// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Native code generation with Cranelift (decision 0005): KIR → machine
//! code, either compiled in memory and run (JIT) for `kavach run --native`,
//! or written to an executable for `kavach build` (decision 0016).
//!
//! The run-time library the code calls is `runtime/native`.

mod abi;
mod alloc;
mod blobs;
mod bytes;
mod c_calls;
mod calls;
mod cleanup;
mod codegen;
mod columns;
mod data;
mod errors;
mod fallback;
mod flat;
mod hot;
mod inline;
mod jit_unwind;
mod library;
mod library_guard;
mod locals;
mod loops;
mod maps;
mod object;
mod op_entries;
mod ops;
mod places;
mod pointers;
mod stack;
mod text_lists;
mod unwind;
mod winx64;

use abi::{cl_type, declare_runtime, runtime_functions, signature};
use codegen::FnGen;
use cranelift_codegen::ir::InstBuilder;
use cranelift_codegen::isa::OwnedTargetIsa;
use cranelift_codegen::settings::{self, Configurable};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_jit::{JITBuilder, JITModule};
use cranelift_module::{Linkage, Module, default_libcall_names};
use kavach_kir::Program;
use kavach_runtime_native as runtime;
use std::collections::HashMap;

/// What a C variable's import slot is called on Windows: `__imp_` and its
/// name (spec 10.7).
pub(crate) const IMPORT_SLOT: &str = "__imp_";

/// The first C variable the program reads (spec 10.7) that no library
/// loaded here has, which `kavach run --native` can't find.
fn missing_c_variable(program: &Program) -> Option<String> {
    let mut missing = None;
    for f in &program.functions {
        kavach_kir::walk::any_in_block(&f.body, &mut |e| {
            if let kavach_kir::ExprKind::Rt(kavach_kir::RtOp::CVariable, args) = &e.kind
                && let Some(kavach_kir::ExprKind::Str(name)) = args.first().map(|a| &a.kind)
                && runtime::system_symbol(name).is_none()
            {
                missing = Some(name.clone());
            }
            missing.is_some()
        });
    }
    missing
}

pub use hot::{Change, run_hot};
pub use library::build_library;
pub use object::build;

/// Compiles `program` to machine code and runs it. Returns the exit code:
/// 0, or 1 when `main` returns an error; a panic exits the process
/// directly with 101 (spec 5.8).
pub fn run(program: &Program) -> Result<i32, String> {
    run_with_args(program, &[])
}

/// Like [`run`], with the program's command-line arguments (spec 14.6).
pub fn run_with_args(program: &Program, args: &[String]) -> Result<i32, String> {
    runtime::rt_std::set_args(args.to_vec());
    std::thread::scope(|scope| {
        std::thread::Builder::new()
            .stack_size(runtime::STACK_SIZE)
            .spawn_scoped(scope, || run_here(program))
            .map_err(|e| e.to_string())?
            .join()
            .map_err(|_| "native code crashed".to_string())?
    })
}

fn run_here(program: &Program) -> Result<i32, String> {
    let mut clock = kavach_times::Clock::start();
    // Tasks on every core keep a stack limit per thread (`stack.rs`).
    if program.cores {
        runtime::rt::set_limit_slot(runtime::kv_thread_limit_slot);
    }
    runtime::start(&program.path, program.shapes.as_slice());
    let (module, entry, calls) = jit(program, None)?;
    note_functions(&module, program, calls);
    let entry = Entry::of(&module, entry, program);
    clock.lap("codegen");
    // `module` keeps the code while it runs.
    Ok(enter(entry))
}

/// `program` compiled into a JIT module of its own, its code placed and
/// its unwind tables registered; its entry function; and its calls. With `hot`, its
/// calls of program functions go through that table (`hot.rs`).
pub(crate) fn jit(
    program: &Program,
    hot: Option<&'static [std::sync::atomic::AtomicUsize]>,
) -> Result<(JITModule, cranelift_module::FuncId, Calls), String> {
    let isa = new_isa(false, true)?;
    // Each C function of the system's C library must be found here: one
    // that isn't is an error, not a crash (spec 10.7).
    for f in program
        .functions
        .iter()
        .filter(|f| f.external.as_deref().is_some_and(|l| l == "c" || l == "m"))
    {
        if kavach_runtime_native::system_symbol(&f.name).is_none() {
            let why = if cfg!(windows) {
                "Windows' C library has it only in its headers"
            } else {
                "the system's C library has no such function"
            };
            return Err(format!(
                "the C function `{}` can't be called by `kavach run --native` here: {why}. `kavach build` links it (spec 10.7)",
                f.name
            ));
        }
    }
    if let Some(name) = missing_c_variable(program) {
        return Err(format!(
            "the C variable `{name}` isn't in any library `kavach run --native` has loaded; `kavach build` links its library (spec 10.7)"
        ));
    }
    let mut builder = JITBuilder::with_isa(isa, default_libcall_names());
    for (name, ptr, _, _) in runtime_functions() {
        builder.symbol(name, ptr);
    }
    builder.symbol_lookup_fn(Box::new(|name| {
        // A C variable's import slot on Windows (`c_calls.rs`): a word
        // holding its address, kept while the program runs.
        if let Some(variable) = name.strip_prefix(IMPORT_SLOT) {
            let at = kavach_runtime_native::system_symbol(variable)?;
            return Some(Box::leak(Box::new(at)) as *const usize as *const u8);
        }
        kavach_runtime_native::system_symbol(name).map(|at| at as *const u8)
    }));
    builder.symbol(
        unwind::HANDLER,
        runtime::unwind_cleanup::kv_unwind_frame as *const u8,
    );
    builder.symbol(
        "kv_stack_limit",
        std::ptr::addr_of!(runtime::rt::kv_stack_limit) as *const u8,
    );
    builder.symbol(
        "kv_pool",
        std::ptr::addr_of!(runtime::pool::kv_pool) as *const u8,
    );
    builder.symbol(
        "kv_live",
        std::ptr::addr_of!(runtime::heap::kv_live) as *const u8,
    );
    builder.symbol(
        "kv_free_at_exit",
        std::ptr::addr_of!(runtime::rt::kv_free_at_exit) as *const u8,
    );
    if let Some(table) = hot {
        builder.symbol(hot::TABLE, table.as_ptr() as *const u8);
    }
    let mut module = JITModule::new(builder);
    // Unwind tables, so a panic stops only its task (decision 0065).
    let mut unwinds = unwind::Unwinds::default();
    let entry = compile(
        &mut module,
        program,
        program.cores,
        Some(&mut unwinds),
        hot.is_some(),
    )?;
    let prepared = jit_unwind::prepare(&mut module, &unwinds)?;
    module.finalize_definitions().map_err(|e| e.to_string())?;
    let calls = std::mem::take(&mut unwinds.calls);
    jit_unwind::register(&module, module.isa(), unwinds, prepared);
    Ok((module, entry, calls))
}

/// Each program function's calls, by its number (`cleanup::calls`).
pub(crate) type Calls = Vec<Vec<(u32, u32)>>;

/// The table of `program`'s calls, for the list a panic prints.
pub(crate) fn call_table(program: &Program, mut calls: Calls) -> Vec<u32> {
    calls.resize(program.functions.len(), Vec::new());
    let inlined: Vec<(u32, u32)> = program.inlined.iter().map(|l| (l.line, l.call)).collect();
    runtime::call_places::table(calls, &inlined, program.std_lines())
}

/// Each function's start, name and line, for crash reports (14.30), and
/// its calls, for a panic's list (5.6).
pub(crate) fn note_functions(module: &JITModule, program: &Program, calls: Calls) {
    let starts: Vec<usize> = (0..program.functions.len())
        .map(|i| match module.get_name(&format!("kv_fn_{i}")) {
            Some(cranelift_module::FuncOrDataId::Func(f)) => {
                module.get_finalized_function(f) as usize
            }
            _ => 0,
        })
        .collect();
    let names = runtime::crash_stack::names_text(&program.functions);
    runtime::crash_stack::set_functions(names, &starts);
    runtime::call_places::set_table(call_table(program, calls).leak());
}

/// A program's entry function, compiled and placed by a JIT module, and
/// whether it fails, ready to run (`enter`).
pub(crate) struct Entry {
    code: usize,
    fails: bool,
}

impl Entry {
    /// The entry `id` of `program`, which `module` placed.
    pub(crate) fn of(module: &JITModule, id: cranelift_module::FuncId, program: &Program) -> Entry {
        Entry {
            code: module.get_finalized_function(id) as usize,
            fails: program.functions[program.entry as usize].fails,
        }
    }
}

/// Runs `entry` to its end: its exit code. Called only on a thread of
/// `STACK_SIZE` bytes, after `runtime::start` with its program, while its
/// module lives: `run_here`'s thread, and `hot.rs`'s program thread.
// The one `unsafe` in this crate (decision 0178).
#[allow(unsafe_code)]
pub(crate) fn enter(entry: Entry) -> i32 {
    let main_error = entry
        .fails
        .then_some(runtime::kv_main_error as runtime::MainError);
    // SAFETY: `entry.code` is a program's entry function, compiled and
    // finalized by a JIT module (`Entry::of`), which never frees it and
    // which its caller keeps while it runs; its signature is `fn() -> i64`
    // exactly when `entry.fails` (`codegen`), which gives a `main_error`.
    // Its callers called `start` first and run it on a thread of
    // `STACK_SIZE` bytes.
    unsafe { runtime::run_entry(entry.code as *const u8, main_error) }
}

/// The kind of machine this compiler runs on, as a code generation
/// target. With `host`, code may use every feature of this very CPU (for
/// the JIT, which runs here); without it, only the architecture's
/// baseline (x86-64 with SSE2, as LLVM builds target), so an object file
/// built here runs on any machine of the kind.
pub(crate) fn new_isa(pic: bool, host: bool) -> Result<OwnedTargetIsa, String> {
    let mut flags = settings::builder();
    let pic = if pic { "true" } else { "false" };
    for (key, value) in [
        ("use_colocated_libcalls", "false"),
        ("is_pic", pic),
        ("opt_level", "speed"),
    ] {
        flags.set(key, value).map_err(|e| e.to_string())?;
    }
    cranelift_native::builder_with_options(host)
        .map_err(|e| e.to_string())?
        .finish(settings::Flags::new(flags))
        .map_err(|e| e.to_string())
}

/// Compiles every function; returns the entry function's id. With
/// `cores`, tasks run on several threads at once (spec 9.8), so the code
/// reads its thread's stack limit and takes objects from its thread's
/// pool (`stack.rs`, `alloc.rs`). With `unwinds`, each function's unwind
/// description is kept for its object file (`unwind.rs`). With `hot`,
/// calls of program functions go through the table `hot::TABLE`
/// (`kavach run --hot --native`).
pub(crate) fn compile(
    module: &mut dyn Module,
    program: &Program,
    cores: bool,
    mut unwinds: Option<&mut unwind::Unwinds>,
    hot: bool,
) -> Result<cranelift_module::FuncId, String> {
    let rt = declare_runtime(module);
    let mut funcs = Vec::new();
    for (i, f) in program.functions.iter().enumerate() {
        let params: Vec<_> = f.params.iter().map(|p| f.locals[*p as usize]).collect();
        // A C function (spec 10.7): the library's symbol of its name.
        let declared = if f.external.is_some() {
            let sig = crate::abi::c_signature(module, &params, f.ret);
            let c = module.declare_function(&f.name, Linkage::Import, &sig);
            if !f.variadic {
                c
            } else {
                c_calls::supported(module)?;
                Ok(c_calls::callee(
                    module,
                    c.map_err(|e| e.to_string())?,
                    &f.name,
                )?)
            }
        } else {
            let sig = signature(module, &params, f.ret, f.fails);
            module.declare_function(&format!("kv_fn_{i}"), Linkage::Local, &sig)
        };
        funcs.push(declared.map_err(|e| e.to_string())?);
    }
    let fails: Vec<bool> = program.functions.iter().map(|f| f.fails).collect();
    let variadic: Vec<Option<usize>> = (program.functions.iter())
        .map(|f| f.variadic.then_some(f.params.len()))
        .collect();
    let closures = kavach_kir::borrows::closure_functions(&program.functions);
    let mut texts = HashMap::new();
    let blobs = blobs::place_blobs(module, &program.blobs);
    // The runtime's stack limit. Native code runs on one thread for now;
    // the task scheduler will make it per thread.
    let stack_limit = module
        .declare_data("kv_stack_limit", Linkage::Import, true, false)
        .map_err(|e| e.to_string())?;
    // The object pool and the live-object counter (`alloc.rs`).
    let pool = module
        .declare_data("kv_pool", Linkage::Import, true, false)
        .map_err(|e| e.to_string())?;
    let live = module
        .declare_data("kv_live", Linkage::Import, true, false)
        .map_err(|e| e.to_string())?;
    let free_at_exit = module
        .declare_data("kv_free_at_exit", Linkage::Import, true, false)
        .map_err(|e| e.to_string())?;
    let table = match hot {
        true => Some(
            (module.declare_data(hot::TABLE, Linkage::Import, true, false))
                .map_err(|e| e.to_string())?,
        ),
        false => None,
    };
    // The functions a panic passing them lets go of what they hold
    // (`cleanup.rs`): not `main`, where a panic ends the program, nor the
    // loop chunks this backend never runs. Not macOS's yet: its linker
    // wants the handler named another way.
    let unwinding = unwinds.is_some() && !cfg!(target_os = "macos");
    let cleans = |i: usize, f: &kavach_kir::Function| {
        unwinding
            && i != program.entry as usize
            && i < program.quiet_from as usize
            && kavach_kir::walk::holds_heap(f)
    };
    let mut fctx = FunctionBuilderContext::new();
    for (i, f) in program.functions.iter().enumerate() {
        if f.external.is_some() {
            continue;
        }
        let mut ctx = module.make_context();
        let params: Vec<_> = f.params.iter().map(|p| f.locals[*p as usize]).collect();
        ctx.func.signature = signature(module, &params, f.ret, f.fails);
        let mut b = FunctionBuilder::new(&mut ctx.func, &mut fctx);
        let entry = b.create_block();
        b.append_block_params_for_function_params(entry);
        b.switch_to_block(entry);
        // Unit locals get an I8 slot that is never read.
        let vars = f
            .locals
            .iter()
            .map(|t| b.declare_var(cl_type(*t).unwrap_or(cranelift_codegen::ir::types::I8)))
            .collect();
        let mut g = FnGen {
            b,
            module,
            texts: &mut texts,
            blobs: &blobs,
            stack_limit,
            own_limit: None,
            pool,
            live,
            free_at_exit: (i == program.entry as usize).then_some(free_at_exit),
            table,
            funcs: &funcs,
            fails: &fails,
            variadic: &variadic,
            closures: &closures,
            this_fails: f.fails,
            ret: f.ret,
            rt: &rt,
            shapes: &program.shapes,
            vars,
            slots: Vec::new(),
            types: f.locals.clone(),
            loops: Vec::new(),
            borrowed: vec![false; f.locals.len()],
            steady: vec![None; f.locals.len()],
            unchecked: Vec::new(),
            text_views: vec![false; f.locals.len()],
            col_views: Default::default(),
            col_locals: vec![None; f.locals.len()],
            fallbacks: Vec::new(),
            homes: cleans(i, f).then(|| cleanup::Homes::new(f.locals.len())),
            on_way: Vec::new(),
            changing: None,
            line: 0,
            fn_line: f.line,
            exit: None,
            always_borrowed: Vec::new(),
        };
        g.at_line(f.line);
        // A closure's function borrows its closure and the captures it
        // never changes (`kavach_kir::borrows`).
        if closures[i] {
            for l in kavach_kir::borrows::borrowing_locals(f) {
                g.borrowed[l as usize] = true;
            }
        }
        g.always_borrowed = g.borrowed.clone();
        g.locals_on_stack();
        // Heap locals start as null, so storing into them can release the old value.
        for (i, t) in f.locals.iter().enumerate() {
            // So do their homes (`start_homes`).
            if t.is_ref() && !f.params.contains(&(i as u32)) {
                let null = g.int(cranelift_codegen::ir::types::I64, 0);
                g.def_var(g.vars[i], null);
            }
        }
        if cores {
            g.own_limit = Some(g.thread_limit());
        }
        let args = g.b.block_params(entry).to_vec();
        for (p, v) in f.params.iter().zip(args) {
            g.put(*p, v);
        }
        let value = g.block(&f.body);
        let value = if cl_type(f.ret).is_some() {
            value.or_else(|| g.zero(f.ret))
        } else {
            None
        };
        g.leave_and_return(value, None);
        // The block left open after the final return is unreachable.
        g.b.ins()
            .trap(cranelift_codegen::ir::TrapCode::user(1).expect("a trap code"));
        g.finish_exit();
        let homes = g.start_homes(entry);
        g.b.seal_all_blocks();
        g.b.finalize();
        // For work on the compiler: `KAVACH_CLIF=1` prints each function's
        // Cranelift IR before optimization.
        if std::env::var_os("KAVACH_CLIF").is_some() {
            eprintln!("; {}\n{}", f.name, ctx.func.display());
        }
        module
            .define_function(funcs[i], &mut ctx)
            .map_err(|e| format!("{}: {e:?}", f.name))?;
        if let (Some(u), Some(code)) = (unwinds.as_deref_mut(), ctx.compiled_code()) {
            u.add(module.isa(), funcs[i], code, &homes);
            u.calls.resize(i, Vec::new());
            u.calls.push(cleanup::calls(code));
        }
        module.clear_context(&mut ctx);
    }
    if let Some(u) = unwinds {
        u.add_handler(module)?;
    }
    Ok(funcs[program.entry as usize])
}
