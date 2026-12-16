// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Runs the compiler pipeline (lexer → parser → resolver → checker) on one
//! file and renders its messages. The CLI, the interpreter and (later) the
//! language server all use this, so messages look the same everywhere.

mod agent_config;
pub mod board;
mod build_config;
pub mod c_sources;
mod compiled;
mod config;
mod default_caps;
mod dep_asked;
mod dep_sums;
pub mod deps;
mod draw_forms;
mod embeds;
mod fetch_checks;
mod file_names;
mod frozen;
mod git_fetch;
mod grants;
mod hidden_names;
pub mod hot_changes;
mod indexing;
mod json_names;
mod layout;
mod limit_files;
mod limits;
mod literal_values;
mod lock_file;
mod operators;
mod options;
pub mod plugins;
mod project;
mod regex_literals;
mod render;
mod run_config;
mod schema;
mod std_modules;
mod std_table;
mod std_table_http;
mod tables;
mod tensors;
mod toml_places;
mod type_unions;
mod variants;
mod version;
pub mod workspace;

pub use agent_config::{AiPriceKey, DEFAULT_MAX_TOKENS, DEFAULT_MODEL, model_settings, price_key};
pub use build_config::{
    Contracts, ReleaseConfig, Warnings, is_release, set_error_trace, set_release,
};
pub use config::{AgentConfig, AgentMode, AiConfig, Config, TestConfig, relative_path};
pub use draw_forms::{draw_forms, pipeline_list};
pub use embeds::{Embedded, LARGE, root_of};
use kavach_ast::{Code, File, Span};
pub use kavach_checker::{AiModel, Prim, Ty, show_type, type_member_lines};
pub use kavach_lexer::is_name;
use kavach_resolver::Resolution;
pub use layout::Layout;
pub use limit_files::{Level, Limits};
pub use literal_values::{Constant, LiteralFix};
pub use options::Options;
pub use project::{Part, Source, SourceFile, project_sources, sources_for};
pub use render::{display_path, render};
pub use run_config::set_watch_nan;
pub use schema::{
    NO_SCHEMA, answer_text, ask_request, ask_schema, describe_def, describe_fn, json_schema,
};
use std::collections::HashMap;
pub use std_modules::std_module_names;
use std_modules::{BUILTIN, is_builtin};
pub use version::{
    compiler_version, find_marked, marked, program_icon, program_version, set_build_options,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
}

#[derive(Clone, Debug)]
pub struct Message {
    pub severity: Severity,
    /// Its kind, stable for tools (spec 13.6): `unknown-name`, `syntax`, …,
    /// the `Code` it was made with (decision 0165).
    pub code: &'static str,
    pub text: String,
    pub span: Span,
}

/// A checked program: one file, or every file of a project parsed as one
/// source (`files` says where each starts). `messages` holds errors and
/// warnings from every stage.
pub struct Compiled {
    pub src: String,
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
    /// `std.reflect`'s lists as JSON, and `has_member`'s answers, by call
    /// span (spec 14.32).
    pub reflect_texts: HashMap<(u32, u32), String>,
    pub reflect_bools: HashMap<(u32, u32), bool>,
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
    pub messages: Vec<Message>,
}

/// Checks one file. Later stages run even after errors, so one run reports
/// as many problems as possible.
pub fn compile(src: &str, path: &str, options: Options) -> Compiled {
    compile_sources(vec![Source::single(path, src)], options)
}

