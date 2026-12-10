// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Go bindings, through cgo: `<package>.go`, a package of that name that
//! links the library and its header from its own folder. A record by
//! value is a Go struct, copied to and from its C struct.

use crate::{Kind, doc_lines, error_name, files, kind, pascal, record_name, variant_list};
use kavach_lower::CStruct;
use kavach_lower::{Crossing, Export, Library};
use std::fmt::Write;

/// Go's type and cgo's type of C type `c`.
fn types(c: &str) -> (&'static str, String) {
    let num = |go, cgo: &str| (go, format!("C.{cgo}"));
    match c {
        "int64_t" | "int32_t" | "int16_t" | "int8_t" | "uint64_t" | "uint32_t" | "uint16_t"
        | "uint8_t" => (go_int(c), format!("C.{c}")),
        "double" => num("float64", "double"),
        "float" => num("float32", "float"),
        "bool" => num("bool", "bool"),
        "const char*" | "char*" => ("string", "*C.char".into()),
        _ => ("unsafe.Pointer", cgo_pointer(c)),
    }
}

fn go_int(c: &str) -> &'static str {
    match c {
        "int64_t" => "int64",
        "int32_t" => "int32",
        "int16_t" => "int16",
        "int8_t" => "int8",
        "uint64_t" => "uint64",
        "uint32_t" => "uint32",
        "uint16_t" => "uint16",
        _ => "uint8",
    }
}

/// `int64_t*` as `*C.int64_t`; `void*` as `unsafe.Pointer`.
fn cgo_pointer(c: &str) -> String {
    match c.strip_suffix('*') {
        Some("void") | None => "unsafe.Pointer".into(),
        Some(inner) => format!("*{}", cgo_pointer_inner(inner)),
    }
}

fn cgo_pointer_inner(c: &str) -> String {
    match c.strip_suffix('*') {
        Some(inner) => format!("*{}", cgo_pointer_inner(inner)),
        None if c == "void" => "unsafe.Pointer".into(),
        None => format!("C.{c}"),
    }
}

/// Go's zero value of a result of Go type `go`.
fn zero(go: &str) -> String {
    match go {
        "string" => "\"\"".into(),
        "bool" => "false".into(),
        "any" | "unsafe.Pointer" => "nil".into(),
        "int64" | "int32" | "int16" | "int8" | "uint64" | "uint32" | "uint16" | "uint8"
        | "float64" | "float32" => "0".into(),
        record => format!("{record}{{}}"),
    }
}

/// Go's struct of C struct `st`, and its copies to and from C.
fn record(st: &CStruct, structs: &[CStruct]) -> String {
    let n = &st.name;
    let c = &st.c_name;
    let (mut fields, mut to_c, mut from_c) = (Vec::new(), Vec::new(), Vec::new());
    for f in &st.fields {
        let name = pascal(&f.name);
        let cf = &f.name;
        if f.record {
            let inner = record_name(structs, &f.c);
            fields.push(format!("\t{name} {inner}"));
            to_c.push(format!("{cf}: v.{name}.c()"));
            from_c.push(format!("{name}: from{inner}(c.{cf})"));
        } else {
            let (go, cgo) = types(&f.c);
            fields.push(format!("\t{name} {go}"));
            to_c.push(format!("{cf}: {cgo}(v.{name})"));
            from_c.push(format!("{name}: {go}(c.{cf})"));
        }
    }
    format!(
        "\n// {n} is the Kavach record {n}, as C lays it out.\ntype {n} struct {{\n{}\n}}\n\n\
         func (v {n}) c() C.{c} {{\n\treturn C.{c}{{{}}}\n}}\n\n\
         func from{n}(c C.{c}) {n} {{\n\treturn {n}{{{}}}\n}}\n",
        fields.join("\n"),
        to_c.join(", "),
        from_c.join(", ")
    )
}

pub(crate) fn write(lib: &Library) -> String {
    let p = &lib.prefix;
    let [_, mac, linux] = files(p);
    let any_json = lib.items.iter().any(|e| e.has_json());
    let any_unsafe = lib.items.iter().any(|e| {
        (e.params.iter()).any(|q| matches!(kind(&q.crossing), Kind::Text | Kind::Json | Kind::Ptr))
            || e.ret.as_ref().is_some_and(|r| kind(r) == Kind::Ptr)
    });
    let mut imports = Vec::new();
    if any_json {
        imports.push("\t\"encoding/json\"");
    }
    if any_unsafe {
        imports.push("\t\"unsafe\"");
    }
    let imports = if imports.is_empty() {
        String::new()
    } else {
        format!("\nimport (\n{}\n)\n", imports.join("\n"))
    };
    let mut out = format!(
        "// Package {p}: Go bindings of the Kavach library `{p}`, made by\n\
         // `kavach build --lib --bind go` (spec 10.10). Uses cgo; the library\n\
         // ({linux}, {mac} or {p}.dll) and {p}.h are in this folder.\n\
         package {p}\n\n\
         /*\n#cgo LDFLAGS: -L${{SRCDIR}} -l{p}\n\
         #cgo linux LDFLAGS: -Wl,-rpath,${{SRCDIR}}\n#cgo darwin LDFLAGS: -Wl,-rpath,${{SRCDIR}}\n\
         #include <stdlib.h>\n#include \"{p}.h\"\n*/\nimport \"C\"\n{imports}\n\
         // Error is an error a function of {p} failed with.\n\
         type Error struct {{\n\t// Type is the error's Kavach type, or Panicked for a panic.\n\tType string\n\
         \t// Variant names the error's variant.\n\tVariant string\n\tText string\n}}\n\n\
         func (e *Error) Error() string {{ return e.Text }}\n\n\
         // take gives text the library gave, its C copy freed.\n\
         func take(p *C.char) string {{\n\tdefer C.{p}_free(p)\n\treturn C.GoString(p)\n}}\n\n\
         func fail(code C.int32_t, kind string, variants []string) error {{\n\
         \ttext := take(C.{p}_last_error())\n\
         \tif code == -1 {{\n\t\treturn &Error{{\"Panicked\", \"Panicked\", text}}\n\t}}\n\
         \tvariant := kind\n\tif code > 0 && int(code) <= len(variants) {{\n\t\tvariant = variants[code-1]\n\t}}\n\
         \treturn &Error{{kind, variant, text}}\n}}\n"
    );
    if any_json {
        out.push_str(JSON_HELPERS);
    }
    for st in &lib.structs {
        out.push_str(&record(st, &lib.structs));
    }
    for e in &lib.items {
        out.push_str(&function(e));
    }
    out
}

