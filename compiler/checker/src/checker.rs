// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The checker's state and the helpers every part uses: errors, type
//! display and mismatch messages (whether a value fits is `fits.rs`).

use crate::Options;
use crate::infer::{Infer, VarKind};
use crate::ty::Ty;
use kavach_ast::{Code, Expr, Span};
use kavach_resolver::{DefId, Diagnostic, Resolution};
use std::collections::{HashMap, HashSet};

/// A generic type given its arguments: the type, each parameter with its
/// type, the place, and a `let`'s value (spec 1.8).
pub(crate) type TypeGiven = (DefId, Vec<(DefId, Ty)>, Span, Option<Span>);

pub(crate) use crate::decl_info::{FieldInfo, FnSig, ParamInfo, Shape, TypeInfo, VariantInfo};

/// The function being checked.
#[derive(Clone)]
pub(crate) struct Ctx {
    pub(crate) name: String,
    pub(crate) ret: Ty,
    /// Whether it may return a secret (`-> secret T`, spec 8.7).
    pub(crate) ret_secret: bool,
    pub(crate) errors: Option<Ty>,
    pub(crate) self_ty: Option<Ty>,
    /// In an `inout self` method, `self` is a variable (spec 2.5).
    pub(crate) self_inout: bool,
    /// The type of `result` in an `ensure`, a lambda in it too (7.2).
    pub(crate) result: Ty,
}

