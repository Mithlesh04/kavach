// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Lowering a checked file to KIR: functions, methods, contracts and statements.

use crate::Unsupported;
use crate::collect::collect_functions;
use crate::types::Shapes;
use kavach_ast::{self as ast, ItemKind, TypeKind};
use kavach_driver::Compiled;
use kavach_kir::ir::{self, FuncId, Local, Program, Type};
use kavach_resolver::{DefId, DefKind};
use std::collections::HashMap;

pub(crate) type Lowered<T> = Result<T, Unsupported>;

/// Who a method belongs to: a record or union, or a built-in type extended
/// with `extend` (by name).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Owner {
    Adt(DefId),
    Builtin(String),
}

pub(crate) struct Lowerer<'a> {
    pub(crate) c: &'a Compiled,
    /// The optional passes and lowering speedups that run (spec 10.11).
    pub(crate) passes: kavach_passes::PassSet,
    pub(crate) decl: HashMap<u32, DefId>,
    pub(crate) fn_ids: HashMap<DefId, FuncId>,
    /// The lines of `on cores` loops (spec 4.9): only these are spread
    /// over cores (`par.rs`).
    pub(crate) on_cores: std::collections::HashSet<u32>,
    /// The `sum(f)` call written `on cores` (spec 14.2): its loop's rounds
    /// are flat lists of statements, so `par.rs` can spread it.
    pub(crate) spread_sum: Option<ast::Span>,
    /// A list method's loop that reads a stream: it stops at its answer
    /// (spec 2.22, `lower_streams.rs`).
    pub(crate) stream_stop: bool,
    /// What the `fold` being lowered starts from (`list_loops.rs`).
    pub(crate) fold_from: Option<&'a ast::Expr>,
    /// Each `spawn process` call's entry in a child (`lower_process.rs`).
    pub(crate) process_entries: Vec<FuncId>,
    pub(crate) method_ids: HashMap<(Owner, String), FuncId>,
    /// One shim per method a concrete type lends an interface (2.15).
    pub(crate) iface_shims: HashMap<FuncId, FuncId>,
    /// Every function by id: a declaration (with its owner, for methods),
    /// or `None` for one made while lowering (a lambda), kept in `ready`.
    pub(crate) fns: Vec<(Option<&'a ast::FnDecl>, Option<Owner>)>,
    pub(crate) ready: HashMap<FuncId, ir::Function>,
    /// The function-value wrapper of each named function (`lower_closure.rs`).
    pub(crate) wrappers: HashMap<FuncId, FuncId>,
    /// The closure function that makes a value of each function type that
    /// can't fail into one of a type that can (`lower_fn_errors.rs`).
    pub(crate) adapters: HashMap<(Type, Type), FuncId>,
    /// The error of a built-in loop just lowered, given a function that
    /// can fail (`lower_fn_errors.rs`).
    pub(crate) pending_error: Option<Local>,
    /// The record made under `try` or `catch` now, by its call's span: its
    /// invariants set an error instead of panicking (spec 7.3).
    pub(crate) checked_ctor: Option<(u32, u32)>,
    /// The call `outcome` is lowering now, by span: its error is read
    /// there, so an unhandled `MemoryError` isn't a panic (spec 5.10).
    pub(crate) failing_call: Option<(u32, u32)>,
    /// The error a range's list past 1 GB sets instead of panicking,
    /// while a failing `to_list()` is lowered (spec 5.10).
    pub(crate) range_error: Option<Local>,
    /// The error local of each `catch` around operators being lowered,
    /// innermost last (`lower_caught.rs`).
    pub(crate) catching: Vec<Local>,
    pub(crate) shapes: Shapes,
    /// Locals of the function being lowered.
    pub(crate) locals: Vec<Type>,
    pub(crate) local_ids: HashMap<DefId, Local>,
    /// The return type of the function being lowered.
    pub(crate) ret: Type,
    /// Holds the body's value while `ensure` is checked (spec 7.2).
    pub(crate) result: Option<Local>,
    /// The `ensure` clauses of the function being lowered, checked on
    /// every way out of it.
    pub(crate) ensures: &'a [ast::Expr],
    pub(crate) self_local: Option<Local>,
    /// The id parameter of the hook being lowered (`lower_hooks.rs`).
    pub(crate) hook_site: Option<Local>,
    /// Parts of a spawned call worked out before its task, by span
    /// (`lower_tasks/args.rs`): read from these locals in the task, and
    /// whether the task's code read each.
    pub(crate) held_parts: HashMap<(u32, u32), (Local, bool)>,
    /// The keys of each `inout` argument worked out with its call's
    /// arguments, by the argument's span: the place its value goes back
    /// to reads them, so they are worked out once (spec 3.10).
    pub(crate) inout_keys: HashMap<(u32, u32), crate::lower_order::HeldKeys>,
    /// The local holding the record whose `invariant` is being lowered.
    pub(crate) invariant_of: Option<(Local, Type)>,
    /// A place is emptied for a moment while its list changes in place:
    /// its type's invariants are checked when the list is put back, not
    /// on the empty place (spec 7.3, `lower_concat.rs`).
    pub(crate) emptying: bool,
    /// The value of each enclosing dot lambda (`.price`), innermost last.
    pub(crate) its: Vec<Local>,
    /// Generic functions, compiled once per set of type arguments
    /// (`lower_generic.rs`).
    pub(crate) generic_fns: HashMap<DefId, &'a ast::FnDecl>,
    /// C variables (spec 10.7): each its declaration, read as its address.
    pub(crate) c_variables: HashMap<DefId, &'a ast::FnDecl>,
    /// For each callback C calls, the function made for C to call
    /// (`lower_c_entry.rs`).
    pub(crate) c_entries: HashMap<FuncId, FuncId>,
    /// The C unions' types (spec 10.7, `lower_c_layout.rs`).
    pub(crate) c_unions: std::collections::HashSet<kavach_kir::ir::TypeId>,
    /// Methods of generic records and unions, by type and name.
    pub(crate) generic_methods: HashMap<(DefId, String), &'a ast::FnDecl>,
    /// Methods added to lists, maps, sets and rings (`lower_ext.rs`).
    pub(crate) ext: crate::lower_ext::CollectionMethods<'a>,
    /// Module constants (`lower_consts.rs`).
    pub(crate) consts: crate::lower_consts::Consts<'a>,
    /// Instances made so far: (function or owner type, name, type
    /// arguments, and the whole types of a copy of its own for an
    /// `Unknown`, `lower_unknown.rs`). Methods have no definition of
    /// their own, so the name tells them apart.
    pub(crate) instances: HashMap<(DefId, String, Vec<Type>, String), FuncId>,
    /// The type arguments of each function instance, by function.
    pub(crate) fn_subst: HashMap<FuncId, HashMap<DefId, Type>>,
    /// The type arguments in effect: generic parameter → type.
    pub(crate) subst: HashMap<DefId, Type>,
    /// The error parameters of each instance that stand in for an error
    /// never made (`lower_generic.rs`), and those of the one being made.
    pub(crate) fn_stand_ins: HashMap<FuncId, Vec<DefId>>,
    pub(crate) stand_ins: Vec<DefId>,
    /// The type parameters of each instance given a number with its own
    /// limits, or a type that holds one (`lower_whole_generic.rs`), and
    /// those of the one being made.
    pub(crate) fn_wholes: HashMap<FuncId, crate::lower_whole_generic::Wholes>,
    pub(crate) wholes: crate::lower_whole_generic::Wholes,
    pub(crate) limits: crate::lower_whole_generic::Limits,
    /// The whole types of the type parameters of each instance made for
    /// an `Unknown` (`lower_unknown.rs`), and those of the one being made.
    pub(crate) fn_types: HashMap<FuncId, HashMap<DefId, kavach_checker::Ty>>,
    pub(crate) types: HashMap<DefId, kavach_checker::Ty>,
    /// Names brought in by `use std.<module>`, and the module (spec 14).
    pub(crate) std_modules: HashMap<DefId, String>,
    pub(crate) agents: crate::lower_agents::Agents<'a>,
    /// The embedded files' bytes, each once (`lower_embeds.rs`).
    pub(crate) blobs: Vec<std::sync::Arc<[u8]>>,
    /// Names a nested pattern on a part that may be missing gives values
    /// to in either branch (`lower_destructure.rs`): their locals.
    pub(crate) dest_finals: HashMap<DefId, Local>,
    /// A call that can fail with `inout` parameters, just lowered: its
    /// values go back only when it succeeds (`lower_inout.rs`).
    /// The record types whose `drop` the program registers (`lower_drops.rs`).
    pub(crate) drop_records: Vec<u32>,
    /// The type numbers whose `display` is registered (1.11).
    pub(crate) display_records: Vec<u32>,
    pub(crate) inout_pending: Option<crate::lower_inout::Pending<'a>>,
    /// Views of an `Error` being matched as each type its arms name
    /// (`lower_match.rs`): matched local, union, view local, union type.
    pub(crate) error_views: Vec<(Local, DefId, Local, Type)>,
    /// The source loops being lowered, innermost last, for labeled
    /// `break` and `continue` (`lower_labels.rs`).
    pub(crate) loop_frames: Vec<crate::lower_labels::LoopFrame>,
    /// The blocks given to a call being lowered (`lower_scoped.rs`): the
    /// local holding each one's depth, and how many loops were open.
    pub(crate) scoped_depths: Vec<(Local, usize)>,
    /// The bodies of a list literal's `if` and `for` items being lowered
    /// (`lower_list_items.rs`): each one's span, its list's local and
    /// item type.
    pub(crate) item_bodies: Vec<((u32, u32), (Local, Type))>,
    /// The unsafe kernel being lowered: what its numbers hand on (spec 15.9).
    pub(crate) group_kernel: Option<crate::lower_gpu_group::GroupKernel>,
    /// Where each `pub` function's name starts (`lower_fn::pub_fns`).
    pub(crate) pub_fns: std::collections::HashSet<u32>,
}

