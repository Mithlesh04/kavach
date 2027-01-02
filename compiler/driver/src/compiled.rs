// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Where things are in a compiled program: the file and line of a byte
//! offset, the program's own items, and its messages rendered; and
//! `Compiled` itself, what the stages found.

use crate::operators;
use crate::render::{display_path, render_at};
use crate::std_modules::is_builtin;
use crate::{
    AiPriceKey, Config, Constant, Contracts, Embedded, LiteralFix, Message, Prim, Severity,
    SourceFile, Ty,
};
use kavach_ast::{Code, File, Item, Span};
use kavach_resolver::Resolution;
use std::collections::HashMap;

/// A checked program: one file, or every file of a project parsed as one
/// source (`files` says where each starts). `messages` holds errors and
/// warnings from every stage.
pub struct Compiled {
    pub src: String,
    /// Where each line of `src` ends, for `line_of`.
    pub(crate) line_ends: Vec<u32>,
    /// The entry file.
    pub path: String,
    pub files: Vec<SourceFile>,
    pub file: File,
    pub resolution: Resolution,
    pub literal_types: HashMap<u32, Prim>,
    /// Number literals typed by a generic number parameter (spec 2.9).
    pub param_literals: HashMap<u32, kavach_resolver::DefId>,
    /// Constants typed `BigInt`, as digits, by span (spec 2.1).
    pub big_constants: HashMap<(u32, u32), String>,
    /// Float constants rounded once from their exact value (decision 0043).
    pub float_constants: HashMap<(u32, u32), f64>,
    /// Constants that fit their type though a step of them doesn't.
    pub fitted_constants: HashMap<(u32, u32), (Prim, String)>,
    /// The `map` calls that may run on the GPU (spec 15.2), by span.
    pub gpu_maps: std::collections::HashSet<(u32, u32)>,
    /// Each `gpu.pipeline(v, f)` call's vertex and fragment fns, by span
    /// (spec 15.3).
    pub gpu_pipelines: HashMap<(u32, u32), (kavach_resolver::DefId, kavach_resolver::DefId)>,
    /// The parts of spawned calls worked out before their tasks start
    /// (spec 9.1), by span.
    pub spawn_parts: std::collections::HashSet<(u32, u32)>,
    /// The type of every checked expression, by span `(start, end)`.
    pub expr_types: HashMap<(u32, u32), Ty>,
    /// The methods chains call on a program's own types (`operators.rs`).
    pub chain_ops: operators::ChainOps,
    /// The declared method each method call reached, by where the call's
    /// method name starts (`kavach_checker::Checked::method_calls`).
    pub method_calls: HashMap<u32, kavach_resolver::DefId>,
    /// The values `inout self` methods are called on, by span
    /// (`kavach_checker::InoutPlaces`, spec 2.5).
    pub inout_receivers: std::collections::HashSet<(u32, u32)>,
    /// Every `inout` argument, and those values.
    pub inout_args: std::collections::HashSet<(u32, u32)>,
    /// The `inout` places nothing reads once their call has failed
    /// (`kavach_checker::InoutPlaces`, spec 3.9).
    pub unread_on_failure: std::collections::HashSet<(u32, u32)>,
    /// `std.reflect`'s lists as JSON, and `has_member`'s answers, by call
    /// span (spec 14.32).
    pub reflect_texts: HashMap<(u32, u32), String>,
    pub reflect_bools: HashMap<(u32, u32), bool>,
    /// The capability key each `start` argument is for, by the name's
    /// span (`kavach_checker::Checked::start_caps`, spec 8.8).
    pub start_caps: HashMap<(u32, u32), String>,
    /// Each embedded file's data, by call span, and every file read
    /// (spec 10.16).
    pub embedded: HashMap<(u32, u32), Embedded>,
    pub embedded_files: Vec<std::path::PathBuf>,
    /// Each embedded path's span and the file or folder it names, which
    /// an editor shows as a link.
    pub embed_links: Vec<(Span, std::path::PathBuf)>,
    /// The capabilities each function uses, written or inferred (spec 8.1).
    pub uses: HashMap<kavach_resolver::DefId, Vec<String>>,
    /// The functions that read the clock, directly or through calls.
    pub reads_clock: std::collections::HashSet<kavach_resolver::DefId>,
    /// Each step of a chain, by its call's span (spec 6.1).
    pub chain_steps: HashMap<(u32, u32), kavach_checker::ChainStep>,
    /// The type of each field, by record or variant and field name.
    pub field_types: HashMap<(kavach_resolver::DefId, String), Ty>,
    /// The type of every local variable, by its definition.
    pub local_types: HashMap<kavach_resolver::DefId, Ty>,
    /// Each function's result and error types (`Checked::fn_results`).
    pub fn_results: HashMap<kavach_resolver::DefId, (Ty, Option<Ty>)>,
    /// The record types that implement `Drop` (spec 6.1).
    pub drop_types: std::collections::HashSet<kavach_resolver::DefId>,
    /// The records with an `invariant` (spec 7.3).
    pub invariant_records: std::collections::HashSet<kavach_resolver::DefId>,
    /// The types whose values may be or hold a `Drop` value.
    pub drop_holders: kavach_checker::DropHolders,
    /// The types that implement `Display`, shown by their `display` (1.11).
    pub display_types: std::collections::HashSet<kavach_resolver::DefId>,
    /// Each agent's `model`, by the agent's name (decision 0056).
    pub agent_models: HashMap<String, kavach_checker::AiModel>,
    /// Each `ask`'s own `model:`, by the call's span.
    pub ask_models: HashMap<(u32, u32), kavach_checker::AiModel>,
    /// Each model's provider's expression, by its span (decision 0140).
    pub ai_providers: HashMap<(u32, u32), kavach_ast::Expr>,
    /// Each model as written, with where, for its provider's `check`.
    pub ai_written: Vec<(kavach_ast::Span, kavach_checker::AiModel)>,
    /// Each `ai.ask_full` call, by its span (spec 8.4).
    pub full_asks: std::collections::HashSet<(u32, u32)>,
    /// Each model's price, by its provider's place and its name, as its
    /// provider's `price` gave it when the program was built (spec 8.4,
    /// *Prices*): the JSON of a `Price`, or `null`. Set once, by
    /// `kavach_interp::check_literals`.
    pub ai_prices: std::sync::OnceLock<HashMap<AiPriceKey, kavach_runtime_core::json::Tree>>,
    /// Each agent's `settings`, as written (decision 0060).
    pub agent_settings: HashMap<String, kavach_checker::AgentSetup>,
    /// Each tagged literal, for its tag's checker (spec 10.15), which the
    /// interpreter runs (`kavach_interp::check_literals`).
    pub literal_uses: Vec<kavach_checker::LiteralUse>,
    /// Calls of standard functions whose `require`s read only known
    /// arguments, which `kavach_interp::check_literals` checks (7.7).
    pub known_calls: Vec<kavach_checker::KnownCheck>,
    /// The value each literal's checker gave, by the literal's text's span,
    /// when its checker gives one (decision 0163). Set once, by
    /// `kavach_interp::check_literals`.
    pub literal_values: std::sync::OnceLock<HashMap<(u32, u32), Constant>>,
    /// The fixes literals' checkers suggested (spec 10.15). Set once, by
    /// `kavach_interp::check_literals`.
    pub literal_fixes: std::sync::OnceLock<Vec<LiteralFix>>,
    /// Numbers in types (spec 2.9): limits, checks and number arguments.
    pub numbers: kavach_checker::Settled,
    /// Each `x.freeze(key: k)` and `f.unfreeze(key: k)`, by span: the
    /// first makes a sealed value, the second checks its key while
    /// running (spec 2.20, decision 0169).
    pub sealed_calls: std::collections::HashSet<(u32, u32)>,
    /// Inline unions' members and type checks (spec 2.6, 2.15).
    pub unions: kavach_checker::UnionFacts,
    /// Types made from other types and their values (spec 2.24).
    pub made: kavach_checker::MadeFacts,
    /// The number of each place a hook is called, by span (spec 3.11).
    pub hook_sites: HashMap<(u32, u32), i64>,
    /// The type a `provide` or `T.current()` is for, by span (spec 3.12).
    pub provided: HashMap<(u32, u32), i64>,
    /// What each part of a tag's content gives (spec 1.16).
    pub content: HashMap<(u32, u32), kavach_checker::ContentPlan>,
    /// Where a range held in a value is read as the list of its numbers
    /// (spec 2.2, `kavach_checker::Checked::range_lists`).
    pub range_lists: std::collections::HashSet<(u32, u32)>,
    /// Calls whose only error, `MemoryError`, is left unhandled: a
    /// failure there is a panic (spec 5.10).
    pub unhandled_memory: std::collections::HashSet<(u32, u32)>,
    /// Failing calls a `catch` around their operator handles (spec 1.8).
    pub caught_operands: std::collections::HashSet<(u32, u32)>,
    /// The program's `kavach.toml` (spec 10.4), read once when compiling:
    /// the defaults without one, or when it can't be read. Lowering takes
    /// its `[log]`, `[run]`, `[build]` and agent settings from here.
    pub config: Config,
    /// Whether the program is watched for NaN (spec 5.9): `--watch-nan`,
    /// or `[run] watch_nan`.
    pub watch_nan: bool,
    /// The contracts native code checks (spec 7.4): all, unless
    /// `kavach build --release` asks for fewer.
    pub contracts: Contracts,
    /// Whether native code records the error trace (spec 5.8): only
    /// `kavach run --native`'s, a debug kind (decision 0258).
    pub error_trace: bool,
    /// Whether native code shows a failed contract's values (spec 7.4):
    /// `kavach run --native`'s, and an unoptimized build's.
    pub contract_values: bool,
    pub messages: Vec<Message>,
}

