// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Lowering: a checked program to KIR, then the passes over it, in the
//! order `passes.rs` sets. Code generators read KIR, not the syntax tree.
//!
//! Lowering supports a growing subset of the language. Anything outside it
//! is reported as [`Unsupported`], never compiled wrongly; the interpreter
//! (decision 0014) still runs such programs.

mod collect;
mod contract_checks;
mod distinct;
mod drop_holders;
mod grouped_sums;
mod invariant_checks;
mod library;
mod library_json;
mod library_struct;
mod lower;
mod lower_agent_text;
mod lower_agents;
mod lower_ai;
mod lower_any_of;
mod lower_arena;
mod lower_assert;
mod lower_base64;
mod lower_body;
mod lower_bytes;
mod lower_bytes_text;
mod lower_c;
mod lower_c_entry;
mod lower_c_export;
mod lower_c_layout;
mod lower_c_records;
mod lower_calls;
mod lower_caught;
mod lower_chain;
mod lower_cli;
mod lower_closure;
mod lower_concat;
mod lower_consts;
mod lower_controls;
mod lower_convert;
mod lower_data;
mod lower_destructure;
mod lower_dispatch;
mod lower_display;
mod lower_draw;
mod lower_drops;
mod lower_durable;
mod lower_embeds;
mod lower_enums;
mod lower_error_values;
mod lower_errors;
mod lower_events;
mod lower_every;
mod lower_expr;
mod lower_ext;
mod lower_fn;
mod lower_fn_errors;
mod lower_frozen;
mod lower_generic;
mod lower_given;
mod lower_gpu;
mod lower_gpu_choice;
mod lower_gpu_group;
mod lower_gpu_keys;
mod lower_gpu_range;
mod lower_gpu_run;
mod lower_gpu_tables;
mod lower_guard;
mod lower_hand_over;
mod lower_hooks;
mod lower_if;
mod lower_iface;
mod lower_inout;
mod lower_json;
mod lower_json_checks;
mod lower_json_decode;
mod lower_json_texts;
mod lower_json_wholes;
mod lower_labels;
mod lower_lambda;
mod lower_limits;
mod lower_list_items;
mod lower_literal_values;
mod lower_loaded;
mod lower_log;
mod lower_made;
mod lower_markup;
mod lower_match;
mod lower_members;
mod lower_methods;
mod lower_names;
mod lower_number_text;
mod lower_numbers;
mod lower_ops;
mod lower_optional;
mod lower_order;
mod lower_own_bodies;
mod lower_own_order;
mod lower_partial;
mod lower_pipeline_maker;
mod lower_places;
mod lower_power;
mod lower_print;
mod lower_process;
mod lower_provide;
mod lower_ptr;
mod lower_ptr_syntax;
mod lower_quiet_chains;
mod lower_range;
mod lower_range_reads;
mod lower_range_size;
mod lower_range_value;
mod lower_reflect;
mod lower_replay;
mod lower_round;
mod lower_schema;
mod lower_scoped;
mod lower_selected;
mod lower_set_loops;
mod lower_sizes;
mod lower_slices;
mod lower_statics;
mod lower_std;
mod lower_stmt;
mod lower_stream_kept;
mod lower_stream_loop;
mod lower_stream_slice;
mod lower_streams;
mod lower_tagged;
mod lower_take_out;
mod lower_tasks;
mod lower_text;
mod lower_texts;
mod lower_threads;
mod lower_tls;
mod lower_tuple_assign;
mod lower_unknown;
mod lower_value_methods;
mod lower_views;
mod lower_whole;
mod lower_whole_generic;
mod passes;
mod std_ops;
mod types;
mod written_types;

pub use library::{Library, library, upper_snake};
pub use library_json::{Crossing, Export, Param};
pub use library_struct::{CField, CStruct};
pub use lower::{lower, lower_with, lower_with_pipelines};
pub use lower_given::given_name;

/// A language feature the native compiler doesn't handle yet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unsupported {
    pub feature: String,
    pub line: u32,
}

/// Lowers a checked file with no optional pass on (spec 10.11): what a
/// board build checks for the `no_heap` profile (spec 10.19), so an
/// optimization never decides whether a program builds.
pub fn lower_without_passes(
    c: &kavach_driver::Compiled,
) -> Result<kavach_kir::Program, Unsupported> {
    let none = kavach_passes::PassSet::parse("none").unwrap_or_default();
    lower::lower_passes(c, &[], none)
}