/// Lowers a checked file, or reports the first feature the native
/// compiler doesn't support yet.
pub fn lower(c: &Compiled) -> Result<Program, Unsupported> {
    lower_with(c, &[])
}

/// Lowers a checked file, keeping the top-level functions `exports` too,
/// for a library (decision 0026).
pub fn lower_with(c: &Compiled, exports: &[&str]) -> Result<Program, Unsupported> {
    // Read once, here: the passes don't read the environment (spec 10.11).
    lower_passes(c, exports, kavach_passes::PassSet::from_env())
}

/// `lower`, also keeping a function that makes every pipeline the
/// checker found (`lower_pipeline_maker.rs`), so the WGSL backend writes
/// the shaders of one made in a `test` block or a method too (spec 11.5).
pub fn lower_with_pipelines(c: &Compiled) -> Result<Program, Unsupported> {
    lower_all(c, &[], kavach_passes::PassSet::from_env(), true)
}

/// `lower_with`, running the optional passes and speedups `passes` has on.
pub(crate) fn lower_passes(
    c: &Compiled,
    exports: &[&str],
    passes: kavach_passes::PassSet,
) -> Result<Program, Unsupported> {
    lower_all(c, exports, passes, false)
}

/// `lower_passes`, with every pipeline's maker kept when `pipelines`.
fn lower_all(
    c: &Compiled,
    exports: &[&str],
    passes: kavach_passes::PassSet,
    pipelines: bool,
) -> Result<Program, Unsupported> {
    let mut clock = kavach_times::Clock::start();
    kavach_kir::inlined::begin(crate::passes::std_from(c));
    let decl = c
        .resolution
        .defs
        .iter()
        .enumerate()
        .filter_map(|(id, d)| d.span.map(|s| (s.start, id)))
        .collect();
    let mut l = Lowerer {
        c,
        passes: passes.clone(),
        decl,
        blobs: Vec::new(),
        item_bodies: Vec::new(),
        group_kernel: None,
        pub_fns: Default::default(),
        fn_ids: HashMap::new(),
        on_cores: std::collections::HashSet::new(),
        spread_sum: None,
        stream_stop: false,
        fold_from: None,
        process_entries: Vec::new(),
        method_ids: HashMap::new(),
        iface_shims: HashMap::new(),
        fns: Vec::new(),
        shapes: Shapes::default(),
        locals: Vec::new(),
        local_ids: HashMap::new(),
        ret: Type::Unit,
        result: None,
        ensures: &[],
        self_local: None,
        hook_site: None,
        held_parts: HashMap::new(),
        inout_keys: HashMap::new(),
        invariant_of: None,
        emptying: false,
        its: Vec::new(),
        error_views: Vec::new(),
        loop_frames: Vec::new(),
        scoped_depths: Vec::new(),
        ready: HashMap::new(),
        wrappers: HashMap::new(),
        adapters: HashMap::new(),
        pending_error: None,
        checked_ctor: None,
        failing_call: None,
        range_error: None,
        catching: Vec::new(),
        generic_fns: HashMap::new(),
        c_variables: HashMap::new(),
        c_entries: HashMap::new(),
        c_unions: Default::default(),
        generic_methods: HashMap::new(),
        ext: Default::default(),
        consts: Default::default(),
        instances: HashMap::new(),
        fn_subst: HashMap::new(),
        subst: HashMap::new(),
        fn_stand_ins: HashMap::new(),
        stand_ins: Vec::new(),
        fn_wholes: HashMap::new(),
        wholes: HashMap::new(),
        limits: Default::default(),
        fn_types: HashMap::new(),
        types: HashMap::new(),
        std_modules: HashMap::new(),
        agents: Default::default(),
        dest_finals: HashMap::new(),
        inout_pending: None,
        drop_records: Vec::new(),
        display_records: Vec::new(),
    };
    l.std_modules = crate::lower_std::std_modules(c, &l.decl);
    crate::lower_fn::pub_fns(&c.file.items, &mut l.pub_fns);
    let mut top_level = Vec::new();
    for item in &c.file.items {
        match &item.kind {
            // A tag only checks text while the program is compiled.
            ItemKind::Literal(_) => {}
            ItemKind::Fn(f) => {
                if let Some(&def) = l.decl.get(&f.name.span.start) {
                    if f.c_variable {
                        l.c_variables.insert(def, f);
                    } else if f.generics.is_empty() {
                        l.fn_ids.insert(def, l.fns.len() as FuncId);
                        l.fns.push((Some(f), None));
                    } else {
                        l.generic_fns.insert(def, f);
                    }
                }
            }
            ItemKind::Type(t) => {
                if let (ast::TypeBody::Record(r), Some(&def)) =
                    (&t.body, l.decl.get(&t.name.span.start))
                {
                    l.add_methods(&r.methods, Owner::Adt(def));
                }
            }
            ItemKind::Extend(e) => {
                if l.add_collection_methods(e) {
                    continue;
                }
                let TypeKind::Named { path, .. } = &e.target.kind else {
                    continue;
                };
                let first = &path.segments[0];
                let Some(&def) = c.resolution.uses.get(&first.span.start) else {
                    continue;
                };
                let owner = match c.resolution.defs[def].kind {
                    DefKind::Builtin => Owner::Builtin(first.name.clone()),
                    _ => Owner::Adt(def),
                };
                l.add_methods(&e.methods, owner);
            }
            ItemKind::Stmt(s) if !l.note_const(s) => top_level.push(s),
            ItemKind::Stmt(_) => {}
            ItemKind::Use(_) | ItemKind::Interface(_) => {}
            ItemKind::Capability(cap) => {
                if let Some(&def) = l.decl.get(&cap.name.span.start) {
                    l.agents.caps.push((def, cap));
                    l.add_own_bodies(def, cap);
                }
            }
            ItemKind::Agent(a) => l.add_agent(a),
            // `test` blocks are left out of a build (spec 11.8).
            ItemKind::Test(_) => {}
        }
    }
    // Lowering a body can ask for new instances of generic functions,
    // and lambdas and tasks become functions, all added to the end of
    // `fns`.
    let (mut functions, mut failed) = (Vec::new(), Vec::new());
    collect_functions(&mut l, &mut functions, &mut failed)?;
    // `fn main`, not a capability's method or a handler of that name.
    let main = c.file.items.iter().find_map(|item| match &item.kind {
        ItemKind::Fn(f) if f.name.name == "main" => {
            let def = l.decl.get(&f.name.span.start)?;
            l.fn_ids.get(def).copied()
        }
        _ => None,
    });
    let entry = match main {
        Some(id) => id,
        None => {
            // Its id comes first: lambdas and tasks in it take later ones.
            let id = l.fns.len() as FuncId;
            l.fns.push((None, None));
            l.start_function(Type::Unit);
            let mut body = ir::Block::default();
            for s in top_level {
                l.stmt(s, &mut body.stmts)?;
            }
            // Top-level code may use `try` (spec 1.3). When it doesn't,
            // the program links nothing that prints an error (0024).
            let fails = kavach_kir::walk::any_in_block(&body, &mut |e| {
                matches!(e.kind, ir::ExprKind::Fail(_))
            });
            l.ready.insert(
                id,
                ir::Function {
                    name: "main".into(),
                    params: Vec::new(),
                    ret: Type::Unit,
                    locals: l.locals.clone(),
                    body,
                    line: 1,
                    fails,
                    external: None,
                    variadic: false,
                },
            );
            collect_functions(&mut l, &mut functions, &mut failed)?;
            id
        }
    };
    // How tasks run, and each `Drop` type's `drop`, first (9.8, 6.1).
    let mut registers = l.program_start()?;
    registers.extend(l.const_starts()?);
    // A child of `spawn process` runs its call instead (9.8).
    registers.extend(l.process_starts());
    collect_functions(&mut l, &mut functions, &mut failed)?;
    // Generic `Drop` types' instances are known now (6.1).
    loop {
        let mut more = l.generic_drop_registrations()?;
        more.extend(l.generic_display_registrations()?);
        if !l.more_served() && more.is_empty() {
            break;
        }
        registers.extend(more);
        collect_functions(&mut l, &mut functions, &mut failed)?;
    }
    l.check_served(&functions)?;
    // Workers on every core start where `main` asks (`lower_drops.rs`).
    let cores = registers.iter().any(|s| {
        matches!(s, ir::Stmt::Expr(e) if matches!(e.kind, ir::ExprKind::Rt(kavach_kir::RtOp::TaskParallel, _)))
    });
    if let Some(f) = functions.get_mut(entry as usize) {
        f.body.stmts.splice(0..0, registers);
    }
    // A library's exports (decision 0026) are kept, as `main` is.
    let roots: Vec<FuncId> = exports.iter().filter_map(|n| l.top_level_fn(n)).collect();
    // Through a function made for each that takes records by value (0228).
    let (roots, shapes): (Vec<FuncId>, Vec<String>) =
        l.c_exports(&roots, &functions)?.into_iter().unzip();
    collect_functions(&mut l, &mut functions, &mut failed)?;
    let mut kept = vec![entry];
    kept.extend(&roots);
    // After the exports, which `exports` below pairs with their names.
    if pipelines && let Some(maker) = l.pipeline_maker(&functions, &failed)? {
        collect_functions(&mut l, &mut functions, &mut failed)?;
        kept.push(maker);
    }
    crate::collect::none_reached(&functions, &kept, failed)?;
    crate::lower_optional::flat(&mut functions);
    clock.lap("lowering");
    let (mut functions, kept, quiet_from, notes) =
        crate::passes::finish(&mut l, c, functions, &kept, &passes);
    let written = kavach_kir::inlined::written;
    let notes = (notes.into_iter())
        .map(|(l, n)| (written(l), n.to_string()))
        .collect();
    let inlined = kavach_kir::inlined::finish(&mut functions);
    clock.lap("passes");
    let exports = kept[1..]
        .iter()
        .copied()
        .zip(exports.iter().map(|n| n.to_string()))
        .zip(shapes)
        .map(|((id, name), shape)| (id, name, shape));
    Ok(Program {
        // `first line<TAB>path`, one line per file, and `<TAB>std` after a
        // standard library module's: runtime messages map a line of the
        // program back to its file (spec 5.6).
        path: c
            .files
            .iter()
            .filter(|f| !f.only_counted)
            .map(|f| {
                let std = if c.in_std(f.start) { "\tstd" } else { "" };
                let path = kavach_driver::display_path(&f.path);
                format!("{}\t{path}{std}", f.first_line)
            })
            .collect::<Vec<_>>()
            .join("\n"),
        functions,
        quiet_from,
        entry: kept[0],
        exports: exports.collect(),
        shapes: l.shapes.list,
        notes,
        tracy: false,
        approvals: false,
        cores,
        blobs: std::mem::take(&mut l.blobs),
        inlined,
    })
}

impl<'a> Lowerer<'a> {
    fn add_methods(&mut self, methods: &'a [ast::Item], owner: Owner) {
        for m in methods {
            if let ItemKind::Fn(f) = &m.kind {
                // A generic type's methods, and methods with type parameters
                // of their own, are made per set of type arguments, when
                // called (`lower_generic.rs`).
                if let Owner::Adt(def) = &owner
                    && (!self.type_generics(*def).is_empty() || !f.generics.is_empty())
                {
                    self.generic_methods.insert((*def, f.name.name.clone()), f);
                    continue;
                }
                self.method_ids.insert(
                    (owner.clone(), f.name.name.clone()),
                    self.fns.len() as FuncId,
                );
                self.fns.push((Some(f), Some(owner.clone())));
            }
        }
    }

    /// The function declared at the top level of the program's own files
    /// as `name`.
    fn top_level_fn(&self, name: &str) -> Option<FuncId> {
        let res = &self.c.resolution;
        self.fn_ids
            .iter()
            .find(|(d, _)| {
                let def = &res.defs[**d];
                def.name == name && def.span.is_some_and(|s| self.c.is_own(s.start))
            })
            .map(|(_, f)| *f)
    }
}
