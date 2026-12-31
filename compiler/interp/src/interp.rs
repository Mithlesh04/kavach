// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The interpreter's state, and each call's frame. Calling a function
//! with its contracts is in `call_frames.rs`; the two ways to run a file,
//! `main` and tests, are in `run.rs`.

use crate::fast_map::FastMap;
use crate::files::ReadPlace;
use crate::value::{Flow, Value};
use kavach_ast::*;
use kavach_checker::Prim;
use kavach_driver::Compiled;
use kavach_resolver::DefId;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// The panic of a call that ran past its time budget (spec 11.9).
pub(crate) const OUT_OF_BUDGET: &str = "did not finish within its time budget (spec 11.9)";

pub(crate) struct Frame<'a> {
    pub(crate) vars: crate::vars::Vars<'a>,
    pub(crate) self_value: Option<Value<'a>>,
    pub(crate) its: Vec<Value<'a>>,
    /// The tasks spawned by this call, waited for when it returns
    /// (spec 9.2).
    pub(crate) spawned: Vec<std::sync::Arc<crate::tasks::TaskHandle<'a>>>,
    /// Set when this call returns: a `Task` it handed out was cancelled
    /// then (spec 9.2, 9.6). Made at its first spawn.
    pub(crate) returned: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
    /// The type arguments of this call of a generic function
    /// (`generics.rs`).
    pub(crate) generics: HashMap<DefId, kavach_checker::Ty>,
    /// A hook's id, for `site_id()` (spec 3.11); `None` elsewhere.
    pub(crate) site: Option<i64>,
}