/// Go's type of a parameter or result.
fn go_type(c: &Crossing) -> String {
    match kind(c) {
        Kind::Json => "any".into(),
        Kind::Record => c.kavach.clone(),
        _ => types(&c.c).0.into(),
    }
}

/// The value C gave, `v`, as Go's.
fn back(v: &str, c: &Crossing) -> String {
    match kind(c) {
        Kind::Text => format!("take({v})"),
        Kind::Json => format!("fromJSON(take({v}))"),
        Kind::Ptr => format!("unsafe.Pointer({v})"),
        Kind::Record => format!("from{}({v})", c.kavach),
        Kind::Plain => format!("{}({v})", types(&c.c).0),
    }
}

fn function(e: &Export) -> String {
    let name = pascal(&e.name);
    let fails = e.fails.is_some();
    let mut out = String::from("\n");
    let docs = doc_lines(e);
    for (i, d) in docs.iter().enumerate() {
        let lead = if i == 0 {
            format!("{name}: ")
        } else {
            String::new()
        };
        let _ = writeln!(out, "// {lead}{d}");
    }
    let params: Vec<String> = (e.params.iter())
        .map(|p| format!("{} {}", p.name, go_type(&p.crossing)))
        .collect();
    let value = e.ret.as_ref().map(go_type);
    let ret = match (&value, fails) {
        (None, false) => String::new(),
        (None, true) => " error".into(),
        (Some(v), false) => format!(" {v}"),
        (Some(v), true) => format!(" ({v}, error)"),
    };
    let _ = writeln!(out, "func {name}({}){ret} {{", params.join(", "));
    let mut args = Vec::new();
    for p in &e.params {
        let (_, cgo) = types(&p.crossing.c);
        let n = &p.name;
        match kind(&p.crossing) {
            Kind::Text | Kind::Json => {
                let text = if p.crossing.json {
                    format!("toJSON({n})")
                } else {
                    n.clone()
                };
                let _ = writeln!(
                    out,
                    "\tc_{n} := C.CString({text})\n\tdefer C.free(unsafe.Pointer(c_{n}))"
                );
                args.push(format!("c_{n}"));
            }
            Kind::Ptr => args.push(format!("({cgo})({n})")),
            Kind::Record => args.push(format!("{n}.c()")),
            Kind::Plain => args.push(format!("{cgo}({n})")),
        }
    }
    let c = &e.c_name;
    if !fails {
        let call = format!("C.{c}({})", args.join(", "));
        match &e.ret {
            Some(r) => {
                let _ = writeln!(out, "\treturn {}", back(&call, r));
            }
            None => {
                let _ = writeln!(out, "\t{call}");
            }
        }
        out.push_str("}\n");
        return out;
    }
    if let Some(r) = &e.ret {
        let cgo = match r.record {
            true => format!("C.{}", r.c),
            false => types(&r.c).1,
        };
        let _ = writeln!(out, "\tvar r {cgo}");
        args.push("&r".into());
    }
    let _ = writeln!(out, "\tcode := C.{c}({})", args.join(", "));
    let failed = format!(
        "fail(code, \"{}\", []string{{{}}})",
        error_name(e),
        variant_list(e)
    );
    match (&e.ret, &value) {
        (Some(r), Some(v)) => {
            let _ = writeln!(
                out,
                "\tif code != 0 {{\n\t\treturn {}, {failed}\n\t}}",
                zero(v)
            );
            let _ = writeln!(out, "\treturn {}, nil", back("r", r));
        }
        _ => {
            let _ = writeln!(
                out,
                "\tif code != 0 {{\n\t\treturn {failed}\n\t}}\n\treturn nil"
            );
        }
    }
    out.push_str("}\n");
    out
}

/// The JSON helpers, for a library whose values cross as JSON.
const JSON_HELPERS: &str = "\nfunc toJSON(v any) string {\n\tb, err := json.Marshal(v)\n\
\tif err != nil {\n\t\tpanic(err)\n\t}\n\treturn string(b)\n}\n\n\
func fromJSON(text string) any {\n\tvar v any\n\t_ = json.Unmarshal([]byte(text), &v)\n\treturn v\n}\n";
