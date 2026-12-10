// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Rust bindings (decision 0228): `<package>.rs`, a module that links the
//! library (`#[link(name = "<package>")]`; the crate's `build.rs` tells
//! cargo where it is) and wraps each export in a safe function. Standard
//! library only: a value that crosses as JSON is its text, as in Java. A
//! record by value is a `#[repr(C)]` struct.

use crate::{Kind, doc_lines, error_name, kind, record_name, variant_list};
use kavach_lower::{Crossing, Export, Library};
use std::fmt::Write;

/// Rust's type of C number type `c`, or of a pointer.
fn native(c: &str) -> String {
    match c {
        "int64_t" => "i64".into(),
        "int32_t" => "i32".into(),
        "int16_t" => "i16".into(),
        "int8_t" => "i8".into(),
        "uint64_t" => "u64".into(),
        "uint32_t" => "u32".into(),
        "uint16_t" => "u16".into(),
        "uint8_t" => "u8".into(),
        "double" => "f64".into(),
        "float" => "f32".into(),
        "bool" => "bool".into(),
        "const char*" => "*const c_char".into(),
        "char*" => "*mut c_char".into(),
        _ => match c.strip_suffix('*') {
            Some("void") | None => "*mut c_void".into(),
            Some(inner) => format!("*mut {}", native(inner)),
        },
    }
}

/// Rust's type of a parameter or result as C has it.
fn c_side(c: &Crossing) -> String {
    match c.record {
        true => c.kavach.clone(),
        false => native(&c.c),
    }
}

/// Rust's type of a parameter (`out` false) or result, as the module
/// offers it.
fn public(c: &Crossing, out: bool) -> String {
    match kind(c) {
        Kind::Text | Kind::Json if out => "String".into(),
        Kind::Text | Kind::Json => "&str".into(),
        _ => c_side(c),
    }
}

pub(crate) fn write(lib: &Library) -> String {
    let p = &lib.prefix;
    let mut out = format!(
        "// {p}.rs: Rust bindings of the Kavach library `{p}`, made by\n\
         // `kavach build --lib --bind rust` (spec 10.10). Standard library only; the\n\
         // crate's build.rs says where the library is (`cargo:rustc-link-search`).\n\
         #![allow(dead_code, unused_imports)]\n\n\
         use std::ffi::{{CStr, CString, c_char, c_void}};\n\n\
         /// An error a function of `{p}` failed with.\n\
         #[derive(Clone, Debug, PartialEq)]\npub struct Error {{\n\
         \x20   /// The error's Kavach type, or `Panicked` for a panic: a bug in the library.\n\
         \x20   pub kind: String,\n    /// The variant's name.\n    pub variant: String,\n    pub text: String,\n}}\n\n\
         impl std::fmt::Display for Error {{\n\
         \x20   fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {{\n\
         \x20       f.write_str(&self.text)\n    }}\n}}\n\n\
         impl std::error::Error for Error {{}}\n"
    );
    for st in &lib.structs {
        let _ = write!(
            out,
            "\n/// The Kavach record `{0}`, as C lays it out.\n\
             #[repr(C)]\n#[derive(Clone, Copy, Debug, Default, PartialEq)]\npub struct {0} {{\n",
            st.name
        );
        for f in &st.fields {
            let ty = match f.record {
                true => record_name(&lib.structs, &f.c).to_string(),
                false => native(&f.c),
            };
            let _ = writeln!(out, "    pub {}: {ty},", f.name);
        }
        out.push_str("}\n");
    }
    let _ = write!(
        out,
        "\n#[link(name = \"{p}\")]\nunsafe extern \"C\" {{\n\
         \x20   fn {p}_free(text: *mut c_char);\n    fn {p}_last_error() -> *mut c_char;\n"
    );
    for e in &lib.items {
        out.push_str(&declaration(e));
    }
    let _ = write!(
        out,
        "}}\n\n/// Text the library gave, as a `String`; its C copy freed.\n\
         fn take(p: *mut c_char) -> String {{\n\
         \x20   // SAFETY: the library gave `p`, text ending in a zero byte, to free once.\n\
         \x20   unsafe {{\n        let text = CStr::from_ptr(p).to_string_lossy().into_owned();\n\
         \x20       {p}_free(p);\n        text\n    }}\n}}\n\n\
         fn text(s: &str) -> CString {{\n\
         \x20   CString::new(s).expect(\"text with a zero byte can't cross to C\")\n}}\n\n\
         /// The error of `code`: one of `kind`'s `variants`, numbered from 1.\n\
         fn fail(code: i32, kind: &str, variants: &[&str]) -> Error {{\n\
         \x20   // SAFETY: the library's own function, after a call that failed.\n\
         \x20   let text = take(unsafe {{ {p}_last_error() }});\n\
         \x20   if code == -1 {{\n\
         \x20       return Error {{ kind: \"Panicked\".into(), variant: \"Panicked\".into(), text }};\n    }}\n\
         \x20   let at = code as usize;\n\
         \x20   let variant = if code > 0 && at <= variants.len() {{ variants[at - 1] }} else {{ kind }};\n\
         \x20   Error {{ kind: kind.into(), variant: variant.into(), text }}\n}}\n"
    );
    for e in &lib.items {
        out.push_str(&function(e));
    }
    out
}

