// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach.toml` (spec 10.4): the settings the compiler and `kavach test`
//! read. It is found by looking in the file's folder, then each parent.

use serde::Deserialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// `[test]` (spec 11.9).
#[derive(Clone, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct TestConfig {
    pub cases: usize,
    pub deep_cases: usize,
    /// Per call, such as `"1s"` or `"250ms"`.
    pub time_budget: String,
}

impl Default for TestConfig {
    fn default() -> Self {
        TestConfig {
            cases: 200,
            deep_cases: 10_000,
            time_budget: "1s".into(),
        }
    }
}

impl TestConfig {
    /// The time budget in milliseconds, or `None` if it isn't written
    /// like `"1s"`, `"500ms"` or `"2m"`, which `for_file` refuses.
    pub fn budget_ms(&self) -> Option<u64> {
        let t = self.time_budget.trim();
        let (number, unit) = t.split_at(t.find(|c: char| !c.is_ascii_digit())?);
        let n: u64 = number.parse().ok()?;
        n.checked_mul(match unit {
            "ms" => 1,
            "s" => 1_000,
            "m" => 60_000,
            _ => return None,
        })
    }
}

/// The editions there are (spec 10.8), the newest last.
pub const EDITIONS: [&str; 1] = ["2026"];

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Package {
    pub name: String,
    pub version: String,
    pub edition: String,
    /// One line on what the program does (spec 10.17).
    pub description: String,
    #[serde(rename = "unsafe")]
    pub allow_unsafe: bool,
    /// Read only to say where it went: each `spawn` chooses (spec 9.8,
    /// decision 0069).
    tasks: Option<String>,
}

/// `[ai]` (spec 8.4): the provider. The model is chosen in the code
/// (decision 0056), and keys come from the environment, never from this
/// file.
#[derive(Clone, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct AiConfig {
    pub provider: String,
    /// Read only to say where it went.
    model: Option<String>,
    max_tokens: Option<u32>,
}

impl Default for AiConfig {
    fn default() -> Self {
        AiConfig {
            provider: "anthropic".into(),
            model: None,
            max_tokens: None,
        }
    }
}

impl AiConfig {
    /// What is wrong with `provider`, if anything: the other providers are
    /// packages, chosen in a `Model` (spec 8.4, *Providers*).
    fn wrong_provider(&self) -> Option<String> {
        (self.provider != "anthropic").then(|| {
            format!(
                "`provider = {:?}` in `[ai]`: the only one is `\"anthropic\"`; another provider goes in the code, as `Model(name: \"…\", provider: …)` (spec 8.4)",
                self.provider
            )
        })
    }

    /// An error for the settings that moved into the code.
    pub(crate) fn moved(&self) -> Option<(String, &'static str)> {
        let key = match (&self.model, &self.max_tokens) {
            (Some(_), _) => "model",
            (_, Some(_)) => "max_tokens",
            _ => return None,
        };
        let why = format!(
            "`{key}` in `[ai]` moved into the code: give the agent `model Model(name: \"…\")`, or a call `model:` (spec 8.4, decision 0056)"
        );
        Some((why, key))
    }
}

/// How an agent treats its limits and approvals (spec 8.5).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AgentMode {
    Observe,
    Suggest,
    #[default]
    Enforce,
}

/// `[log]` (spec 14.12): where `std.log` writes.
#[derive(Clone, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct LogConfig {
    /// The lowest level written: `debug`, `info`, `warn` or `error`.
    pub level: String,
    pub console: bool,
    /// A file to write to as well, relative to `kavach.toml`.
    pub file: Option<String>,
    pub max_bytes: u64,
    pub keep: u32,
    /// `[log.levels]`: lowest levels by module or event type.
    pub levels: HashMap<String, String>,
    pub otlp: Option<OtlpConfig>,
}

/// `[log.otlp]`: an OpenTelemetry collector (spec 14.12).
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OtlpConfig {
    pub endpoint: String,
    /// The service name; the package's name without one.
    pub service: Option<String>,
}

impl Default for LogConfig {
    fn default() -> Self {
        LogConfig {
            level: "info".into(),
            console: true,
            file: None,
            max_bytes: 10_000_000,
            keep: 5,
            levels: HashMap::new(),
            otlp: None,
        }
    }
}

