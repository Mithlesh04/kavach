// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What checking a program found, for the stages after it: errors and
//! warnings, and the facts code generation needs (types, constants,
//! operators, calls), each by where it is in the source.

use crate::{
    AgentSetup, AiModel, ChainStep, EmbedUse, FrozenCall, LiteralUse, MadeFacts, Prim, Settled, Ty,
    UnionFacts,
};
use kavach_ast::{Expr, Span};
use kavach_resolver::{DefId, Diagnostic};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug)]
pub struct Checked {
    /// `std.reflect`'s lists as JSON, and `has_member`'s answers, by call
    /// span (spec 14.32).
    pub reflect_texts: HashMap<(u32, u32), String>,
    pub reflect_bools: HashMap<(u32, u32), bool>,
    /// The capability each named `start` argument is for, by the name's
    /// span: its key, picked by the value's type (`cap_keys.rs`, 8.8).
    pub start_caps: HashMap<(u32, u32), String>,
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
    /// The type and the exact value of each constant that fits its type
    /// though a step of it doesn't, as `1000 / 10` in an `Int8` or `1 / 8
    /// * 8` with 2 places (spec 2.1), by span.
    pub fitted_constants: HashMap<(u32, u32), (Prim, String)>,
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
    /// Each function's result and error types, by its definition: what a
    /// durable agent's journal reads back for a call (spec 8.5).
    pub fn_results: HashMap<DefId, (Ty, Option<Ty>)>,
    /// The record types that implement `Drop` (spec 6.1).
    pub drop_types: HashSet<DefId>,
    /// The records with an `invariant` (spec 7.3).
    pub invariant_records: HashSet<DefId>,
    /// The types whose values may be or hold a `Drop` value.
    pub drop_holders: crate::DropHolders,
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
    /// The values `inout self` methods are called on, by span: places
    /// the changed value goes back to (spec 2.5).
    pub inout_receivers: HashSet<(u32, u32)>,
    /// The `inout` arguments and receivers, by span, of calls written
    /// `try f(xs)`: when the call fails, `try` leaves the function, so
    /// nothing reads their old values, and none are kept (spec 3.9).
    pub unread_on_failure: HashSet<(u32, u32)>,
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
    /// Calls of standard functions whose `require`s read only known
    /// arguments, for the interpreter to check (spec 7.7).
    pub known_calls: Vec<crate::KnownCheck>,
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
    /// Failing calls a `catch` around their operator handles, as in
    /// `Int(text) + 1 catch 0` (spec 1.8, `catch_operands`).
    pub caught_operands: HashSet<(u32, u32)>,
    /// Inline unions and type checks, for running code (spec 2.6, 2.15).
    pub unions: UnionFacts,
    /// The number of each place a hook is called, by span (spec 3.11).
    pub hook_sites: HashMap<(u32, u32), i64>,
    /// The type a `provide` or `T.current()` is for, by span (spec 3.12).
    pub provided: HashMap<(u32, u32), i64>,
    /// Types made from other types, and their values (spec 2.24).
    pub made: MadeFacts,
    /// What each part of a tag's content gives, by the `Content`'s span
    /// (spec 1.16).
    pub content: HashMap<(u32, u32), crate::ContentPlan>,
}