impl Compiled {
    pub fn has_errors(&self) -> bool {
        self.messages.iter().any(|m| m.severity == Severity::Error)
    }

    /// Whether a warning stops `kavach build --release` (spec 12.7): any but
    /// the length of a file in no project, which nothing could allow (12.1).
    /// A function's length names the function; a file's has no width.
    pub fn has_release_warnings(&self) -> bool {
        let lone = self.config.root.is_none();
        let of_file = |m: &Message| m.code == Code::TooLong.as_str() && m.span.start == m.span.end;
        (self.messages.iter()).any(|m| m.severity == Severity::Warning && !(lone && of_file(m)))
    }

    /// The program made ready to run: a collection that a record is made
    /// again with grows where it is (`kavach_checker::grow_in_place`). The
    /// syntax tree is no longer as written, so no tool that reads or
    /// changes a program calls this.
    pub fn grow_in_place(&mut self) {
        if !self.drop_types.is_empty() {
            return;
        }
        let texts = &self.numbers.texts;
        let known = kavach_checker::Known {
            src: &self.src,
            resolution: &mut self.resolution,
            expr_types: &mut self.expr_types,
            local_types: &mut self.local_types,
            invariants: &self.invariant_records,
            method_calls: &self.method_calls,
            inout_args: &self.inout_args,
            texts: &|at| texts.contains_key(&(at.start, at.end)),
        };
        kavach_checker::grow_in_place(&mut self.file, known);
    }