impl Config {
    /// The `[log]` settings, the file's path made absolute.
    pub fn log_settings(&self) -> kavach_runtime_core::log::Settings {
        let l = &self.log;
        kavach_runtime_core::log::Settings {
            level: kavach_runtime_core::log::level_of(&l.level),
            console: l.console,
            file: l
                .file
                .as_ref()
                .map(|f| self.root.clone().unwrap_or_default().join(f)),
            max_bytes: l.max_bytes,
            keep: l.keep,
            levels: l
                .levels
                .iter()
                .map(|(k, v)| (k.clone(), kavach_runtime_core::log::level_of(v)))
                .collect(),
            otlp: l.otlp.as_ref().map(|o| {
                let service = o
                    .service
                    .clone()
                    .unwrap_or_else(|| self.package.name.clone());
                (o.endpoint.clone(), service)
            }),
        }
    }
}

/// `[agents]` (spec 8.5): where every agent's folder goes. The rest of an
/// agent's settings are in its code (decision 0060).
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct AgentsSection {
    /// `<folder>/<Name>/` holds each agent's files; `None`: `agents`.
    pub folder: Option<String>,
    /// `[agents.<Name>]` tables, kept only to say where they went.
    #[serde(flatten)]
    pub moved: HashMap<String, toml::Value>,
}

/// An agent's settings as both runs use them: its `settings` in code,
/// with the defaults and the folder worked out (`Compiled::agent_config`).
#[derive(Clone, Debug, Default)]
pub struct AgentConfig {
    pub mode: AgentMode,
    /// The audit log's file (spec 8.6).
    pub audit_log: Option<String>,
    /// Where limit counters and pending approvals are kept.
    pub state: Option<String>,
    /// The journal that makes the agent durable (spec 8.5, decision 0025).
    pub journal: Option<String>,
    /// `"text"` (the default) or `"json"`: one JSON object per audit
    /// entry, for log shippers (spec 8.6).
    pub audit_format: Option<String>,
    /// Each audit entry to the `[log.otlp]` collector too (spec 8.6).
    pub audit_otlp: bool,
    /// The environment variable holding the key that signs each audit
    /// record (spec 8.6, decision 0186).
    pub audit_key_env: Option<String>,
    /// `Average`, `Largest` or `NotCounted`: how `tokens` counts the
    /// `ask`s under way (spec 8.3).
    pub under_way: String,
}

/// `[env]` (spec 10.13): the `.env` file to read, and single variables
/// that override it.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct EnvConfig {
    pub file: Option<String>,
    /// Text, a number, `true`/`false` or a date: each is given to the
    /// program as its text (`tools/cli/src/env.rs` checks them).
    pub vars: std::collections::BTreeMap<String, toml::Value>,
}

impl EnvConfig {
    /// `vars` as the text the program gets: an environment variable holds
    /// text, so a number, `true`/`false` or a date is written as text, and
    /// a list or a table is refused (spec 10.13).
    pub fn vars_as_text(&self) -> Result<Vec<(String, String)>, String> {
        let mut out = Vec::new();
        for (name, value) in &self.vars {
            let wrong =
                |why: &str| format!("`{name}` in `[env.vars]` of kavach.toml: {why} (spec 10.13)");
            if !kavach_runtime_core::env_file::is_name(name) {
                return Err(wrong(
                    "a name is letters, digits and `_`, not starting with a digit",
                ));
            }
            let text = match value {
                toml::Value::String(s) => s.clone(),
                toml::Value::Integer(n) => n.to_string(),
                toml::Value::Float(f) => f.to_string(),
                toml::Value::Boolean(b) => b.to_string(),
                toml::Value::Datetime(d) => d.to_string(),
                toml::Value::Array(_) | toml::Value::Table(_) => {
                    return Err(wrong(
                        "an environment variable holds text, so write a list as text, such as \"a,b,c\", and split it in the program",
                    ));
                }
            };
            out.push((name.clone(), text));
        }
        Ok(out)
    }
}