pub(crate) struct Interp<'a> {
    pub(crate) c: &'a Compiled,
    pub(crate) decl: FastMap<u32, DefId>,
    pub(crate) fns: FastMap<DefId, &'a FnDecl>,
    pub(crate) records: FastMap<DefId, &'a TypeDecl>,
    pub(crate) unions: FastMap<DefId, &'a TypeDecl>,
    /// Agents and declared capabilities (spec 8.2, 8.3).
    pub(crate) agents: HashMap<DefId, &'a AgentDecl>,
    pub(crate) capabilities: HashMap<DefId, &'a CapabilityDecl>,
    /// The agents whose handlers are running, innermost last: capability
    /// calls go to the last one's implementations.
    pub(crate) running: Vec<Rc<crate::agents::Running<'a>>>,
    /// The running event's capability calls under way here, innermost last
    /// (spec 8.5): what their implementations do isn't journaled, clock
    /// reads and waits too, the outermost call's outcome is.
    pub(crate) calls: Vec<kavach_runtime_core::journal::Call>,
    /// Where in the event this task is (decision 0312).
    pub(crate) place: kavach_runtime_core::journal::Place,
    /// While a `limit` rule is checked: the totals `sum` and `count` see.
    pub(crate) totals: Option<crate::guard::Totals<'a>>,
    /// `kavach run --dry-run` (spec 8.5): the built-in capabilities are
    /// the fakes in `fake`, or refused. And how many calls it has
    /// answered (each answer's seed).
    pub(crate) dry_run: bool,
    /// Running tests: no action may change the machine (spec 14.25), and
    /// `room_for` asks for at most 1 GB (11.9).
    pub(crate) no_changes: bool,
    /// Whether a failed contract shows its values (spec 7.4): only as
    /// `kavach run` runs a program, never `kavach test`.
    pub(crate) shows_values: bool,
    pub(crate) dry_calls: u64,
    /// `[log]` from `kavach.toml` (spec 14.12), read on the first event.
    pub(crate) log: Option<kavach_runtime_core::log::Settings>,
    /// Methods by type: records and unions by definition, built-in types
    /// extended with `extend` by name.
    pub(crate) methods: FastMap<DefId, FastMap<&'a str, &'a FnDecl>>,
    pub(crate) ext_methods: FastMap<String, FastMap<&'a str, &'a FnDecl>>,
    /// Module constants worked out so far, and those being worked out
    /// (`module_consts.rs`).
    pub(crate) consts: FastMap<DefId, Value<'a>>,
    pub(crate) consts_busy: std::collections::HashSet<DefId>,
    pub(crate) frames: Vec<Frame<'a>>,
    /// `result` while checking `ensure` (spec 7.2).
    pub(crate) result: Vec<Value<'a>>,
    /// The record whose `invariant` is being checked (spec 7.3).
    pub(crate) invariant_of: Vec<Value<'a>>,
    /// A place is emptied for a moment while its list changes in place:
    /// invariants are checked when the list is put back (spec 7.3).
    pub(crate) emptying: bool,
    /// The `try` and `catch` being worked out, each by where it is and
    /// its frame: a stream opened in one sends a failed read there while
    /// it is still being worked out (spec 2.22, `files.rs`).
    pub(crate) read_places: Vec<ReadPlace>,
    /// `c[k] += a` on a program's own type is `c[k] = c[k].add(a)`
    /// (spec 2.16): the receiver `c[k]`, by its span, is the place's
    /// value, so its keys are worked out once (spec 3.10).
    pub(crate) held_receiver: Option<((u32, u32), Value<'a>)>,
    /// The functions a panic left, for a crash report (spec 14.30), and
    /// where in the library it happened (5.6).
    pub(crate) panic_trail: crate::panic_places::PanicTrail,
    pub(crate) out: String,
    pub(crate) err: String,
    /// Loop rounds and calls so far, and the most allowed (generated
    /// tests give each call a budget, spec 11.9).
    pub(crate) steps: u64,
    pub(crate) step_limit: Option<u64>,
    /// Names brought in by `use std.<module>`, and the module (spec 14).
    pub(crate) std_modules: FastMap<DefId, String>,
    /// The program's command-line arguments (`cli.args`, spec 14.6).
    pub(crate) args: Vec<String>,
    /// `kavach run --fn name` (spec 10.9): the function run instead of
    /// `main`.
    pub(crate) entry: Option<(String, Option<usize>)>,
    /// A `test` block's scripted answers, `with Ai = fake(answers: [...])`
    /// (spec 11.8): those left, and how many were given. The tasks the
    /// test spawns take theirs from the same ones.
    pub(crate) ai_script: Option<Rc<RefCell<crate::fake_script::Answers<'a>>>>,
    /// What the running `test` block scripted, for native code if it
    /// reaches C (spec 11.2).
    pub(crate) native_script: crate::fake_script::NativeScript,
    /// A `test` block's answers to approval requests, `approvals: [yes,
    /// no]` (spec 11.8), its tasks' too.
    pub(crate) approval_script: Option<Rc<RefCell<kavach_runtime_core::agents::ScriptedApprovals>>>,
    /// The scenario an agent's exploration runs now (spec 11.6).
    pub(crate) scene: Option<Rc<RefCell<crate::testing::explore::Scene>>>,
    /// Running a generated test: the terminal gives no input.
    pub(crate) testing: bool,
    /// Running a `test` block without `with Ai = real`: each `ask` gives
    /// a generated answer (spec 11.8).
    pub(crate) fake_ai: bool,
    /// The tasks of this run, and which one this is (spec 9). `None`
    /// runs a spawned task at once, as before tasks took turns.
    pub(crate) tasks: Option<crate::tasks::Tasks<'a>>,
    pub(crate) task: kavach_runtime_core::tasks::TaskId,
    /// The folders file access is kept inside (`uses Fs("./data")`, spec
    /// 8.1), resolved, and the programs that may run (`uses
    /// Process("git")`, 14.23): one for each such call running.
    pub(crate) fs_scopes: Vec<kavach_runtime_core::fs_scope::Scope>,
    /// Where `std.test`'s `Gen` choices come from (`test_random`, spec
    /// 14.7): seeded from the test run for each `sample` call.
    pub(crate) gen_rng: crate::testing::values::Rng,
    /// Where `random_bits` comes from (spec 14.15): `None` for the
    /// system's secure generator; under `kavach test`, the `Random` fake,
    /// seeded for each test and case so it can be repeated (11.5).
    pub(crate) random: Option<crate::testing::values::Rng>,
    /// The `inout` parameters of the call that just returned, for its
    /// caller to write back (spec 3.9): name, position, last value.
    pub(crate) inout_out: Vec<(&'a str, usize, Value<'a>)>,
    /// The lists the running `on threads` round writes only its own slot
    /// of, and what it wrote there (`on_threads.rs`, spec 4.9).
    pub(crate) round_slots: Vec<crate::on_threads::LentSlot<'a>>,
    /// The record made under `try` or `catch` right now, by its call's
    /// span: its broken invariant fails instead of panicking (spec 7.3).
    pub(crate) checked_ctor: Option<Span>,
    /// The type arguments for the generic function about to be called.
    pub(crate) next_generics: Option<HashMap<DefId, kavach_checker::Ty>>,
    /// The built-in types a generated test puts in for a generic
    /// function's or type's parameters (spec 11.2), for making values.
    pub(crate) filled: HashMap<DefId, kavach_checker::Ty>,
    /// The number of the generated case running, for the watchdog to stop
    /// it (`run.rs`); 0 outside one.
    pub(crate) case: u64,
    /// Whether the failure travelling now was raised by `fail` or `try` in
    /// the running function, so it leaves the function: a call's `catch`
    /// handles only the call's own error (spec 5.3). A call boundary
    /// clears it.
    pub(crate) leaving: bool,
    /// A generated test's files and clock (spec 11.5), shared by its tasks.
    pub(crate) fake: Option<Rc<std::cell::RefCell<crate::fakes::World>>>,
    /// A test's frozen clock (spec 14.4), shared by its tasks.
    pub(crate) frozen: crate::std_time::Frozen,
    /// A call reached a C function, which runs only in native code:
    /// generated tests then skip the function they called (spec 11.2).
    pub(crate) reached_c: bool,
    /// A cancelled task running its `drop`s (spec 9.6): no stop point
    /// stops them.
    pub(crate) cleaning: bool,
    /// Values whose last holder has ended, waiting for their `drop`
    /// (`drops.rs`), each task's own; tasks share the table.
    pub(crate) drops: Rc<crate::drops::Waiting<'a>>,
    /// The record types that implement `Drop`.
    pub(crate) drop_types: std::collections::HashSet<DefId>,
    /// What a shell of each record type does with its fields (`shells.rs`).
    pub(crate) shells: std::collections::HashMap<DefId, Rc<[crate::shells::Part]>>,
    /// The variables each running block made, innermost last.
    pub(crate) block_lets: Vec<Vec<DefId>>,
    /// Inside a `drop`: the queued values before this index wait for it.
    pub(crate) drop_floor: usize,
    /// What the handles of each agent share (decision 0313).
    pub(crate) handles: crate::agents::Handles<'a>,
    /// The journaled events (spec 8.5) this task is in, innermost last:
    /// the calls it makes go to the journal under the last one.
    pub(crate) events: Vec<i64>,
    /// `kavach run --hot`: the program's generations (`hot.rs`).
    pub(crate) hot: Option<Box<crate::hot::Hot<'a>>>,
    /// In a plugin's host program (spec 8.10): how its capability calls
    /// reach the game.
    pub(crate) plugin_ask: Option<crate::plugin_child::Ask<'a>>,
    /// The NaN watch (spec 5.9), for this program only: a test harness
    /// runs many programs in one process at once.
    pub(crate) watch_nan: bool,
    /// A spawned call's parts worked out before its task started (spec
    /// 9.1), by span: `eval` gives each once instead of working it out.
    pub(crate) held: crate::tasks::Held<'a>,
    /// The values `provide` gives the code running now, by their type's
    /// key, innermost last (spec 3.12); a spawned task copies them.
    pub(crate) provided: Vec<(i64, Value<'a>)>,
    /// The implementations the running `test` block gives capabilities,
    /// by name (spec 11.8); a spawned task copies them.
    pub(crate) test_impls: Vec<(String, Value<'a>)>,
    /// The names each lambda's body uses, by generation and the body's
    /// span, worked out once (`eval.rs`, spec 3.3).
    pub(crate) lambda_uses: HashMap<(usize, u32, u32), Rc<[DefId]>>,
    /// The checker's facts in fast maps, for the running generation.
    pub(crate) tables: Rc<crate::tables::Tables<'a>>,
    /// Emptied lists of a call's arguments, kept for later calls, with
    /// and without their names (`call_frames.rs`).
    pub(crate) spare_args: Vec<crate::calls::Args<'a>>,
    pub(crate) spare_values: Vec<Vec<Value<'a>>>,
    /// Emptied variables of ended calls and blocks, kept for later ones
    /// (`drops.rs`, `stmts.rs`), so most make no lists for them.
    pub(crate) spare_vars: Vec<crate::vars::Vars<'a>>,
    pub(crate) spare_lets: Vec<Vec<DefId>>,
    /// The `Shared` values lent to the updates running (`shared_update.rs`).
    pub(crate) lent: Vec<crate::shared_update::Lent<'a>>,
}

impl<'a> Interp<'a> {
    pub(crate) fn new(c: &'a Compiled) -> Self {
        crate::json::set_json_type(c.resolution.builtin_type("std.json", "Json"));
        let decl = c.resolution.declared().collect();
        let mut i = Interp {
            c,
            decl,
            fns: FastMap::default(),
            records: FastMap::default(),
            unions: FastMap::default(),
            agents: HashMap::new(),
            capabilities: HashMap::new(),
            running: Vec::new(),
            calls: Vec::new(),
            place: Default::default(),
            totals: None,
            handles: Default::default(),
            dry_run: false,
            no_changes: false,
            shows_values: false,
            dry_calls: 0,
            log: None,
            methods: FastMap::default(),
            ext_methods: FastMap::default(),
            consts: FastMap::default(),
            consts_busy: Default::default(),
            frames: vec![Frame {
                vars: Default::default(),
                self_value: None,
                its: Vec::new(),
                spawned: Vec::new(),
                returned: None,
                generics: HashMap::new(),
                site: None,
            }],
            result: Vec::new(),
            invariant_of: Vec::new(),
            emptying: false,
            read_places: Vec::new(),
            held_receiver: None,
            panic_trail: Default::default(),
            out: String::new(),
            err: String::new(),
            steps: 0,
            step_limit: None,
            std_modules: FastMap::default(),
            args: Vec::new(),
            entry: None,
            ai_script: None,
            native_script: Default::default(),
            approval_script: None,
            scene: None,
            testing: false,
            fake_ai: false,
            tasks: None,
            task: 0,
            fs_scopes: Vec::new(),
            gen_rng: crate::testing::values::Rng::new(0),
            random: None,
            inout_out: Vec::new(),
            round_slots: Vec::new(),
            checked_ctor: None,
            next_generics: None,
            filled: HashMap::new(),
            case: 0,
            leaving: false,
            fake: None,
            frozen: None,
            reached_c: false,
            cleaning: false,
            drops: Rc::default(),
            drop_types: std::collections::HashSet::new(),
            shells: Default::default(),
            block_lets: Vec::new(),
            drop_floor: 0,
            events: Vec::new(),
            hot: None,
            plugin_ask: None,
            watch_nan: false,
            held: Vec::new(),
            provided: Vec::new(),
            test_impls: Vec::new(),
            lambda_uses: HashMap::new(),
            tables: Rc::new(crate::tables::Tables::of(c)),
            spare_args: Vec::new(),
            spare_values: Vec::new(),
            spare_vars: Vec::new(),
            spare_lets: Vec::new(),
            lent: Vec::new(),
        };
        i.collect();
        i.collect_std_modules();
        i
    }

    /// Counts one loop round or call against the time budget.
    pub(crate) fn step(&mut self, span: Span) -> Result<(), Flow<'a>> {
        self.stop_point()?;
        self.count_step(span)
    }

    /// Counts one round or call against the time budget, with no stop
    /// point: a lambda's call (spec 11.9).
    pub(crate) fn count_step(&mut self, span: Span) -> Result<(), Flow<'a>> {
        self.steps += 1;
        match self.step_limit {
            Some(limit) if self.steps > limit => Err(self.panic(OUT_OF_BUDGET, span)),
            // Stopped by the clock, as on a slow machine (11.9).
            Some(_) if crate::run::stopped(self.case) => Err(self.panic(OUT_OF_BUDGET, span)),
            _ => Ok(()),
        }
    }

    /// Whether `kavach test` runs this: a generated case, or an example or
    /// `test` block, whose random numbers are always drawn from a seed.
    pub(crate) fn under_test(&self) -> bool {
        self.testing || self.random.is_some()
    }

    pub(crate) fn frame(&mut self) -> &mut Frame<'a> {
        self.frames.last_mut().expect("a frame")
    }

    pub(crate) fn panic(&self, message: impl Into<String>, span: Span) -> Flow<'a> {
        Flow::Panic(self.hide_secrets(message.into(), span), span)
    }

    /// `message` of a panic at `span`, with no values when it is about a
    /// secret (spec 8.7).
    pub(crate) fn hide_secrets(&self, message: String, span: Span) -> String {
        if !(self.c.made.secret_panics).contains(&(span.start, span.end)) {
            return message;
        }
        let mut hidden = String::new();
        let _ = kavach_runtime_core::hide_values(&message, &mut hidden);
        hidden
    }

    pub(crate) fn text(&self, span: Span) -> &'a str {
        span.text(&self.c.src)
    }

    pub(crate) fn literal_type(&self, span: Span) -> Prim {
        // A literal of a generic number type: the running call's (2.9).
        if let Some(p) = self.tables.param_literals.get(&span.start)
            && let kavach_checker::Ty::Prim(prim) = self.concrete(&kavach_checker::Ty::Param(*p))
        {
            return prim;
        }
        (self.tables.literals.get(&span.start))
            .copied()
            .unwrap_or(Prim::Int)
    }

    /// What the name used at `at` stands for.
    #[inline]
    pub(crate) fn use_at(&self, at: u32) -> Option<DefId> {
        self.tables.uses.get(&at).copied()
    }

    /// The type the checker gave the expression with type key `key`.
    #[inline]
    pub(crate) fn type_at(&self, key: &(u32, u32)) -> Option<&'a kavach_checker::Ty> {
        self.tables.types.get(key).copied()
    }

    pub(crate) fn str_value(&self, text: &str) -> Value<'a> {
        Value::Str(Rc::new(text.to_string()))
    }
}