    /// All messages, rendered for a terminal.
    pub fn render(&self) -> String {
        self.messages
            .iter()
            .map(|m| {
                let f = self.file_at(m.span.start);
                render_at(&self.src, &display_path(&f.path), f.first_line, m)
            })
            .collect()
    }

    /// The file and line of a byte offset, the file as messages show it
    /// (`display_path`): for a panic's `at …` and `debug`.
    pub fn shown_location(&self, offset: u32) -> (String, usize) {
        let (path, line) = self.location(offset);
        (display_path(path), line)
    }

    fn file_at(&self, offset: u32) -> &SourceFile {
        let i = self
            .files
            .partition_point(|f| f.start <= offset)
            .saturating_sub(1);
        &self.files[i]
    }

    /// The items of the file the program names `path`, as it was given.
    pub fn items_in(&self, path: &str) -> &[Item] {
        let Some(k) = self.files.iter().position(|f| f.path == path) else {
            return &[];
        };
        let end = self.files.get(k + 1).map_or(u32::MAX, |f| f.start);
        let items = &self.file.items;
        let a = items.partition_point(|i| i.span.start < self.files[k].start);
        let b = items.partition_point(|i| i.span.start < end);
        &items[a..b]
    }

    /// The module whose tests `kavach test <path>` runs, and whose functions
    /// `--fn` names (spec 11.9, 10.9): the one of a project's file. `None`
    /// is the whole program: the project's main file, a library's root, and
    /// a file in no project.
    pub fn asked_module(&self, path: &str) -> Option<usize> {
        let layout = crate::Layout::of(self.config.root.as_deref()?).ok()?;
        let full = std::fs::canonicalize(path).ok()?;
        if full == layout.entry() || !(layout.holds(&full) || layout.holds_story(&full)) {
            return None;
        }
        let file = self.files.iter().find(|f| f.path == path)?;
        Some(self.resolution.module_at(file.start))
    }

