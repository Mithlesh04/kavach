// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What each export of a library takes and gives (spec 10.10, decision
//! 0221), and the wrappers of exports whose values cross as JSON text.
//!
//! A list, a map, a record or any other value without a C type crosses
//! as UTF-8 JSON text: the export is a Kavach function added to the
//! library's file, `_kv_json_<fn>`, which decodes each such argument with
//! `json.decode<T>` (a panic when it isn't JSON of `T`), calls the
//! function and gives its value as `json.stringify`'s text. So both
//! backends export it as they export any function taking text.

use std::fmt::Write;

/// How a value crosses to C.
#[derive(Clone, Debug)]
pub struct Crossing {
    /// Its C type in the header.
    pub c: String,
    /// Its Kavach type as written.
    pub kavach: String,
    /// Whether it crosses as JSON text.
    pub json: bool,
    /// Whether it is a record crossing by value as a C struct (its C
    /// type names the struct, decision 0228).
    pub record: bool,
}

/// A parameter of an export.
#[derive(Clone, Debug)]
pub struct Param {
    pub name: String,
    pub crossing: Crossing,
}

/// What an exported function takes and gives.
#[derive(Clone, Debug)]
pub struct Export {
    /// Its name in Kavach.
    pub name: String,
    pub c_name: String,
    pub params: Vec<Param>,
    /// What it gives; `None` for nothing.
    pub ret: Option<Crossing>,
    /// Its error type's name and variants, in order (none for an error
    /// that isn't a union).
    pub error: Option<(String, Vec<String>)>,
    /// The error type as written, when it can fail.
    pub fails: Option<String>,
    /// The capabilities its `uses` clause lists.
    pub uses: Vec<String>,
    /// Its `///` comments.
    pub docs: Vec<String>,
}

impl Export {
    /// Whether a value of it crosses as JSON text.
    pub fn has_json(&self) -> bool {
        self.params.iter().any(|p| p.crossing.json) || self.ret.as_ref().is_some_and(|r| r.json)
    }

    /// The Kavach function exported under its C name: itself, or its
    /// JSON wrapper.
    pub fn kavach_name(&self) -> String {
        if self.has_json() {
            format!("_kv_json_{}", self.name)
        } else {
            self.name.clone()
        }
    }
}

/// The wrapper of each export whose values cross as JSON, as Kavach
/// source to add at the end of the library's file; empty when none.
pub fn wrappers(items: &[Export]) -> String {
    let mut out = String::new();
    for e in items.iter().filter(|e| e.has_json()) {
        out.push_str(&wrapper(e));
    }
    if out.is_empty() {
        return out;
    }
    format!("\n// Made by `kavach build --lib` (decision 0221).\nuse std.json as _kv_json\n{out}")
}

fn wrapper(e: &Export) -> String {
    let name = &e.name;
    let mut params = Vec::new();
    let mut lines = Vec::new();
    let mut args = Vec::new();
    for p in &e.params {
        let pn = &p.name;
        let ty = &p.crossing.kavach;
        if p.crossing.json {
            params.push(format!("{pn}: String"));
            lines.push(format!(
                    "    const _kv_{pn} = _kv_json.decode<{ty}>({pn}) catch e => panic(`{name}: the argument {pn} isn't JSON its type takes: {{e}}`)"
                ));
            args.push(format!("_kv_{pn}"));
        } else {
            params.push(format!("{pn}: {ty}"));
            args.push(pn.clone());
        }
    }
    let attempt = if e.fails.is_some() { "try " } else { "" };
    let call = format!("{attempt}{name}({})", args.join(", "));
    let ret = match &e.ret {
        None => {
            lines.push(format!("    {call}"));
            String::new()
        }
        Some(r) => {
            lines.push(format!("    const _kv_r = {call}"));
            if r.json {
                lines.push("    _kv_json.stringify(_kv_r)".into());
                " -> String".into()
            } else {
                lines.push("    _kv_r".into());
                format!(" -> {}", r.kavach)
            }
        }
    };
    let fails = e
        .fails
        .as_ref()
        .map_or(String::new(), |t| format!(" ! {t}"));
    let mut out = String::new();
    let _ = writeln!(
        out,
        "\nfn _kv_json_{name}({}){ret}{fails} {{\n{}\n}}",
        params.join(", "),
        lines.join("\n")
    );
    out
}
