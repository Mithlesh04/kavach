// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Runs the compiler pipeline (lexer → parser → resolver → checker) on one
//! file and renders its messages. The CLI, the interpreter and (later) the
//! language server all use this, so messages look the same everywhere.

mod agent_config;
mod agent_controls;
mod architecture;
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
mod log_levels;
mod method_fakes;
mod moves;
pub mod nearby;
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
mod toml_names;
mod toml_places;
mod type_unions;
mod variants;
mod version;
pub mod workspace;

pub use agent_config::{AiPriceKey, DEFAULT_MAX_TOKENS, DEFAULT_MODEL, model_settings, price_key};
pub use build_config::{
    Contracts, ReleaseConfig, Warnings, is_debug_build, is_release, set_debug_build,
    set_error_trace, set_release,
};
pub use compiled::Compiled;
pub use config::{AgentConfig, AgentMode, AiConfig, Config, TestConfig, relative_path};
pub use draw_forms::{draw_forms, pipeline_list};
pub use embeds::{Embedded, LARGE, root_of};
use kavach_ast::{Code, Span};
pub use kavach_checker::{AiModel, Prim, Ty, show_type, type_member_lines};
pub use kavach_lexer::is_name;
pub use kavach_resolver::{cap_covers, cap_whole};
pub use layout::Layout;
pub use limit_files::{Level, Limits};
pub use literal_values::{Constant, LiteralFix};
pub use lock_file::plain as plain_path;
pub use moves::{Moves, real_path};
pub use options::Options;
pub use project::{Part, Source, SourceFile, add_source, project_sources, sources_for};
pub use render::{display_path, render};
pub use run_config::set_watch_nan;
pub use schema::{
    NO_SCHEMA, answer_text, ask_request, ask_schema, describe_def, describe_fn, json_schema,
    json_schema_at,
};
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
    let roots = project::LibraryRoot::of(&sources[0].path, own_library);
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
                root: roots.is(s),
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
    let faked = method_fakes::write(&mut parsed.file, &modules);
    agent_controls::write(&mut parsed.file, &modules);
    let mut resolution = kavach_resolver::resolve_program(&mut parsed.file, &modules);
    project::missing_modules(&mut resolution.errors, src, &sources[0].path);
    project::name_the_layout(&mut resolution.errors, &sources[0].path);
    resolution.errors.extend(twice);
    resolution.errors.extend(faked);
    project::unqualify(&mut parsed.file, &resolution);
    clock.lap("resolve");
    let mut checked = kavach_checker::check(&mut parsed.file, &resolution, src, options.checker());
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
    messages.extend(file_names::lone_tests(&files, &sources));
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
    let items = &parsed.file.items;
    messages.extend(architecture::check(
        &options.architecture,
        items,
        &files,
        &sources,
    ));
    messages.extend(log_levels::check(&options.log_levels, &resolution));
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
        line_ends: src.match_indices('\n').map(|(at, _)| at as u32).collect(),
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
        inout_receivers: checked.inout.receivers,
        inout_args: checked.inout.args,
        unread_on_failure: checked.inout.unread_on_failure,
        reflect_texts: checked.reflect_texts,
        reflect_bools: checked.reflect_bools,
        start_caps: checked.start_caps,
        embedded: embeds.embedded,
        embedded_files: embeds.files,
        embed_links: embeds.links,
        uses: checked.uses,
        reads_clock: checked.reads_clock,
        chain_steps: checked.chain_steps,
        field_types: checked.field_types,
        drop_types: checked.drop_types.clone(),
        invariant_records: checked.invariant_records.clone(),
        drop_holders: checked.drop_holders,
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
        content: checked.content,
        range_lists: checked.range_lists,
        unhandled_memory: checked.unhandled_memory,
        caught_operands: checked.caught_operands,
        watch_nan: run_config::watch_nan_in(&config),
        contracts: build_config::contracts_in(&config),
        error_trace: build_config::is_error_trace(),
        contract_values: build_config::is_error_trace() || build_config::is_debug_build(),
        config,
        messages,
    }
}