/// `kavach.toml`: every key and section is listed in spec 10.11, and any
/// other is an error, so a misspelled setting isn't ignored silently.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub package: Package,
    pub capabilities: crate::default_caps::CapabilitiesConfig,
    /// Where the files are (spec 10.3): `Layout::of` reads it.
    pub layout: crate::layout::LayoutConfig,
    pub limits: crate::Limits,
    pub test: TestConfig,
    pub ai: AiConfig,
    pub agents: AgentsSection,
    pub log: LogConfig,
    pub run: crate::run_config::RunConfig,
    /// Sections described where they are used (spec 10.4), accepted but
    /// not read yet.
    pub dependencies: Option<toml::Value>,
    pub build: crate::build_config::BuildConfig,
    /// A package's C files (spec 10.7), read by `c_sources::of_project`.
    pub c: crate::c_sources::CConfig,
    pub env: EnvConfig,
    pub workspace: Option<toml::Value>,
    /// Read by `architecture::of` (spec 12.4).
    pub architecture: Option<toml::Value>,
    /// A board package's `[board]`, read by `board::of_file` (spec 10.19).
    pub board: Option<toml::Value>,
    /// The folder `kavach.toml` was found in; `None` without one.
    #[serde(skip)]
    pub root: Option<PathBuf>,
}

impl Config {
    /// The `[log.otlp]` collector and service, where an agent's audit
    /// entries go besides its file when its `Audit` says `otlp: true`.
    pub fn otlp_collector(&self) -> Option<(String, String)> {
        self.log_settings().otlp
    }

    /// A `kavach.toml`'s text as a `Config`.
    pub fn parse(text: &str) -> Result<Config, String> {
        toml::from_str(text).map_err(|e| e.to_string())
    }

    /// `text`, the contents of the file at `path`, as a `Config`; an
    /// error reads like the compiler's: what is wrong, then where.
    fn parse_file(text: &str, path: &Path) -> Result<Config, String> {
        let config: Config = Config::parse_toml(text, path)?;
        crate::default_caps::check(&config.capabilities, text, &relative_path(path))?;
        let edition = &config.package.edition;
        if !edition.is_empty() && !EDITIONS.contains(&edition.as_str()) {
            let line = (text
                .lines()
                .position(|l| l.trim_start().starts_with("edition")))
            .map_or(1, |n| n + 1);
            let known = EDITIONS.map(|e| format!("`{e}`")).join(", ");
            return Err(format!(
                "Kavach has no edition `{edition}`: its editions are {known} (spec 10.8)
  --> {}:{line}",
                relative_path(path)
            ));
        }
        Ok(config)
    }

    fn parse_toml(text: &str, path: &Path) -> Result<Config, String> {
        toml::from_str(text).map_err(|e| {
            let at = e.span().map_or(0, |s| s.start).min(text.len());
            let line = text[..at].matches('\n').count() + 1;
            let column = at - text[..at].rfind('\n').map_or(0, |n| n + 1) + 1;
            // The section the error is in: the last `[...]` line above it.
            let section = (text[..at].lines().rev())
                .map(str::trim)
                .find(|l| l.starts_with('['))
                .map(|l| format!(" in {l}"))
                .unwrap_or_default();
            // The key on the error's line, for a value it doesn't take.
            let key = (text.lines().nth(line - 1))
                .and_then(|l| l.split_once('='))
                .map(|(k, _)| k.trim().to_string());
            let message = (e.message().trim())
                .replace("unknown field", "unknown key")
                .replace("unknown variant", "unknown value");
            let message = match message.split_once("`, expected") {
                Some((name, rest)) if message.starts_with("unknown key") => {
                    format!("{name}`{section}: expected{rest}")
                }
                Some((value, rest)) if message.starts_with("unknown value") => {
                    let of = key.map(|k| format!(" for `{k}`")).unwrap_or_default();
                    format!("{value}`{of}{section}: expected{rest}")
                }
                _ => message,
            };
            format!("{message}\n  --> {}:{line}:{column}", relative_path(path))
        })
    }

