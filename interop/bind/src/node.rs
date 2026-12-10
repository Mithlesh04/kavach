// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Node.js bindings, through the npm package `koffi` (decision 0221):
//! `<package>.js`, a CommonJS module loading the library from its own
//! folder. A record by value is a `koffi.struct`, given and taken as a
//! plain object.

use crate::{Kind, camel, doc_lines, error_name, errors, files, kind, variant_list};
use kavach_lower::{Crossing, Export, Library};
use std::fmt::Write;

/// `koffi`'s name of C type `c`; text the library gives is a pointer,
/// read and freed by `take`.
fn ktype(c: &str) -> String {
    match c {
        "const char*" => "const char *".into(),
        "char*" => "void *".into(),
        "bool" | "double" | "float" | "int64_t" | "int32_t" | "int16_t" | "int8_t" | "uint64_t"
        | "uint32_t" | "uint16_t" | "uint8_t" => c.into(),
        // A pointer, as koffi's own.
        _ if c.ends_with('*') => "void *".into(),
        // A struct, by the name `koffi.struct` gave it.
        _ => c.into(),
    }
}

pub(crate) fn write(lib: &Library) -> String {
    let p = &lib.prefix;
    let [win, mac, linux] = files(p);
    let mut out = format!(
        "// {p}.js: Node.js bindings of the Kavach library `{p}`, made by\n\
         // `kavach build --lib --bind node` (spec 10.10). Needs the npm package koffi.\n\
         'use strict';\n\n\
         const koffi = require('koffi');\nconst path = require('path');\n\n\
         const names = {{ win32: '{win}', darwin: '{mac}' }};\n\
         const lib = koffi.load(path.join(__dirname, names[process.platform] || '{linux}'));\n\
         const free = lib.func('void {p}_free(void *text)');\n\
         const lastError = lib.func('void *{p}_last_error(void)');\n\n\
         /** Text the library gave, as a string; its C copy freed. */\n\
         function take(p) {{\n  try {{\n    return koffi.decode(p, 'char', -1);\n  }} finally {{\n    free(p);\n  }}\n}}\n\n\
         /** An error a function of `{p}` failed with: `variant` names it. */\n\
         class KavachError extends Error {{\n  constructor(variant, message) {{\n    super(message);\n    this.variant = variant;\n  }}\n}}\n\n\
         /** A panic in a function that can fail: a bug in the library. */\n\
         class Panicked extends KavachError {{}}\n"
    );
    for st in &lib.structs {
        let fields: Vec<String> = (st.fields.iter())
            .map(|f| format!("{}: '{}'", f.name, ktype(&f.c)))
            .collect();
        let _ = write!(
            out,
            "\n/** The Kavach record `{}`, as C lays it out. */\nkoffi.struct('{}', {{ {} }});\n",
            st.name,
            st.c_name,
            fields.join(", ")
        );
    }
    let mut names = vec!["KavachError".to_string(), "Panicked".to_string()];
    for (name, _) in errors(lib) {
        let _ = write!(
            out,
            "\n/** `{name}`, an error of `{p}`. */\nclass {name} extends KavachError {{}}\n"
        );
        names.push(name);
    }
    out.push_str(
        "\nfunction fail(code, Kind, variants) {\n  const text = take(lastError());\n  \
         if (code === -1) return new Panicked('Panicked', text);\n  \
         const variant = code > 0 && code <= variants.length ? variants[code - 1] : Kind.name;\n  \
         return new Kind(variant, text);\n}\n",
    );
    for e in &lib.items {
        out.push_str(&function(e));
        names.push(camel(&e.name));
    }
    let _ = write!(out, "\nmodule.exports = {{ {} }};\n", names.join(", "));
    out
}

/// JavaScript's value of `name`, a parameter, as C takes it.
fn arg(name: &str, c: &Crossing) -> String {
    match kind(c) {
        Kind::Json => format!("JSON.stringify({name})"),
        Kind::Plain | Kind::Ptr | Kind::Text | Kind::Record => name.to_string(),
    }
}

/// The value C gave, `v`, as JavaScript's.
fn back(v: &str, c: &Crossing) -> String {
    match kind(c) {
        Kind::Text => format!("take({v})"),
        Kind::Json => format!("JSON.parse(take({v}))"),
        Kind::Plain | Kind::Ptr | Kind::Record => v.to_string(),
    }
}

fn function(e: &Export) -> String {
    let c = &e.c_name;
    let fails = e.fails.is_some();
    let mut params: Vec<String> = (e.params.iter())
        .map(|p| format!("{} {}", ktype(&p.crossing.c), p.name))
        .collect();
    if fails && let Some(r) = &e.ret {
        let t = ktype(&r.c);
        let t = t
            .strip_suffix(" *")
            .map_or(format!("{t} *"), |t| format!("{t} **"));
        params.push(format!("_Out_ {t}result"));
    }
    let value = e.ret.as_ref().map_or("void".to_string(), |r| ktype(&r.c));
    let ret = if fails { "int32_t".to_string() } else { value };
    let params = if params.is_empty() {
        "void".to_string()
    } else {
        params.join(", ")
    };
    let js = camel(&e.name);
    let mut out = format!("\nconst c_{js} = lib.func('{ret} {c}({params})');\n");
    let docs = doc_lines(e);
    if !docs.is_empty() {
        let _ = writeln!(out, "/** {} */", docs.join(" "));
    }
    let names: Vec<&str> = e.params.iter().map(|p| p.name.as_str()).collect();
    let _ = writeln!(out, "function {js}({}) {{", names.join(", "));
    let mut args: Vec<String> = (e.params.iter())
        .map(|p| arg(&p.name, &p.crossing))
        .collect();
    if !fails {
        let call = format!("c_{js}({})", args.join(", "));
        match &e.ret {
            Some(r) => {
                let _ = writeln!(out, "  return {};", back(&call, r));
            }
            None => {
                let _ = writeln!(out, "  {call};");
            }
        }
        out.push_str("}\n");
        return out;
    }
    if let Some(r) = &e.ret {
        // koffi fills an object for a struct, an array's item otherwise.
        let room = if r.record { "{}" } else { "[null]" };
        let _ = writeln!(out, "  const result = {room};");
        args.push("result".into());
    }
    let _ = writeln!(out, "  const code = c_{js}({});", args.join(", "));
    let _ = writeln!(
        out,
        "  if (code !== 0) throw fail(code, {}, [{}]);",
        error_name(e),
        variant_list(e)
    );
    if let Some(r) = &e.ret {
        let got = if r.record { "result" } else { "result[0]" };
        let _ = writeln!(out, "  return {};", back(got, r));
    }
    out.push_str("}\n");
    out
}
