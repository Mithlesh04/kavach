// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The Kavach type checker (spec chapters 2–7): infers and checks types,
//! `match` coverage, error handling, unused and missing values, and the
//! safety rules for contracts, secrets, arenas and `unsafe`.
//!
//! It works on one resolved file. Capability inference and agent rules
//! (spec chapter 8) are checked in a later version.

mod agent_settings;
mod agents;
mod ai_models;
mod always_panics;
mod arena_escape;
mod ask_calls;
mod builtin_methods;
mod builtins;
mod c_functions;
mod call_args;
mod calls;
mod cap_parts;
mod capabilities;
mod catalog;
mod chains;
mod changes;
mod checker;
mod cli_parse;
mod collect;
mod collection_ext;
mod collection_literals;
mod conform;
mod constants;
mod construct;
mod conversions;
mod costly_invariants;
mod coverage;
mod decimal_places;
mod decl_info;
mod decode_access;
mod deprecated;
mod destructure;
mod distinct;
mod drops;
mod embeds;
mod endless;
mod enums;
mod exprs;
mod failures;
mod fields;
mod fits;
mod fn_values;
mod frozen;
mod frozen_fn_args;
mod frozen_parts;
mod frozen_reads;
mod frozen_sealed;
mod generic_json;
mod gpu;
mod gpu_choice;
mod gpu_draw;
mod gpu_fit;
mod gpu_walk;
mod grouped_sums;
mod growing_calls;
mod hook_callers;
mod hook_keys;
mod hooks;
mod iface_bounds;
mod infer;
mod inline_unions;
mod inout;
mod instances;
mod int_numbers;
mod is_checks;
mod items;
mod joined_chains;
mod json;
mod json_texts;
mod lambdas;
mod list_keys;
mod literal_values;
mod literals;
mod loop_place;
mod made_types;
mod made_values;
mod method_names;
mod methods;
mod mismatch;
mod module_consts;
mod more_methods;
mod names;
mod never_runs;
mod numbers;
mod op_bounds;
mod op_impls;
mod operators;
mod order;
mod patterns;
mod pointers;
mod processes;
mod provided;
mod read_only;
mod record_patterns;
mod reflect;
mod scoped;
mod secret_flow;
mod secrets;
mod show;
mod size_calls;
mod size_checks;
mod sizes;
mod slicing;
mod spawn_parts;
mod std_app;
mod std_caps;
mod std_crypto;
mod std_devices;
mod std_hooks;
mod std_log;
mod std_math;
mod std_matrix;
mod std_process;
mod std_table;
mod std_tensor;
mod std_window;
mod stdlib;
mod streams;
mod streams_once;
mod table_methods;
mod tagged_templates;
mod test_fakes;
mod text_views;
mod tuple_assign;
mod ty;
mod type_args;
mod type_of;
mod unknown;
mod unknown_finds;
mod unwraps;
mod user_index;
mod user_ops;
mod where_bounds;
mod with_records;
mod written;

pub use agent_settings::{AgentSetup, AuditSetup};
pub use ai_models::{AiModel, AiModels};
pub use always_panics::widened;
pub use catalog::{changes_in_place, is_function, timed_wait};
pub use embeds::{EmbedKind, EmbedUse};
pub use frozen::{FrozenCall, WRONG_KEY};
pub use grouped_sums::{GroupedSum, grouped_sum};
pub use hooks::SITE_STEP;
pub use inline_unions::{TypeTest, UnionFacts};
pub use int_numbers::bits_type;
pub use joined_chains::{READS as CHAIN_READS, STEPS as CHAIN_STEPS, Step as ChainStep};
pub use json::json_literal_kind;
use kavach_ast::{Expr, File, Span};
pub use kavach_resolver::Diagnostic;
use kavach_resolver::{DefId, Resolution};
pub use literals::LiteralUse;
pub use made_types::MadeFacts;
pub use reflect::{show_type, type_member_lines};
pub use size_calls::Settled;
use std::collections::{HashMap, HashSet};
pub use stdlib::MODULES as STD_MODULES;
pub use streams::{STREAM_READS, STREAM_STEPS, is_stream};
pub use tagged_templates::{Hole, ParamConv};
pub use ty::{Made, MadeFrom, Prim, SizeKind, Ty, UNKNOWN};
pub use type_of::{TypeName, TypeOf};