    /// Why running the file at `path` would run nothing (spec 10.5): it has
    /// no `main` and no statements, or it is a module of a program that
    /// starts at another file. `None` when there is something to run.
    pub fn nothing_to_run(&self, path: &str) -> Option<String> {
        use kavach_ast::ItemKind;
        let items = self.items_in(path);
        let entry = self.files.first().is_none_or(|f| f.path == path);
        let starts = items.iter().any(|i| match &i.kind {
            ItemKind::Fn(f) => f.name.name == "main",
            ItemKind::Stmt(_) => true,
            _ => false,
        });
        if entry && (starts || items.is_empty()) {
            return None;
        }
        let tests = items.iter().any(|i| matches!(i.kind, ItemKind::Test(_)));
        let help = match (tests, entry) {
            (true, _) => "; `kavach test` runs its tests",
            (_, false) => "; `kavach run` runs the project's program",
            _ => "",
        };
        Some(format!(
            "{path} has no `fn main` and no statements, so there is nothing to run{help} (spec 10.5)"
        ))
    }

    /// The file and the line in it (1-based) of a byte offset.
    pub fn location(&self, offset: u32) -> (&str, usize) {
        let f = self.file_at(offset);
        (&f.path, self.line_of(offset) - f.first_line + 1)
    }

    /// The items of the program's own files, without the standard
    /// library modules it uses (`BUILTIN`): what tools show.
    pub fn own_items(&self) -> &[Item] {
        let n = self
            .file
            .items
            .partition_point(|i| self.is_own(i.span.start));
        &self.file.items[..n]
    }

    /// Whether the source at `offset` is in the program's own files, not
    /// in a standard library module (`BUILTIN`).
    pub fn is_own(&self, offset: u32) -> bool {
        let end = self
            .files
            .iter()
            .find(|f| is_builtin(&f.path) || f.only_counted)
            .map_or(u32::MAX, |f| f.start);
        // A dependency's code is its own package's to test (spec 10.12).
        let m = self.resolution.module_at(offset);
        let package = self.resolution.modules.get(m).map(|m| m.package.as_str());
        offset < end && package.is_none_or(str::is_empty)
    }

    /// Whether the source at `offset` is in a standard library module
    /// (`BUILTIN`): a panic there points at the program's call (5.6).
    pub fn in_std(&self, offset: u32) -> bool {
        is_builtin(&self.file_at(offset).path)
    }

    /// The 1-based line of a byte offset.
    pub fn line_of(&self, offset: u32) -> usize {
        self.line_ends.partition_point(|end| *end < offset) + 1
    }
}
