// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach eval "<expression>"`: works out one expression and prints its
//! value (spec 10.9), in the interpreter, which starts at once (decision
//! 0014); in a project, with its modules (spec 13.14).

use kavach_driver::{Config, Options, Part, Severity, Source};
use std::path::Path;
use std::process::ExitCode;

/// The function that prints the expression's value.
const NAME: &str = "kavach_eval";

/// `kavach eval [--in <module>] "<expression>"`.
pub(crate) fn eval(args: &[&str]) -> ExitCode {
    let (module, expression) = match args {
        ["--in", module, expression] => (Some(*module), expression),
        [expression] if !expression.starts_with("--") => (None, expression),
        _ => return crate::help::wrong(&["eval".to_string()]),
    };
    match sources(expression, module) {
        Ok((sources, options, at)) => run(sources, options, at),
        Err(why) => crate::problem(&why),
    }
}

/// The program that prints `expression`, its settings, and the module that
/// does: the project's, with the function in a file of its own or at the
/// end of `module`; or that function alone.
fn sources(
    expression: &str,
    module: Option<&str>,
) -> Result<(Vec<Source>, Options, String), String> {
    let (mut sources, options) = program()?;
    // A module's tests are a file of the same module.
    let mut modules: Vec<String> = sources.iter().map(|s| s.module.clone()).collect();
    modules.dedup();
    let written =
        |expression: &str| format!("fn {NAME}() ! Error {{\n    print({expression})\n}}\n");
    if let Some(module) = module {
        let ends = |s: &&mut Source| {
            !s.path.ends_with(".test.kav")
                && (s.module == module
                    || s.path == module
                    || s.module.ends_with(&format!(".{module}")))
        };
        let mut all: Vec<&mut Source> = sources.iter_mut().filter(ends).collect();
        if all.iter().any(|s| s.module == module) {
            all.retain(|s| s.module == module);
        }
        let [one] = &mut all[..] else {
            return Err(match all.len() {
                0 => format!("the project has no module `{module}`"),
                _ => format!("`{module}` could be several modules"),
            });
        };
        one.text = format!("{}\n{}", one.text.trim_end(), written(expression));
        let at = one.module.clone();
        return Ok((sources, options, at));
    }
    let (uses, expression) = kavach_ai::evaluated(expression, &modules)?;
    let mut own = Source::single("eval.kav", &format!("{uses}{}", written(&expression)));
    own.module = NAME.to_string();
    sources.push(own);
    Ok((sources, options, NAME.to_string()))
}

/// The error that a name lacks its `use` (spec 10.2), for an expression,
/// which has none: `orders.total`, not `use orders.{total}`.
fn without_use(text: &str) -> String {
    let named = text.split("`use ").nth(1).and_then(|u| u.split_once(".{"));
    let Some((module, (name, _))) = named.and_then(|(m, n)| Some((m, n.split_once('}')?))) else {
        return text.to_string();
    };
    let what = text.split(": ").next().unwrap_or_default();
    format!("{what}: write `{module}.{name}`")
}

/// The project's files here and its settings; none outside a project.
fn program() -> Result<(Vec<Source>, Options), String> {
    let Some(root) = crate::project::root() else {
        return Ok((Vec::new(), Config::parse("")?.options()));
    };
    kavach_driver::deps::resolve(&root, true)?;
    let options = Config::for_file(&root.join("kavach.toml"))?.options();
    let layout = crate::project::layout(&root);
    let entry = kavach_driver::display_path(&layout.entry().to_string_lossy());
    let sources = kavach_driver::sources_for(Path::new(&entry), Part::Program);
    Ok((sources.unwrap_or_default(), options))
}

fn run(sources: Vec<Source>, options: Options, at: String) -> ExitCode {
    let mut compiled = kavach_pipeline::check_sources(sources, options);
    // The project's warnings are `kavach check`'s to show.
    compiled.messages.retain(|m| m.severity == Severity::Error);
    if at == NAME {
        for m in &mut compiled.messages {
            m.text = without_use(&m.text);
        }
    }
    match crate::shown(compiled) {
        Ok(c) => {
            kavach_pipeline::give_shaders(&c, false);
            let at = c.resolution.modules.iter().position(|m| m.name == at);
            crate::finish(kavach_interp::run_fn_live(&c, NAME, at))
        }
        Err(code) => code,
    }
}