/// The units a whole number can be followed by to make a `Duration`
/// (`5.seconds`, spec 14.4), and their length in milliseconds.
pub const DURATION_UNITS: [(&str, i64); 5] = [
    ("ms", 1),
    ("seconds", 1_000),
    ("minutes", 60_000),
    ("hours", 3_600_000),
    ("days", 86_400_000),
];

#[derive(Clone, Debug, Default)]
pub struct Options {
    /// `unsafe = true` in `kavach.toml` (spec 6.4). Off by default.
    pub allow_unsafe: bool,
    /// The dependencies allowed to use `unsafe` (spec 10.12).
    pub unsafe_packages: Vec<String>,
    /// Each dependency, with the capabilities its entry grants (`can`,
    /// spec 10.12).
    pub granted: Vec<(String, Vec<String>)>,
    /// Each package's default capabilities (`[capabilities] default`,
    /// spec 8.1), `""` for the program's own; one left out has `Console`.
    pub defaults: Vec<(String, Vec<String>)>,
}

#[derive(Clone, Debug)]
pub struct Checked {
    /// `std.reflect`'s lists as JSON, and `has_member`'s answers, by call
    /// span (spec 14.32).
    pub reflect_texts: HashMap<(u32, u32), String>,
    pub reflect_bools: HashMap<(u32, u32), bool>,
    /// Each embedded file's call, for the driver to read (spec 10.16).
    pub embeds: Vec<EmbedUse>,
    /// A script's top-level constants that stay its statements (spec 1.13).
    pub script_consts: HashSet<DefId>,
    pub errors: Vec<Diagnostic>,
    /// Code that works but is probably not what was meant.
    pub warnings: Vec<Diagnostic>,
    /// The type of every number literal, by the start offset of its token.
    /// Context decides it (spec 1.7); without context `1` is an `Int` and
    /// `0.5` a `Float`.
    pub literal_types: HashMap<u32, Prim>,
    /// The number literals whose type is a type parameter with a number
    /// bound (spec 2.9), by start offset: their type is the running call's.
    pub param_literals: HashMap<u32, DefId>,
    /// The exact value, as digits, of each constant whose type is `BigInt`
    /// (spec 2.1), by its span `(start, end)`: worked out here, so code
    /// generation makes the number without doing the arithmetic again.
    pub big_constants: HashMap<(u32, u32), String>,
    /// Each constant with an operator whose type is a float, as the float
    /// nearest its exact value (decision 0043), by span.
    pub float_constants: HashMap<(u32, u32), f64>,
    /// The `map` calls that may run on the GPU (spec 15.2), by span.
    pub gpu_maps: HashSet<(u32, u32)>,
    /// Each `gpu.pipeline(v, f)` call's vertex and fragment fns, by span
    /// (spec 15.3): the shaders the WGSL backend writes.
    pub gpu_pipelines: HashMap<(u32, u32), (DefId, DefId)>,
    /// The parts of spawned calls worked out before their tasks start
    /// (spec 9.1), by span.
    pub spawn_parts: HashSet<(u32, u32)>,
    /// The type of every checked expression, by its span `(start, end)`.
    /// Code generation reads these. Number literals without context are
    /// `Int` or `Float` here too. A function's name where it is declared
    /// has its type, for describing a function value (spec 2.12).
    pub expr_types: HashMap<(u32, u32), Ty>,
    /// The capabilities each function uses, written or inferred (spec 8.1).
    pub uses: HashMap<DefId, Vec<String>>,
    /// The functions that read the clock, directly or through calls: no
    /// capability (spec 14.4), but a native test can't fake it (11.2).
    pub reads_clock: HashSet<DefId>,
    /// Each step of a chain over a list or range, by its call's span:
    /// whether it is loud and whether it can fail or panic (spec 6.1).
    pub chain_steps: HashMap<(u32, u32), ChainStep>,
    /// The type of each field of every record and union variant, by the
    /// record's or variant's definition and the field's name: for
    /// decoding JSON (spec 2.12).
    pub field_types: HashMap<(DefId, String), Ty>,
    /// The type of every local variable, by its definition: for names a
    /// pattern takes (spec 1.12), whose types depend on what may be
    /// missing.
    pub local_types: HashMap<DefId, Ty>,
    /// The record types that implement `Drop` (spec 6.1).
    pub drop_types: HashSet<DefId>,
    /// The types that implement `Display`, printed by their `display`
    /// (spec 1.11).
    pub display_types: HashSet<DefId>,
    /// Operators on a program's own types (spec 2.16): the method each
    /// calls, by `(left start, right end)`; `-x` by `x`'s span; `x op= v`
    /// by `(x start, v end)`.
    pub user_ops: HashMap<(u32, u32), &'static str>,
    pub user_negs: HashSet<(u32, u32)>,
    pub user_assigns: HashMap<(u32, u32), &'static str>,
    /// Indexing and slicing on a program's own types (spec 2.16), by
    /// `(base start, index end)`: `"index"`, `"index#"`, `"slice"`,
    /// `"set"` or `"set#"`, among others (`user_index.rs`).
    pub user_index: HashMap<(u32, u32), &'static str>,
    /// `t["name"]` on a table (spec 14.34), by `(base start, index end)`:
    /// the column's name, the row type and the field's type.
    pub table_columns: HashMap<(u32, u32), (String, Ty, Ty)>,
    /// The method written more than once that an operator, index or call
    /// chose (`op_impls.rs`): by the operator's or index's key, or by a
    /// method call's name.
    pub chosen: HashMap<(u32, u32), String>,
    /// The declared method each method call reached (`order.label()`,
    /// `Order.new()`), by where the call's method name starts: as the
    /// resolver's uses, for an editor. Built-in methods aren't here.
    pub method_calls: HashMap<u32, DefId>,
    /// `Tensor<U>(t)` calls, and the numbers given where a tensor is asked
    /// for, with the tensor type each becomes (spec 14.33).
    pub tensor_casts: HashSet<(u32, u32)>,
    pub as_tensors: HashMap<(u32, u32), Ty>,
    /// The variables whose values are or hold a `Drop` value: they live
    /// until the end of their block, so they count as used.
    pub drop_locals: HashSet<DefId>,
    /// Each agent's `model`, by the agent's name (decision 0056).
    pub agent_models: HashMap<String, AiModel>,
    /// Each `ask`'s own `model:`, by the call's span.
    pub ask_models: HashMap<(u32, u32), AiModel>,
    /// Each model's provider's expression, by its span, and each model
    /// as written, for its provider's `check` (decision 0140).
    pub ai_providers: HashMap<(u32, u32), Expr>,
    pub ai_written: Vec<(Span, AiModel)>,
    /// Each `ai.ask_full` call, by its span: its answer comes with what
    /// it took (spec 8.4).
    pub full_asks: HashSet<(u32, u32)>,
    /// Each agent's `settings`, by its name (decision 0060).
    pub agent_settings: HashMap<String, AgentSetup>,
    /// Each tagged literal, for its tag's checker (spec 10.15).
    pub literal_uses: Vec<LiteralUse>,
    /// Numbers in types that code generation needs (spec 2.9).
    pub numbers: Settled,
    /// Each call of the built-in `freeze` and `unfreeze`, by span (spec
    /// 2.20).
    pub frozen_calls: HashMap<(u32, u32), FrozenCall>,
    /// Where a sealed value, the record `Sealed<T, K>` while running, is
    /// read as its value, by span.
    pub frozen_reads: HashSet<(u32, u32)>,
    /// Where a range held in a value (`const r = 0..5`, then `r.sum()`)
    /// is read as the list of its numbers, by span (spec 2.2): its type
    /// there is that list's.
    pub range_lists: HashSet<(u32, u32)>,
    /// Calls whose only error is `MemoryError`, left unhandled: a failure
    /// there is a panic with its message (spec 5.10).
    pub unhandled_memory: HashSet<(u32, u32)>,
    /// Inline unions and type checks, for running code (spec 2.6, 2.15).
    pub unions: UnionFacts,
    /// The number of each place a hook is called, by span (spec 3.11).
    pub hook_sites: HashMap<(u32, u32), i64>,
    /// The type a `provide` or `T.current()` is for, by span (spec 3.12).
    pub provided: HashMap<(u32, u32), i64>,
    /// Types made from other types, and their values (spec 2.24).
    pub made: MadeFacts,
}