    /// The configuration for `file`: from the nearest `kavach.toml`, or the
    /// defaults when there is none.
    pub fn for_file(file: &Path) -> Result<Config, String> {
        // `main.kav` alone is in the current folder.
        let start = (file.parent())
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let start = std::fs::canonicalize(start).unwrap_or_else(|_| start.to_path_buf());
        for dir in start.ancestors() {
            let path = dir.join("kavach.toml");
            if let Ok(text) = std::fs::read_to_string(&path) {
                let mut config = Config::parse_file(&text, &path)?;
                // Where the setting is written, or the file (spec 13.6).
                let at = |section: &str, key: &str| {
                    crate::toml_places::place(dir, section, key)
                        .unwrap_or_else(|| format!("\n  --> {}", relative_path(&path)))
                };
                if let Some((moved, key)) = config.ai.moved() {
                    return Err(format!("{moved}{}", at("ai", key)));
                }
                if let Some(wrong) = config.ai.wrong_provider() {
                    return Err(format!("{wrong}{}", at("ai", "provider")));
                }
                if config.log.keep == 0 {
                    return Err(format!(
                        "`keep = 0` in `[log]`: a full log file is set aside, so at least one is kept: give 1 or more (spec 14.12){}",
                        at("log", "keep")
                    ));
                }
                if config.package.tasks.is_some() {
                    return Err(format!(
                        "`tasks` in `[package]` moved into the code: write `spawn thread …` or `spawn cores …` where a task should run another way; a plain `spawn` is a coroutine (spec 9.8, decision 0069){}",
                        at("package", "tasks")
                    ));
                }
                let mut moved: Vec<(&String, &toml::Value)> = config.agents.moved.iter().collect();
                moved.sort_by_key(|(name, _)| *name);
                if let Some((name, value)) = moved.first() {
                    if !value.is_table() {
                        return Err(format!(
                            "unknown key `{name}` in [agents]: expected `folder`{}",
                            at("agents", name.as_str())
                        ));
                    }
                    return Err(format!(
                        "`[agents.{name}]` moved into the code: give agent `{name}` `settings AgentSettings(…)` (spec 8.5, decision 0060). `mode = \"observe\"` is `mode: AgentMode.Observe`; `audit_log`, `audit_format` and `audit_otlp` are `audit: Audit(file: \"…\", format: AuditFormat.JsonLines, otlp: true)`; `state` and `journal` are on by default, in `agents/{name}/`. `kavach.toml` keeps only `[agents] folder`{}",
                        at("agents", name.as_str())
                    ));
                }
                if let Err(why) = config.env.vars_as_text() {
                    let name = why.split('`').nth(1).unwrap_or_default();
                    return Err(format!("{why}{}", at("env.vars", name)));
                }
                let workspace = config.workspace.as_ref().and_then(|w| w.as_table());
                if let Some(key) = workspace.and_then(|w| w.keys().find(|k| *k != "members")) {
                    return Err(format!(
                        "unknown key `{key}` in [workspace]: expected `members` (spec 10.14){}",
                        at("workspace", key.as_str())
                    ));
                }
                if config.test.budget_ms().is_none() {
                    return Err(format!(
                        "`time_budget = {:?}` in [test]: write a whole number then `ms`, `s` or `m`, like \"1s\" or \"500ms\" (spec 11.9){}",
                        config.test.time_budget,
                        at("test", "time_budget")
                    ));
                }
                if let Some(wrong) = config.run.wrong() {
                    return Err(format!("{wrong}\n  --> {}", relative_path(&path)));
                }
                crate::Layout::from(&config.layout, dir)?;
                crate::architecture::of(dir)?;
                config.root = Some(dir.to_path_buf());
                config.limits.root.clone_from(&config.root);
                if let Err((why, section, key)) = config.limits.settle() {
                    let key_shown = key.trim_matches('"');
                    return Err(format!(
                        "`{key_shown}` in [{section}]: {why}{}",
                        at(section, &key)
                    ));
                }
                return Ok(config);
            }
        }
        Ok(Config::default())
    }
}

/// `path` as a person reads it: relative to where they are, without
/// Windows' `\\?\` prefix.
pub fn relative_path(path: &Path) -> String {
    let unprefixed = |p: &Path| {
        let text = p.display().to_string();
        PathBuf::from(text.strip_prefix(r"\\?\").unwrap_or(&text))
    };
    let plain = unprefixed(path);
    let real = |p: &Path| std::fs::canonicalize(p).ok().map(|r| unprefixed(&r));
    let here = std::env::current_dir().ok();
    // Compared as written, then both resolved: a folder reached through
    // a junction or a link resolves to another path than it is written.
    let relative = here.and_then(|d| {
        let under = |p: &Path, d: &Path| p.strip_prefix(d).ok().map(Path::to_path_buf);
        under(&plain, &unprefixed(&d)).or_else(|| under(&real(&plain)?, &real(&d)?))
    });
    relative
        .unwrap_or(plain)
        .display()
        .to_string()
        .replace('\\', "/")
}