pub(crate) struct Checker<'a> {
    pub(crate) res: &'a Resolution,
    pub(crate) opts: Options,
    pub(crate) inf: Infer,
    pub(crate) errors: Vec<Diagnostic>,
    /// Things that work but are probably not what was meant.
    pub(crate) warnings: Vec<Diagnostic>,
    /// Declaration span start → definition, for every declared name.
    pub(crate) decl: HashMap<u32, DefId>,
    pub(crate) fns: HashMap<DefId, FnSig>,
    /// Functions of C libraries (`extern c`, spec 10.7), called only
    /// inside `unsafe`; for one ending in `...`, its own parameters' count.
    pub(crate) c_fns: HashMap<DefId, Option<usize>>,
    /// Checking the arguments of a C function called through a `Ptr`
    /// (`p.call(…)`, spec 10.7).
    pub(crate) c_through: bool,
    /// C variables (`const name: Ptr<T>` in `extern c`, spec 10.7).
    pub(crate) c_vars: std::collections::HashSet<DefId>,
    /// C unions (`union Name { … }` in `extern c`, spec 10.7).
    pub(crate) c_unions: std::collections::HashSet<DefId>,
    /// Where a C union's field is named, read or changed.
    pub(crate) c_union_fields: std::collections::HashSet<u32>,
    /// How many `unsafe` blocks the code being checked is inside.
    pub(crate) in_unsafe: u32,
    pub(crate) types: HashMap<DefId, TypeInfo>,
    /// `type Handler = (on: fn(Int) -> Int)`: the anonymous type each
    /// alias stands for (spec 2.14).
    pub(crate) aliases: HashMap<DefId, Ty>,
    /// Types made from other types (spec 2.24, `made_types.rs`).
    pub(crate) made: crate::made_types::MadeTypes,
    /// Inline unions and `is` (`inline_unions.rs`).
    pub(crate) unions: crate::inline_unions::Unions,
    /// Records with an invariant: `try T(...)` may fail (spec 7.3).
    pub(crate) invariant_records: std::collections::HashSet<DefId>,
    /// Records whose invariant walks a collection (spec 7.3).
    pub(crate) costly_invariants: std::collections::HashSet<DefId>,
    /// Methods of records, unions, interfaces, capabilities and agents.
    pub(crate) methods: HashMap<DefId, HashMap<String, FnSig>>,
    /// Methods of records, unions and `extend`s not marked `pub` (10.1).
    pub(crate) private_methods: HashSet<DefId>,
    /// Methods added to built-in types with `extend` (spec 2.5), by type name.
    pub(crate) ext_methods: HashMap<String, HashMap<String, FnSig>>,
    /// The type each method added to lists, maps, sets and rings was
    /// written for (`[T]`), by kind and method: matched at each call.
    pub(crate) ext_targets: HashMap<(String, String), Ty>,
    /// A script's top-level constants, and those of them that stay its
    /// statements, as they use a capability or `try` (`module_consts.rs`).
    pub(crate) script_candidates: HashSet<DefId>,
    pub(crate) script_consts: HashSet<DefId>,
    /// `std.reflect`'s answers by call span (`reflect.rs`), and the
    /// methods `extend` added.
    pub(crate) reflect_texts: HashMap<(u32, u32), String>,
    pub(crate) reflect_bools: HashMap<(u32, u32), bool>,
    pub(crate) start_caps: HashMap<(u32, u32), String>,
    /// Provided values' keys, by span of `provide` and `T.current()` (3.12).
    pub(crate) provided: HashMap<(u32, u32), i64>,
    /// Each hook key (`key: k`, spec 3.11): the function called, the
    /// key's name and the call (`hook_keys.rs`).
    pub(crate) hook_keys: Vec<(DefId, Span, Span)>,
    /// Each `embed`, `embed_text` and `embed_dir` call (spec 10.16).
    pub(crate) embeds: Vec<crate::embeds::EmbedUse>,
    pub(crate) extended_methods: HashSet<DefId>,
    pub(crate) implements: HashMap<DefId, HashSet<DefId>>,
    /// The record types that implement `Drop` (`drops.rs`).
    pub(crate) drop_types: HashSet<DefId>,
    pub(crate) drop_notes: crate::drop_holders::Noted,
    /// The distinct types (spec 2.21, `distinct.rs`).
    pub(crate) distinct: HashSet<DefId>,
    pub(crate) display_types: HashSet<DefId>,
    /// Each type's operators (spec 2.16, `user_ops.rs`): by type and
    /// method, the other operand's type, the result's, and where.
    pub(crate) operators: HashMap<(DefId, &'static str), (Ty, Ty, Span)>,
    /// A type's second and later implementations of one operator or
    /// indexing interface, for other right operands or keys (`op_impls.rs`).
    pub(crate) more_impls: HashMap<(DefId, &'static str), Vec<crate::op_impls::Impl>>,
    /// The method each operator, index or call chose among methods written
    /// more than once (`op_impls.rs`): by the use's key, or a call's name.
    pub(crate) chosen: HashMap<(u32, u32), String>,
    /// The declared method each method call reached, by where the call's
    /// method name starts (`order.label()`, `Order.new()`).
    pub(crate) method_calls: HashMap<u32, DefId>,
    /// The values `inout self` methods are called on (spec 2.5).
    pub(crate) inout_receivers: std::collections::HashSet<(u32, u32)>,
    /// `Tensor<U>(t)` calls, and numbers given as tensors, by span
    /// (`std_tensor.rs`).
    pub(crate) tensor_casts: HashSet<(u32, u32)>,
    /// Each `ai.ask_full` call, by its span (spec 8.4).
    pub(crate) full_asks: HashSet<(u32, u32)>,
    pub(crate) as_tensors: HashMap<(u32, u32), Ty>,
    /// Types given for number-bounded parameters, checked once every
    /// literal's type is known (spec 2.9).
    pub(crate) number_checks: Vec<(DefId, Ty, Span)>,
    /// Each `Ptr<T>` written, with where, to check `T` once types are known.
    pub(crate) ptr_checks: Vec<(Ty, Span)>,
    /// Each type argument of a record made here, to check something
    /// filled it (2.9).
    pub(crate) filled_checks: Vec<(DefId, Ty, Span)>,
    /// Interface bounds met by a type not known at the call (spec 2.9):
    /// the bounds, the type given, and the call.
    pub(crate) iface_checks: Vec<(Vec<DefId>, Ty, Span)>,
    /// Generic types written with their arguments (`Box<Int>`), whose
    /// bounds are checked once every type is collected; with the value a
    /// `let` checks against the type.
    pub(crate) written_bounds: Vec<(DefId, Vec<Ty>, Span, Option<Span>)>,
    /// Each `Tensor<X>` a type is written as (spec 14.33).
    pub(crate) written_tensors: Vec<(Span, Ty)>,
    /// Type parameters already reported as missing an interface bound.
    pub(crate) params_told: HashSet<(DefId, DefId)>,
    /// Each method's `where` bounds (spec 2.9), by its type and name: the
    /// type parameter, and the bound.
    pub(crate) wheres: HashMap<(DefId, String), Vec<(DefId, crate::where_bounds::Bound)>>,
    /// The `where` bounds of the calls seen, checked once literals'
    /// types are known: the bound, the type given, the call and method.
    pub(crate) where_checks: Vec<(DefId, crate::where_bounds::Bound, Ty, Span, String)>,
    /// Each type parameter's operator bounds, as their methods (spec 2.16).
    pub(crate) param_ops: HashMap<DefId, Vec<&'static str>>,
    /// The type parameters compared with `==` or `!=`, with the operator,
    /// checked at each call for a function inside (spec 1.8).
    pub(crate) compared: HashMap<DefId, &'static str>,
    /// Each place a generic type is given its arguments (spec 1.8).
    pub(crate) types_given: Vec<TypeGiven>,
    /// The operators used on a program's own types, by `(left start,
    /// right end)`, with the method each calls; `-x` by `x`'s span; and
    /// `x op= v` by `(x start, v end)`.
    pub(crate) user_ops: HashMap<(u32, u32), &'static str>,
    pub(crate) user_negs: HashSet<(u32, u32)>,
    pub(crate) user_assigns: HashMap<(u32, u32), &'static str>,
    /// `x[k]`, `x[a:b]` and `x[k] = v` on a program's own type (`user_index.rs`).
    pub(crate) user_index: HashMap<(u32, u32), &'static str>,
    /// `t["name"]` on a table: the column's name, the row type and the
    /// field's type (`std_table.rs`).
    pub(crate) table_columns: HashMap<(u32, u32), (String, Ty, Ty)>,
    /// The variant each variant pattern names, or the type a record
    /// pattern names, by the span start of its last name: settled from
    /// the matched value's type (`patterns.rs`).
    pub(crate) pattern_variants: HashMap<u32, DefId>,
    /// What the pattern being bound may be (spec 1.12).
    pub(crate) binding: crate::destructure::Binding,
    /// Interfaces built-in types implement with `extend`, by type name.
    pub(crate) ext_implements: HashMap<String, HashSet<DefId>>,
    /// The declared capabilities each agent `can` use, by name: what its
    /// `start` takes (spec 8.8).
    pub(crate) agent_needs: HashMap<DefId, std::collections::BTreeMap<String, DefId>>,
    /// Interface bounds of each generic parameter.
    pub(crate) bounds: HashMap<DefId, Vec<DefId>>,
    /// The type parameters of each generic interface, so a method called
    /// on a `Getter<Int>` value gives an `Int` (spec 2.15).
    pub(crate) iface_generics: HashMap<DefId, Vec<DefId>>,
    /// The type arguments of each interface a type implements, by the
    /// type (or built-in type's name) and the interface: `type Word:
    /// Getter<String>` fits a `Getter<String>`, never a `Getter<Int>`.
    pub(crate) impl_args: HashMap<(String, DefId), Vec<Ty>>,
    pub(crate) locals: HashMap<DefId, Ty>,
    pub(crate) ctx: Option<Ctx>,
    /// The value of each enclosing dot lambda (`.status`).
    pub(crate) its: Vec<Ty>,
    /// Enclosing `arena` blocks (spec 6.3).
    pub(crate) arenas: Vec<Span>,
    /// The `on cores` and `on threads` loops around the code (spec 4.9).
    pub(crate) rounds: Vec<crate::loop_place::Round>,
    /// Where a `pub(read)` field is named outside its type's module.
    pub(crate) read_only_uses: std::collections::HashSet<u32>,
    /// Frozen values (spec 2.20).
    pub(crate) frozen: crate::frozen::State,
    /// The lambdas and `spawn` blocks being checked, innermost last: where
    /// each body starts, and what it is. Outside variables are copies
    /// inside them (spec 3.3, 9.5).
    pub(crate) copies: Vec<(u32, &'static str)>,
    /// The same, for each: whether it runs on a thread of its own, as a
    /// `spawn thread` does (`tasks.set_priority`, spec 9.9).
    pub(crate) own_thread: Vec<bool>,
    /// The parts of spawned calls worked out at the spawn (spec 9.1).
    pub(crate) spawns: crate::spawn_parts::SpawnParts,
    /// How deep the checker is inside the function given to `update`,
    /// which may not wait (spec 6.2).
    pub(crate) updating: u32,
    /// While a built-in method's arguments are checked: the errors of the
    /// functions given to it, which the call passes on (spec 5.2).
    pub(crate) rethrow: Option<Vec<Ty>>,
    /// Whether the lambda being checked has passed an error on with
    /// `try` or `fail` (spec 3.3).
    pub(crate) lambda_failed: bool,
    /// The value being fitted to an expected type, and the `uses` limits
    /// of function types that named functions and lambdas were given to,
    /// checked once capabilities are known (spec 3.4).
    pub(crate) fitting: Option<crate::fn_values::Made>,
    /// Whether the constant being checked is the right side of an
    /// operator on a range (`p + 1`): it need only fit an `Int` (2.1).
    pub(crate) range_operand: bool,
    pub(crate) uses_limits: Vec<(crate::fn_values::Made, Vec<String>)>,
    /// The lambdas being checked, innermost last, and what each needs.
    pub(crate) lambdas: Vec<Span>,
    pub(crate) lambda_needs: HashMap<(u32, u32), Vec<crate::capabilities::Need>>,
    /// Chains joined into one loop (spec 6.1, `joined_chains.rs`): each
    /// step's function as noted, the functions and lambdas that do more
    /// than compute, and each step settled.
    pub(crate) chain_fns: Vec<((u32, u32), crate::joined_chains::StepFn)>,
    pub(crate) loud_fns: HashSet<DefId>,
    pub(crate) loud_lambdas: HashSet<(u32, u32)>,
    pub(crate) chain_steps: HashMap<(u32, u32), crate::joined_chains::Step>,
    pub(crate) debug_args: crate::debug_args::DebugArgs,
    /// The loops around the code being checked, innermost last, with
    /// their labels (spec 4.6). A function's or lambda's body starts with
    /// none: a `break` can't leave it.
    pub(crate) loops: Vec<Option<String>>,
    /// Inside the body of a list literal's `for` (spec 2.2).
    pub(crate) in_items: bool,
    /// Inside `require`, `ensure`, `example` or `invariant` (spec 7.5).
    pub(crate) in_contract: bool,
    /// Inside `example`: a call that can fail needs no `try` (spec 7.6).
    pub(crate) in_example: bool,
    /// The record whose `invariant` is being checked.
    pub(crate) record: Option<DefId>,
    /// Field accesses that read a `secret` field (spec 2.11), and calls
    /// of `env` (spec 10.13).
    pub(crate) secret: HashSet<(u32, u32)>,
    /// Parameters marked `secret`, and variables set from a secret: their
    /// values are secrets too (spec 8.7).
    pub(crate) secret_defs: HashSet<DefId>,
    /// Which variables are given a secret, settled at the end (`secret_flow.rs`).
    pub(crate) secret_flow: crate::secret_flow::Flow,
    /// Every number literal and its (possibly still unknown) type.
    pub(crate) literals: Vec<(u32, Ty)>,
    /// Each number literal's span and text, to check it fits its type: a
    /// `Float32`, or a `Decimal<digits: …, places: …>` (`decimal_places.rs`).
    pub(crate) float_texts: Vec<(Span, String)>,
    /// The `infinity` of a `for` head's `a..infinity` (`endless.rs`).
    pub(crate) endless_head: Option<u32>,
    /// Where a range held in a value, not written as `a..b`, is read as
    /// the list of its numbers by a list method (spec 2.2, `methods.rs`).
    pub(crate) range_lists: HashSet<(u32, u32)>,
    /// Record patterns that take a dict apart by key (spec 1.12).
    pub(crate) dict_records: HashSet<(u32, u32)>,
    /// Calls whose only error, `MemoryError`, is left unhandled: a
    /// failure there is a panic (spec 5.10, `exprs.rs`).
    pub(crate) unhandled_memory: HashSet<(u32, u32)>,
    /// What a `catch` over operators covers (spec 1.8, `failures.rs`).
    pub(crate) catching: crate::failures::Catching,
    /// Constants typed `BigInt`, with their digits (`constants.rs`).
    pub(crate) big_constants: HashMap<(u32, u32), String>,
    /// Constants with an operator, exactly, for those that turn out to be
    /// floats (`constants.rs`).
    pub(crate) exact_constants: Vec<((u32, u32), crate::constants::Exact)>,
    /// The `gpu fn`s (spec 15), and `map` calls that may run on the GPU:
    /// (span, item type, captured names), settled once types are known.
    pub(crate) gpu_fns: HashSet<DefId>,
    /// Each `gpu fn`'s stage: a `map`'s, or a draw's (spec 15.3).
    pub(crate) gpu_stages: HashMap<DefId, kavach_ast::GpuStage>,
    /// Each `gpu(n) fn`'s device (spec 15.6).
    pub(crate) gpu_devices: HashMap<DefId, u64>,
    /// Each `gpu.pipeline(v, f)` call's vertex and fragment fns, by span.
    pub(crate) pipelines: HashMap<(u32, u32), (DefId, DefId)>,
    pub(crate) gpu_candidates: Vec<crate::gpu::GpuCandidate>,
    /// Every checked expression and its (possibly still unknown) type.
    pub(crate) expr_types: Vec<(Span, Ty)>,
    /// `Shared.update` calls, whose result may be left unused (spec 6.2).
    pub(crate) updates: HashSet<(u32, u32)>,
    /// Lambdas kept in a `let` whose parameters have no written types,
    /// with their type. The body is checked at the first call, once the
    /// argument types are known, or at the end of the function.
    pub(crate) deferred: HashMap<DefId, (Expr, Ty)>,
    /// The function whose body is being checked, and what each function
    /// body uses (`capabilities.rs`).
    pub(crate) current_fn: Option<DefId>,
    /// `json.decode<T>` and `ask<T>`: where, and `T`; and each call of a
    /// generic function with its type arguments (`generic_json.rs`).
    pub(crate) json_reads: Vec<(Option<DefId>, Ty, Span)>,
    /// Where each type read so far starts (`unread_generics`).
    pub(crate) read_types: HashSet<u32>,
    pub(crate) ask_reads: Vec<(Option<DefId>, Ty, Span)>,
    pub(crate) generic_calls: Vec<crate::generic_json::GenericCall>,
    /// Names brought in by `use std.<module>`, and the module (spec 14).
    pub(crate) std_modules: HashMap<DefId, String>,
    /// What each function uses, once worked out (`capabilities.rs`).
    pub(crate) fn_uses: HashMap<DefId, Vec<String>>,
    pub(crate) needs: HashMap<DefId, Vec<crate::capabilities::NeedAt>>,
    /// The functions that read the clock, then also through calls.
    pub(crate) reads_clock: HashSet<DefId>,
    /// Each `test` block (spec 11.8): what it may use (`uses`, `with`),
    /// and what it uses; `current_test` is the one being checked.
    pub(crate) test_needs: Vec<crate::capabilities::TestNeeds>,
    pub(crate) current_test: Option<usize>,
    /// The type whose `extend` block is being checked: inside the type's
    /// own package, it sees the type's private fields (spec 10.1).
    pub(crate) extending: Option<DefId>,
    /// The tags for literals, and each literal written (spec 10.15).
    pub(crate) literal_tags: HashMap<DefId, crate::literals::LiteralTag>,
    pub(crate) literal_uses: Vec<crate::literals::LiteralUse>,
    /// Standard calls the interpreter checks against a `require` (7.7).
    pub(crate) known_calls: Vec<crate::KnownCheck>,
    /// Numbers in types (spec 2.9, `sizes.rs`).
    pub(crate) sizes: crate::sizes::Sizes,
    /// Capabilities outside functions' bodies (`cap_parts.rs`).
    pub(crate) caps: crate::cap_parts::CapParts,
    /// What each part of a tag's content gives (spec 1.16, `markup.rs`).
    pub(crate) content: HashMap<(u32, u32), crate::markup::ContentPlan>,
}

impl<'a> Checker<'a> {
    pub(crate) fn new(res: &'a Resolution, opts: Options) -> Self {
        let decl = res.declared().collect();
        Checker {
            res,
            opts,
            inf: Infer::default(),
            errors: Vec::new(),
            warnings: Vec::new(),
            decl,
            fns: HashMap::new(),
            c_fns: Default::default(),
            c_through: false,
            c_vars: Default::default(),
            c_unions: Default::default(),
            c_union_fields: Default::default(),
            in_unsafe: 0,
            types: HashMap::new(),
            aliases: HashMap::new(),
            made: Default::default(),
            unions: Default::default(),
            costly_invariants: Default::default(),
            invariant_records: Default::default(),
            methods: HashMap::new(),
            private_methods: HashSet::new(),
            ext_methods: HashMap::new(),
            ext_targets: HashMap::new(),
            script_candidates: HashSet::new(),
            script_consts: HashSet::new(),
            reflect_texts: HashMap::new(),
            reflect_bools: HashMap::new(),
            start_caps: HashMap::new(),
            provided: HashMap::new(),
            hook_keys: Vec::new(),
            embeds: Vec::new(),
            extended_methods: HashSet::new(),
            implements: HashMap::new(),
            drop_types: HashSet::new(),
            drop_notes: Default::default(),
            distinct: HashSet::new(),
            display_types: HashSet::new(),
            operators: HashMap::new(),
            more_impls: HashMap::new(),
            chosen: HashMap::new(),
            method_calls: HashMap::new(),
            inout_receivers: Default::default(),
            tensor_casts: HashSet::new(),
            full_asks: HashSet::new(),
            as_tensors: HashMap::new(),
            number_checks: Vec::new(),
            ptr_checks: Vec::new(),
            filled_checks: Vec::new(),
            iface_checks: Vec::new(),
            written_bounds: Vec::new(),
            written_tensors: Vec::new(),
            params_told: HashSet::new(),
            wheres: HashMap::new(),
            where_checks: Vec::new(),
            param_ops: HashMap::new(),
            compared: HashMap::new(),
            types_given: Vec::new(),
            user_ops: HashMap::new(),
            user_negs: HashSet::new(),
            user_assigns: HashMap::new(),
            user_index: HashMap::new(),
            table_columns: HashMap::new(),
            pattern_variants: HashMap::new(),
            binding: Default::default(),
            ext_implements: HashMap::new(),
            agent_needs: HashMap::new(),
            bounds: HashMap::new(),
            iface_generics: HashMap::new(),
            impl_args: HashMap::new(),
            locals: HashMap::new(),
            ctx: None,
            its: Vec::new(),
            arenas: Vec::new(),
            rounds: Vec::new(),
            read_only_uses: Default::default(),
            frozen: Default::default(),
            copies: Vec::new(),
            own_thread: Vec::new(),
            spawns: Default::default(),
            updating: 0,
            rethrow: None,
            lambda_failed: false,
            fitting: None,
            range_operand: false,
            uses_limits: Vec::new(),
            lambdas: Vec::new(),
            lambda_needs: HashMap::new(),
            chain_fns: Vec::new(),
            loud_fns: HashSet::new(),
            loud_lambdas: HashSet::new(),
            chain_steps: HashMap::new(),
            debug_args: Default::default(),
            loops: Vec::new(),
            in_items: false,
            in_contract: false,
            in_example: false,
            record: None,
            secret: HashSet::new(),
            secret_defs: HashSet::new(),
            secret_flow: Default::default(),
            literals: Vec::new(),
            float_texts: Vec::new(),
            endless_head: None,
            range_lists: HashSet::new(),
            dict_records: HashSet::new(),
            unhandled_memory: HashSet::new(),
            catching: Default::default(),
            big_constants: HashMap::new(),
            exact_constants: Vec::new(),
            gpu_fns: HashSet::new(),
            gpu_stages: HashMap::new(),
            gpu_devices: HashMap::new(),
            pipelines: HashMap::new(),
            gpu_candidates: Vec::new(),
            expr_types: Vec::new(),
            updates: HashSet::new(),
            deferred: HashMap::new(),
            current_fn: None,
            json_reads: Vec::new(),
            read_types: HashSet::new(),
            ask_reads: Vec::new(),
            generic_calls: Vec::new(),
            std_modules: HashMap::new(),
            fn_uses: HashMap::new(),
            needs: HashMap::new(),
            reads_clock: HashSet::new(),
            test_needs: Vec::new(),
            current_test: None,
            extending: None,
            literal_tags: HashMap::new(),
            literal_uses: Vec::new(),
            known_calls: Vec::new(),
            sizes: Default::default(),
            caps: Default::default(),
            content: HashMap::new(),
        }
    }

    pub(crate) fn error(&mut self, span: Span, code: Code, message: impl Into<String>) {
        self.errors.push(Diagnostic {
            code,
            message: message.into(),
            span,
        });
    }

    pub(crate) fn fresh(&mut self) -> Ty {
        self.inf.fresh(VarKind::Any)
    }

    pub(crate) fn def_name(&self, def: DefId) -> &str {
        &self.res.defs[def].name
    }
}

/// The `impl_args` key of a declared type.
pub(crate) fn impl_key_adt(def: DefId) -> String {
    format!("#{def:?}")
}