/// The built-in methods a value of type `t` has (spec 14.2), for tools
/// such as code completion.
pub fn builtin_methods(t: &Ty, resolution: &Resolution) -> Vec<&'static str> {
    let mut checker = checker::Checker::new(resolution, Options::default());
    method_names::all()
        .iter()
        .copied()
        .filter(|name| checker.builtin_method(t, name).is_some())
        .collect()
}

/// Type-checks one parsed and resolved file, and marks each function
/// found to be a hook because it calls one (spec 3.11).
pub fn check(file: &mut File, resolution: &Resolution, options: Options) -> Checked {
    let mut checker = checker::Checker::new(resolution, options);
    checker.collect(file);
    checker.written_bounds_now();
    checker.check_conformance(file);
    checker.collect_uses(file);
    checker.check_capability_errors(file);
    checker.collect_gpu_fns(file);
    checker.check_file(file);
    checker.no_distinct_methods(file);
    checker.check_frozen_passes(file);
    checker.check_numbers_later();
    checker.iface_bounds_later();
    checker.open_type_args();
    checker.check_growing_calls();
    checker.find_generic_unknowns();
    checker.check_tensor_items();
    checker.check_pointees();
    checker.check_float32_literals();
    checker.check_gpu_fns(file);
    checker.check_generic_json();
    checker.check_table_rows();
    checker.check_capabilities(file);
    checker.check_operator_methods();
    checker.check_indexer_methods();
    checker.check_never_runs(file);
    checker.check_always_panics(file);
    checker.check_streams_once(file);
    checker.check_deprecated(file);
    checker.check_unwraps(file);
    checker.check_secrets_later();
    let (hook_sites, found_hooks) = checker.check_hooks(file);
    hook_callers::mark(file, &found_hooks);
    let models = checker.ai_models(file);
    let agent_settings = checker.agent_settings(file);
    let param_literals = (checker.literals.iter())
        .filter_map(|(start, ty)| match checker.inf.resolve(ty) {
            Ty::Param(p) => Some((*start, p)),
            _ => None,
        })
        .collect();
    let literal_types = checker
        .literals
        .iter()
        .map(|(start, ty)| {
            let prim = match checker.inf.resolve(ty) {
                Ty::Prim(p) => p,
                Ty::Var(v) if checker.inf.kind(v) == infer::VarKind::FloatLiteral => Prim::Float,
                _ => Prim::Int,
            };
            (*start, prim)
        })
        .collect();
    let mut expr_types: HashMap<(u32, u32), Ty> = checker
        .expr_types
        .iter()
        .map(|(span, ty)| ((span.start, span.end), checker.defaulted(ty)))
        .collect();
    for (def, sig) in checker.fns.iter().filter(|(_, s)| s.generics.is_empty()) {
        if let Some(span) = checker.res.defs[*def].span {
            expr_types.insert((span.start, span.end), checker.fn_value_ty(sig));
        }
    }
    let float_constants = checker
        .exact_constants
        .iter()
        .filter(|(span, _)| {
            // `Float` only: a `Float32` constant keeps single precision.
            matches!(expr_types.get(span), Some(Ty::Prim(Prim::Float)))
        })
        .map(|(span, v)| (*span, v.to_f64()))
        .collect();
    let gpu_maps = gpu::chosen_maps(&checker, &expr_types);
    let mut field_types = HashMap::new();
    for (def, info) in &checker.types {
        let mut add = |owner: DefId, fields: &[checker::FieldInfo]| {
            for f in fields {
                field_types.insert((owner, f.name.clone()), checker.defaulted(&f.ty));
            }
        };
        match &info.shape {
            checker::Shape::Record(fields) => add(*def, fields),
            checker::Shape::Union(variants) => {
                for v in variants {
                    add(v.def, &v.fields);
                }
            }
            checker::Shape::Other => {}
        }
    }
    let local_types = checker
        .locals
        .iter()
        .map(|(def, ty)| (*def, checker.defaulted(ty)))
        .collect();
    let numbers = checker.settle_numbers();
    let drop_types = checker.drop_types.clone();
    let display_types = checker.display_types.clone();
    let drop_locals = (checker.locals.iter())
        .filter(|(_, t)| checker.holds_drop(&checker.defaulted(t)))
        .map(|(d, _)| *d)
        .collect();
    let as_tensors = (checker.as_tensors.iter())
        .map(|(span, t)| (*span, checker.defaulted(t)))
        .collect();
    let table_columns = (checker.table_columns.iter())
        .map(|(at, (n, r, f))| (*at, (n.clone(), checker.defaulted(r), checker.defaulted(f))))
        .collect();
    let mut errors = checker.errors;
    errors.sort_by_key(|e| e.span.start);
    errors.dedup_by_key(|e| e.span.start);
    Checked {
        script_consts: std::mem::take(&mut checker.script_consts),
        reflect_texts: std::mem::take(&mut checker.reflect_texts),
        reflect_bools: std::mem::take(&mut checker.reflect_bools),
        embeds: std::mem::take(&mut checker.embeds),
        errors,
        warnings: checker.warnings,
        literal_types,
        param_literals,
        big_constants: checker.big_constants,
        float_constants,
        gpu_maps,
        gpu_pipelines: std::mem::take(&mut checker.pipelines),
        spawn_parts: std::mem::take(&mut checker.spawns.parts),
        expr_types,
        uses: checker.fn_uses,
        reads_clock: std::mem::take(&mut checker.reads_clock),
        chain_steps: std::mem::take(&mut checker.chain_steps),
        field_types,
        local_types,
        drop_types,
        display_types,
        user_ops: std::mem::take(&mut checker.user_ops),
        user_negs: std::mem::take(&mut checker.user_negs),
        user_assigns: std::mem::take(&mut checker.user_assigns),
        user_index: std::mem::take(&mut checker.user_index),
        table_columns,
        chosen: std::mem::take(&mut checker.chosen),
        method_calls: std::mem::take(&mut checker.method_calls),
        tensor_casts: std::mem::take(&mut checker.tensor_casts),
        as_tensors,
        drop_locals,
        agent_models: models.agents,
        ask_models: models.asks,
        ai_providers: models.providers,
        ai_written: models.written,
        full_asks: std::mem::take(&mut checker.full_asks),
        agent_settings,
        literal_uses: std::mem::take(&mut checker.literal_uses),
        numbers,
        frozen_calls: std::mem::take(&mut checker.frozen.calls),
        frozen_reads: std::mem::take(&mut checker.frozen.reads),
        range_lists: std::mem::take(&mut checker.range_lists),
        unhandled_memory: std::mem::take(&mut checker.unhandled_memory),
        unions: std::mem::take(&mut checker.unions.facts),
        hook_sites,
        provided: std::mem::take(&mut checker.provided),
        made: std::mem::take(&mut checker.made.facts),
    }
}
