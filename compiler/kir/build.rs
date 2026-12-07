// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Makes `RtOp`, the built-in operations, `RtOp::ALL`, every op by the
//! code native code passes to the runtime, and the built-in catalog
//! (decision 0168) from the op lists in `src/rt_op/ops/`: one file per
//! family, each op a line `Name,` after its doc comment, with the
//! built-ins it carries out on the indented lines below it. An op's code
//! is its place in the families below, in order.

#[path = "build/catalog.rs"]
mod catalog;

use std::fmt::Write;

/// The op lists, in the order of their codes.
const FAMILIES: [&str; 9] = [
    "text",
    "collections",
    "json",
    "system",
    "media",
    "net",
    "tasks",
    "agents",
    "gpu",
];

fn main() {
    println!("cargo:rerun-if-changed=build/catalog.rs");
    let mut body = String::new();
    let mut names = Vec::new();
    let mut builtins = Vec::new();
    for family in FAMILIES {
        let path = format!("src/rt_op/ops/{family}.ops");
        println!("cargo:rerun-if-changed={path}");
        let text = std::fs::read_to_string(&path).expect("an op list");
        // The op the indented lines below belong to; `None` under `_,`.
        let mut op: Option<String> = None;
        let mut doc = false;
        for (i, line) in text.lines().enumerate() {
            let at = || format!("{path}:{}", i + 1);
            let t = line.trim();
            if line.starts_with(char::is_whitespace) && !t.is_empty() {
                builtins.push(catalog::parse(t, op.clone()).unwrap_or_else(|e| {
                    panic!("{}: {e}", at());
                }));
                continue;
            }
            if t.starts_with("//") && !t.starts_with("///") {
                continue;
            }
            if t == "_," {
                assert!(!doc, "{}: a doc comment needs an op after it", at());
                op = None;
                continue;
            }
            doc = t.starts_with("///");
            if !t.is_empty() && !doc {
                let name = t.trim_end_matches(',').to_string();
                op = Some(name.clone());
                names.push(name);
            }
            let _ = writeln!(body, "    {line}");
        }
    }
    let all: String = names
        .iter()
        .map(|n| format!("        RtOp::{n},\n"))
        .collect();
    let out = format!(
        "/// Built-in methods and standard library functions. Each has up to three
/// operands; the result type says what it gives back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RtOp {{
{body}}}

impl RtOp {{
    /// Every op, by the code native code passes to the runtime (`kv_rt`).
    pub const ALL: [RtOp; {}] = [
{all}    ];
}}
",
        names.len()
    );
    let dir = std::env::var("OUT_DIR").expect("cargo sets OUT_DIR");
    std::fs::write(format!("{dir}/rt_op.rs"), out).expect("written");
    let table = catalog::generate(&builtins);
    std::fs::write(format!("{dir}/catalog.rs"), table).expect("written");
}
