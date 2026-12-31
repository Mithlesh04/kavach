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
mod branch_values;
mod branches;
mod built_in_types;
mod builtin_methods;
mod builtin_values;
mod builtins;
mod c_functions;
mod call_args;
mod callable_names;
mod calls;
mod cap_bodies;
mod cap_parts;
mod capabilities;
mod catalog;
mod chains;
mod changes;
mod char_texts;
mod checked;
mod checker;
mod cli_parse;
mod collect;
mod collection_ext;
mod collection_literals;
mod columns;
mod common_type;
mod conform;
mod const_state;
mod constants;
mod construct;
mod context;
mod conversions;
mod costly_invariants;
mod coverage;
mod debug_args;
mod decimal_places;
mod decl_info;
mod decode_access;
mod deprecated;
mod destructure;
mod dict_patterns;
mod distinct;
mod drop_holders;
mod drops;
mod embeds;
mod endless;
mod enums;
mod errors_present;
mod explicit_generics;
mod exprs;
mod extend_names;
mod extra_dots;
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
mod gpu_group;
mod gpu_index;
mod gpu_kernel;
mod gpu_subgroup;
mod gpu_walk;
mod gpu_walk_textures;
mod gpu_wide;
mod grouped_sums;
mod growing_calls;
mod hook_callers;
mod hook_keys;
mod hooks;
mod iface_bounds;
mod iface_wholes;
mod infer;
mod infinity;
mod inline_unions;
mod inout;
mod inout_self;
mod inout_types;
mod instances;
mod int_numbers;
mod is_checks;
mod items;
mod joined_chains;
mod json;
mod json_texts;
mod lambdas;
mod last_change;
mod library_names;
mod lifecycle;
mod limit_windows;
mod list_edits;
mod list_items;
mod list_keys;
mod literal_values;
mod literals;
mod loop_place;
mod lost_changes;
mod lost_tasks;
mod made_partial;
mod made_types;
mod made_unions;
mod made_values;
mod markup;
mod method_names;
mod methods;
mod mismatch;
mod missed;
mod mixed_literals;
mod module_consts;
mod more_methods;
mod names;
mod never_runs;
mod no_method;
mod number_advice;
mod number_later;
mod number_made;
mod number_mismatch;
mod numbers;
mod op_bounds;
mod op_impls;
mod open_types;
mod operators;
mod order;
mod other_names;
mod own_numbers;
mod owned_tasks;
mod patterns;
mod permissions;
mod places_advice;
mod pointers;
mod processes;
mod provided;
mod range_values;
mod read_only;
mod rebuilt;
mod record_patterns;
mod reflect;
mod safe_steps;
mod scoped;
mod secret_errors;
mod secret_flow;
mod secret_methods;
mod secret_panics;
mod secret_types;
mod secrets;
mod select;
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
mod tensor_broadcast;
mod tensor_shapes;
mod tensor_types;
mod test_fakes;
mod text_limits;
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
mod what_to_write;
mod where_bounds;
mod with_records;
mod written;
mod written_division;
mod written_generic;
mod written_keys;
mod written_numbers;
mod written_places;
mod written_whole;

pub use agent_settings::{AgentSetup, AuditSetup};
pub use ai_models::{AiModel, AiModels};
pub use always_panics::{
    KnownArg, KnownCall, KnownCheck, KnownMake, Part, parts_of, results, widened,
};
pub use catalog::{changes_in_place, is_function, net_params, takes_out, timed_wait};
pub use checked::Checked;
pub use drop_holders::{DropHolders, mentions_self};
pub use embeds::{EmbedKind, EmbedUse};
pub use failures::catch_operands;
pub use frozen::{FrozenCall, WRONG_KEY};
pub use grouped_sums::{GroupedSum, PerKey, grouped_sum, per_key};
pub use hooks::SITE_STEP;
pub use inline_unions::{TypeTest, UnionFacts};
pub use int_numbers::bits_type;
pub use joined_chains::{
    ChainSteps, QUIET_READS, READS as CHAIN_READS, STEPS as CHAIN_STEPS, Step as ChainStep,
    quiet_chain, written_slice,
};
pub use json::json_literal_kind;
use kavach_ast::File;
pub use kavach_resolver::Diagnostic;
use kavach_resolver::{DefId, Resolution};
pub use last_change::{LastChange, OwnCode, grows_itself, last_change};
pub use literals::LiteralUse;
pub use made_types::MadeFacts;
pub use markup::{ContentItem, ContentPlan};
pub use more_methods::regex_params;
pub use op_impls::OPERATOR_METHODS;
pub use rebuilt::{read_once, rebuilds_itself};
pub use reflect::{show_type, type_member_lines};
pub use size_calls::Settled;
use std::collections::HashMap;
pub use stdlib::MODULES as STD_MODULES;
pub use streams::{STREAM_READS, STREAM_SLICE, STREAM_STEPS, is_stream};
pub use tagged_templates::{Hole, ParamConv};
pub use tensor_types::TensorFit;
pub use text_limits::{TextUse, made_at};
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