/// Checks the files of a program together, the entry file first
/// (spec 10.1–10.3).
pub fn compile_sources(mut sources: Vec<Source>, options: Options) -> Compiled {
    // A standard library file given as the program (`kavach test
    // stdlib/log/log.kav`) is that module, not a second copy of it.
    for s in &mut sources {
        if let Some((_, module, _)) = BUILTIN.iter().find(|(.., text)| *text == s.text) {
            s.module = module.to_string();
        }
    }
    // `plugin.load` calls, made into Kavach code (spec 8.10).
    let plugin_code = plugins::expand(&mut sources);
    // Only the modules the program uses (decision 0024).
    let used = std_modules::used(&sources);
    sources.extend(used);
    // One source, each file ending in a line break.
    let mut src = String::new();
    let mut files = Vec::new();
    let mut modules: Vec<kavach_resolver::Module> = Vec::new();
    // Lines so far, counted file by file: each is counted once.
    let mut lines = 0;
    // A library (`src/lib.kav`) may offer names with `pub(out)` (10.1);
    // so may a dependency and the standard library.
    let own_library = options.library
        || sources.iter().any(|s| {
            s.package.is_empty()
                && std::path::Path::new(&s.path).file_name() == Some("lib.kav".as_ref())
        });
    for s in &sources {
        let start = src.len() as u32;
        files.push(SourceFile {
            path: s.path.clone(),
            start,
            first_line: lines + 1,
            only_counted: false,
        });
        src.push_str(&s.text);
        if !s.text.ends_with('\n') {
            src.push('\n');
        }
        lines += src[start as usize..].matches('\n').count();
        // A module's test file follows it (spec 11.8): one range for both.
        match modules.last_mut() {
            Some(m) if m.name == s.module && s.path.ends_with(".test.kav") => {
                m.end = src.len() as u32;
            }
            _ => modules.push(kavach_resolver::Module {
                name: s.module.clone(),
                start,
                end: src.len() as u32,
                package: s.package.clone(),
                library: own_library || !s.package.is_empty() || s.module.starts_with("std."),
            }),
        }
    }
    let src = src.as_str();
    let mut clock = kavach_times::Clock::start();
    let own_end = (modules.iter())
        .find(|m| m.name.starts_with("std."))
        .map_or(src.len(), |m| m.start as usize);
    let ends: Vec<usize> = (files.iter().skip(1).map(|f| f.start as usize))
        .filter(|end| *end < own_end)
        .chain([own_end])
        .collect();
    let mut parsed = kavach_parser::parse_program(src, own_end, &ends);
    json_names::settle(&mut parsed.file);
    clock.lap("parse");
    let in_std = |at: u32| {
        (modules.iter()).any(|m| m.name.starts_with("std.") && m.start <= at && at < m.end)
    };
    let twice = variants::name_variants(&mut parsed.file, in_std);
    type_unions::to_aliases(&mut parsed.file, &modules);
    let mut resolution = kavach_resolver::resolve_program(&mut parsed.file, &modules);
    project::missing_modules(&mut resolution.errors, src, &sources[0].path);
    project::name_the_layout(&mut resolution.errors, &sources[0].path);
    resolution.errors.extend(twice);
    project::unqualify(&mut parsed.file, &resolution);
    clock.lap("resolve");
    let mut checked = kavach_checker::check(&mut parsed.file, &resolution, options.checker());
    clock.lap("check");
    // A script's constants that use a capability are its statements (1.13).
    resolution
        .module_consts
        .retain(|d| !checked.script_consts.contains(d));
    let chain_ops = operators::to_method_calls(&mut parsed.file, &mut checked);
    indexing::to_method_calls(&mut parsed.file, &mut checked, &mut resolution);
    tensors::to_calls(&mut parsed.file, &mut checked, &mut resolution);
    tables::to_calls(&mut parsed.file, &mut checked);
    frozen::lower(&mut parsed.file, &mut checked);
    clock.lap("rewrites");

    let error = |code: Code, text: &String, span: Span| Message {
        severity: Severity::Error,
        code: code.as_str(),
        text: text.clone(),
        span,
    };
    let mut messages: Vec<Message> = (parsed.errors.iter())
        .map(|e| error(e.code, &e.message, e.span))
        .collect();
    let syntax_errors = messages.len();
    messages.extend((resolution.errors.iter()).map(|e| error(e.code, &e.message, e.span)));
    // A test file with no module beside it (spec 11.8).
    for (f, s) in files.iter().zip(&sources) {
        let Some(stem) = s.path.strip_suffix(".test.kav") else {
            continue;
        };
        if sources
            .iter()
            .any(|o| o.module == s.module && !o.path.ends_with(".test.kav"))
        {
            continue;
        }
        let name = stem.rsplit(['/', '\\']).next().unwrap_or(stem);
        messages.push(error(
            Code::Check,
            &format!("`{name}.test.kav` holds the tests of `{name}.kav`, but there is no `{name}.kav` beside it: name it after the module it tests (spec 11.8)"),
            Span::new(f.start as usize, f.start as usize),
        ));
    }
    messages.extend((checked.errors.iter()).map(|e| error(e.code, &e.message, e.span)));
    // A literal pattern that doesn't compile (spec 14.8).
    for (span, why) in regex_literals::problems(&mut parsed.file, &resolution) {
        messages.push(error(Code::AlwaysFails, &why, span));
    }
    // Embedded files, read now, from each file's package (spec 10.16).
    let file_of = |at: u32| {
        let i = files.partition_point(|f| f.start <= at).saturating_sub(1);
        files[i].path.as_str()
    };
    let mut embeds = embeds::read(&checked.embeds, file_of);
    // Each tag's `schema` file, for its checker (spec 10.15).
    embeds::read_schemas(&mut checked.literal_uses, file_of, &mut embeds);
    messages
        .extend((embeds.errors.iter()).map(|(span, why)| error(Code::EmbeddedFile, why, *span)));
    messages.extend(embeds.warnings.iter().map(|(span, why)| Message {
        severity: Severity::Warning,
        ..error(Code::Check, why, *span)
    }));
    for s in checked.agent_settings.values() {
        if s.audit.as_ref().is_some_and(|a| a.otlp) && !options.log_otlp {
            messages.push(error(
                Code::Settings,
                &"`otlp: true` sends the audit log to a collector: add a `[log.otlp]` section with its `endpoint` to `kavach.toml` (spec 8.6, 14.12)".to_string(),
                Span::new(s.span.0 as usize, s.span.1 as usize),
            ));
        }
    }
    // A `Drop` value counts as used: it lives until its block ends (6.1).
    let held: std::collections::HashSet<(u32, u32)> = (checked.drop_locals.iter())
        .filter_map(|d| resolution.defs[*d].span.map(|s| (s.start, s.end)))
        .collect();
    let starts = files.iter().zip(&sources).map(|(f, s)| (f.start, &*s.text));
    let made = limits::made_by_tools(starts);
    let warnings = (resolution.warnings.iter())
        .chain(limits::unused_methods(&resolution, &checked))
        .filter(|w| !held.contains(&(w.span.start, w.span.end)))
        .filter(|w| !limits::unused_in(&made, w))
        .filter(|w| !limits::unused_by_error(src, &checked.errors, w))
        .chain(&checked.warnings)
        .filter(|w| !limits::made_up_in_a_test(file_of(w.span.start), w));
    messages.extend(warnings.map(|w| Message {
        severity: Severity::Warning,
        code: w.code.as_str(),
        text: w.message.clone(),
        span: w.span,
    }));
    messages.extend(file_names::check(&files, &sources));
    hidden_names::explain(&mut messages, syntax_errors, &resolution, &files, src);
    plugins::place(plugin_code, &files, &mut messages, syntax_errors);
    for (f, s) in files.iter().zip(&sources) {
        // A dependency's files are its own package's to count (12.1).
        if is_builtin(&s.path) || !s.package.is_empty() {
            continue;
        }
        let end = f.start + s.text.len() as u32;
        let items = &parsed.file.items;
        let a = items.partition_point(|i| i.span.start < f.start);
        let b = items.partition_point(|i| i.span.start < end);
        messages.extend(limits::check(
            &items[a..b],
            src,
            f.start,
            &s.text,
            &s.path,
            &options.limits,
        ));
    }
    // The program's files come first, so text the parser can't close in
    // them (a string left open) runs on into the standard library's
    // files: then only the program's own messages are worth showing.
    let builtin_start = files
        .iter()
        .zip(&sources)
        .find(|(_, s)| is_builtin(&s.path))
        .map_or(u32::MAX, |(f, _)| f.start);
    // Syntax errors in the program's own files: only they are shown, as
    // later checks read code the parser couldn't (spec 13.6).
    if messages[..syntax_errors]
        .iter()
        .any(|m| m.span.start < builtin_start)
    {
        messages.truncate(syntax_errors);
    }
    messages.sort_by_key(|m| (m.span.start, m.severity == Severity::Warning));
    if messages.iter().any(|m| m.span.start < builtin_start) {
        messages.retain(|m| m.span.start < builtin_start);
    }
    let mut src = src.to_string();
    if !messages.iter().any(|m| m.code == Code::Syntax.as_str()) {
        let others = limits::check_others(&options.limits, &mut src, &mut files);
        messages.extend(others);
    }

    let path = sources.first().map(|s| s.path.clone()).unwrap_or_default();
    let config = Config::for_file(std::path::Path::new(&path)).unwrap_or_default();
    Compiled {
        src,
        path,
        files,
        file: parsed.file,
        resolution,
        literal_types: checked.literal_types,
        param_literals: checked.param_literals,
        big_constants: checked.big_constants,
        float_constants: checked.float_constants,
        fitted_constants: checked.fitted_constants,
        gpu_maps: checked.gpu_maps,
        gpu_pipelines: checked.gpu_pipelines,
        spawn_parts: checked.spawn_parts,
        expr_types: checked.expr_types,
        chain_ops,
        method_calls: checked.method_calls,
        reflect_texts: checked.reflect_texts,
        reflect_bools: checked.reflect_bools,
        embedded: embeds.embedded,
        embedded_files: embeds.files,
        embed_links: embeds.links,
        uses: checked.uses,
        reads_clock: checked.reads_clock,
        chain_steps: checked.chain_steps,
        field_types: checked.field_types,
        drop_types: checked.drop_types.clone(),
        display_types: checked.display_types.clone(),
        local_types: checked.local_types,
        fn_results: checked.fn_results,
        agent_models: checked.agent_models,
        agent_settings: checked.agent_settings,
        ask_models: checked.ask_models,
        ai_providers: checked.ai_providers,
        ai_written: checked.ai_written,
        full_asks: checked.full_asks,
        ai_prices: std::sync::OnceLock::new(),
        literal_uses: checked.literal_uses,
        known_calls: checked.known_calls,
        literal_values: std::sync::OnceLock::new(),
        literal_fixes: std::sync::OnceLock::new(),
        numbers: checked.numbers,
        sealed_calls: (checked.frozen_calls.iter())
            .filter(|(_, c)| {
                use kavach_checker::FrozenCall::{Freeze, Unfreeze};
                matches!(c, Freeze(true) | Unfreeze(true))
            })
            .map(|(s, _)| *s)
            .collect(),
        unions: checked.unions,
        made: checked.made,
        hook_sites: checked.hook_sites,
        provided: checked.provided,
        range_lists: checked.range_lists,
        unhandled_memory: checked.unhandled_memory,
        caught_operands: checked.caught_operands,
        watch_nan: run_config::watch_nan_in(&config),
        contracts: build_config::contracts_in(&config),
        error_trace: build_config::is_error_trace(),
        config,
        messages,
    }
}