/// The `extern` declaration of `e`, as the header has it.
fn declaration(e: &Export) -> String {
    let mut params: Vec<String> = (e.params.iter())
        .map(|p| format!("{}: {}", p.name, c_side(&p.crossing)))
        .collect();
    let fails = e.fails.is_some();
    if fails && let Some(r) = &e.ret {
        params.push(format!("result: *mut {}", c_side(r)));
    }
    let ret = match (fails, &e.ret) {
        (true, _) => " -> i32".to_string(),
        (false, Some(r)) => format!(" -> {}", c_side(r)),
        (false, None) => String::new(),
    };
    format!("    fn {}({}){ret};\n", e.c_name, params.join(", "))
}

/// The value C gave, `v`, as Rust's.
fn back(v: &str, c: &Crossing) -> String {
    match kind(c) {
        Kind::Text | Kind::Json => format!("take({v})"),
        _ => v.to_string(),
    }
}

fn function(e: &Export) -> String {
    let fails = e.fails.is_some();
    let mut out = String::from("\n");
    for d in doc_lines(e) {
        let _ = writeln!(out, "/// {d}");
    }
    let params: Vec<String> = (e.params.iter())
        .map(|p| format!("{}: {}", p.name, public(&p.crossing, false)))
        .collect();
    let value = e.ret.as_ref().map(|r| public(r, true));
    let ret = match (&value, fails) {
        (None, false) => String::new(),
        (None, true) => " -> Result<(), Error>".into(),
        (Some(v), false) => format!(" -> {v}"),
        (Some(v), true) => format!(" -> Result<{v}, Error>"),
    };
    // A pointer is the program's own promise (spec 6.4).
    let pointers = (e.params.iter()).any(|p| kind(&p.crossing) == Kind::Ptr);
    let unsafe_fn = if pointers { "unsafe " } else { "" };
    let _ = writeln!(
        out,
        "pub {unsafe_fn}fn {}({}){ret} {{",
        e.name,
        params.join(", ")
    );
    let mut args = Vec::new();
    for p in &e.params {
        let n = &p.name;
        match kind(&p.crossing) {
            Kind::Text | Kind::Json => {
                let _ = writeln!(out, "    let {n} = text({n});");
                args.push(format!("{n}.as_ptr()"));
            }
            _ => args.push(n.clone()),
        }
    }
    let c = &e.c_name;
    let safety = "    // SAFETY: the library's own function, with the types its header gives.\n";
    if !fails {
        out.push_str(safety);
        let call = format!("unsafe {{ {c}({}) }}", args.join(", "));
        match &e.ret {
            Some(r) => {
                let _ = writeln!(out, "    {}", back(&call, r));
            }
            None => {
                let _ = writeln!(out, "    {call};");
            }
        }
        out.push_str("}\n");
        return out;
    }
    if let Some(r) = &e.ret {
        let start = match kind(r) {
            Kind::Text | Kind::Json | Kind::Ptr => "std::ptr::null_mut()".to_string(),
            _ => "Default::default()".to_string(),
        };
        let _ = writeln!(out, "    let mut r: {} = {start};", c_side(r));
        args.push("&mut r".into());
    }
    out.push_str(safety);
    let _ = writeln!(out, "    let code = unsafe {{ {c}({}) }};", args.join(", "));
    let _ = writeln!(
        out,
        "    if code != 0 {{\n        return Err(fail(code, \"{}\", &[{}]));\n    }}",
        error_name(e),
        variant_list(e)
    );
    match &e.ret {
        Some(r) => {
            let _ = writeln!(out, "    Ok({})", back("r", r));
        }
        None => out.push_str("    Ok(())\n"),
    }
    out.push_str("}\n");
    out
}