/// Type-checks one parsed and resolved file, whose text is `src`, and marks
/// each function found to be a hook because it calls one (spec 3.11).
pub fn check(file: &mut File, resolution: &Resolution, src: &str, options: Options) -> Checked {
    let mut checker = checker::Checker::new(resolution, options);
    checker.collect(file);
    checker.written_bounds_now();
    checker.check_conformance(file);
    checker.collect_uses(file);
    checker.check_capability_errors(file);
    checker.collect_gpu_fns(file);
    checker.check_file(file);
    char_texts::as_chars(file, &checker.unions.char_texts);
    checker.drop_no_value_repeats();
    checker.no_distinct_methods(file);
    checker.check_frozen_passes(file);
    checker.check_numbers_later();
    checker.iface_bounds_later();
    checker.open_type_args();
    checker.gpu_literal_defaults(file);
    checker.note_given_types();
    checker.check_written_numbers();
    checker.check_growing_calls();
    checker.find_generic_unknowns();
    checker.check_tensor_items();
    checker.check_pointees();
    checker.check_float32_literals();
    checker.check_gpu_fns(file);
    checker.advise_later(file);
    checker.check_generic_json();
    checker.check_table_rows();
    checker.check_const_state(file);
    checker.check_capabilities(file);
    checker.check_operator_methods();
    checker.check_indexer_methods();
    checker.check_never_runs(file);
    checker.check_lost_changes(file);
    checker.check_lost_tasks(file);
    checker.check_always_panics(file);
    checker.check_streams_once(file);
    checker.check_owned_tasks(file);
    checker.check_deprecated(file);
    checker.check_callable_names();
    checker.check_unwraps(file);
    checker.check_written_keys(file);
    checker.check_secrets_later(file);
    let (hook_sites, found_hooks) = checker.check_hooks(file);
    hook_callers::mark(file, &found_hooks);
    dict_patterns::by_key(file, &checker.dict_records);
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
                Ty::Var(v) => checker.inf.kind(v).own().unwrap_or(Prim::Int),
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
    let (mut field_types, mut kept_variants) = (HashMap::new(), HashMap::new());
    for (def, info) in &checker.types {
        let mut add = |owner: DefId, fields: &[checker::FieldInfo]| {
            for f in fields {
                field_types.insert((owner, f.name.clone()), checker.defaulted(&f.ty));
                // `DbError without NotFound` as JSON reads it (2.24).
                let read = checker.inf.resolve_variants(&f.ty);
                if made_unions::holds_variants(&read) {
                    kept_variants.insert((owner, f.name.clone()), read);
                }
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
    // Functions, and methods by their own definitions (a capability's).
    let methods = (checker.methods.values()).flat_map(|m| m.values());
    let fn_results = (checker.fns.iter().map(|(d, f)| (Some(*d), f)))
        .chain(methods.map(|f| (f.def, f)))
        .filter_map(|(def, f)| {
            let errors = f.errors.as_ref().map(|e| checker.defaulted(e));
            Some((def?, (checker.defaulted(&f.ret), errors)))
        })
        .collect();
    let numbers = checker.settle_numbers();
    checker.settle_iface_values();
    let drop_types = checker.drop_types.clone();
    let drop_holders = checker.drop_holders(src, &field_types);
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
        start_caps: std::mem::take(&mut checker.start_caps),
        embeds: std::mem::take(&mut checker.embeds),
        errors,
        warnings: checker.warnings,
        literal_types,
        param_literals,
        big_constants: checker.big_constants,
        float_constants,
        fitted_constants: std::mem::take(&mut checker.sizes.written.fitted),
        gpu_maps,
        gpu_pipelines: std::mem::take(&mut checker.pipelines),
        spawn_parts: std::mem::take(&mut checker.spawns.parts),
        expr_types,
        uses: checker.fn_uses,
        reads_clock: std::mem::take(&mut checker.reads_clock),
        chain_steps: std::mem::take(&mut checker.chain_steps),
        field_types,
        local_types,
        fn_results,
        drop_types,
        invariant_records: std::mem::take(&mut checker.invariant_records),
        drop_holders,
        display_types,
        user_ops: std::mem::take(&mut checker.user_ops),
        user_negs: std::mem::take(&mut checker.user_negs),
        user_assigns: std::mem::take(&mut checker.user_assigns),
        user_index: std::mem::take(&mut checker.user_index),
        table_columns,
        chosen: std::mem::take(&mut checker.chosen),
        method_calls: std::mem::take(&mut checker.method_calls),
        inout_receivers: std::mem::take(&mut checker.inout_receivers),
        unread_on_failure: std::mem::take(&mut checker.spawns.unread_on_failure),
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
        known_calls: std::mem::take(&mut checker.known_calls),
        frozen_calls: std::mem::take(&mut checker.frozen.calls),
        frozen_reads: std::mem::take(&mut checker.frozen.reads),
        range_lists: std::mem::take(&mut checker.range_lists),
        unhandled_memory: std::mem::take(&mut checker.unhandled_memory),
        caught_operands: std::mem::take(&mut checker.catching.operands),
        unions: std::mem::take(&mut checker.unions.facts),
        hook_sites,
        provided: std::mem::take(&mut checker.provided),
        made: MadeFacts {
            fields: kept_variants,
            ..std::mem::take(&mut checker.made.facts)
        },
        content: std::mem::take(&mut checker.content),
    }
}
