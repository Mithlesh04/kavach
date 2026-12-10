// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Python bindings, through `ctypes`: `<package>.py`, loading the library
//! from its own folder. A record by value is a `ctypes.Structure`.

use crate::{Kind, doc_lines, error_name, errors, files, kind, record_name, variant_list};
use kavach_lower::{Crossing, Export, Library};
use std::fmt::Write;

/// The `ctypes` type of C type `c`.
fn ctype(c: &str) -> &'static str {
    match c {
        "int64_t" => "_c.c_int64",
        "int32_t" => "_c.c_int32",
        "int16_t" => "_c.c_int16",
        "int8_t" => "_c.c_int8",
        "uint64_t" => "_c.c_uint64",
        "uint32_t" => "_c.c_uint32",
        "uint16_t" => "_c.c_uint16",
        "uint8_t" => "_c.c_uint8",
        "double" => "_c.c_double",
        "float" => "_c.c_float",
        "bool" => "_c.c_bool",
        "const char*" => "_c.c_char_p",
        // Text the library gives, and pointers, as addresses.
        _ => "_c.c_void_p",
    }
}

/// A docstring of `lines`.
fn docstring(lines: &[String], indent: &str) -> String {
    if lines.is_empty() {
        return String::new();
    }
    let text = lines.join(&format!("\n{indent}"));
    let text = text.replace('\\', "\\\\").replace("\"\"\"", "\\\"\\\"\\\"");
    format!("{indent}\"\"\"{text}\"\"\"\n")
}

pub(crate) fn write(lib: &Library) -> String {
    let p = &lib.prefix;
    let [win, mac, linux] = files(p);
    let mut out = format!(
        "# {p}.py: Python bindings of the Kavach library `{p}`, made by\n\
         # `kavach build --lib --bind python` (spec 10.10). Uses ctypes only.\n\n\
         import ctypes as _c\nimport json as _json\nimport os as _os\nimport sys as _sys\n\n\
         _names = {{\"win32\": \"{win}\", \"darwin\": \"{mac}\"}}\n\
         _lib = _c.CDLL(_os.path.join(_os.path.dirname(_os.path.abspath(__file__)), _names.get(_sys.platform, \"{linux}\")))\n\
         _lib.{p}_free.argtypes = [_c.c_void_p]\n_lib.{p}_free.restype = None\n\
         _lib.{p}_last_error.argtypes = []\n_lib.{p}_last_error.restype = _c.c_void_p\n\n\n\
         def _take(p):\n    \"\"\"Text the library gave, as a str; its C copy freed.\"\"\"\n\
         \x20   try:\n        return _c.string_at(p).decode(\"utf-8\")\n    finally:\n        _lib.{p}_free(p)\n\n\n\
         class KavachError(Exception):\n    \"\"\"An error a function of `{p}` failed with: `variant` names it.\"\"\"\n\n\
         \x20   def __init__(self, variant, text):\n        super().__init__(text)\n        self.variant = variant\n\n\n\
         class Panicked(KavachError):\n    \"\"\"A panic in a function that can fail: a bug in the library.\"\"\"\n"
    );
    for st in &lib.structs {
        let fields: Vec<String> = (st.fields.iter())
            .map(|f| match f.record {
                true => format!("(\"{}\", {})", f.name, record_name(&lib.structs, &f.c)),
                false => format!("(\"{}\", {})", f.name, ctype(&f.c)),
            })
            .collect();
        let _ = write!(
            out,
            "\n\nclass {}(_c.Structure):\n    \"\"\"The Kavach record `{}`, as C lays it out.\"\"\"\n\n    _fields_ = [{}]\n",
            st.name,
            st.name,
            fields.join(", ")
        );
    }
    for (name, _) in errors(lib) {
        let _ = write!(
            out,
            "\n\nclass {name}(KavachError):\n    \"\"\"`{name}`, an error of `{p}`.\"\"\"\n"
        );
    }
    let _ = write!(
        out,
        "\n\ndef _fail(code, kind, variants):\n\
         \x20   text = _take(_lib.{p}_last_error())\n\
         \x20   if code == -1:\n        return Panicked(\"Panicked\", text)\n\
         \x20   variant = variants[code - 1] if 0 < code <= len(variants) else kind.__name__\n\
         \x20   return kind(variant, text)\n"
    );
    for e in &lib.items {
        out.push_str(&function(e));
    }
    out
}

/// Python's value of `name`, a parameter, as C takes it.
fn arg(name: &str, c: &Crossing) -> String {
    match kind(c) {
        Kind::Text => format!("{name}.encode(\"utf-8\")"),
        Kind::Json => format!("_json.dumps({name}).encode(\"utf-8\")"),
        Kind::Plain | Kind::Ptr | Kind::Record => name.to_string(),
    }
}

/// The `ctypes` type of a parameter or result.
fn ctype_of(c: &Crossing) -> String {
    match c.record {
        true => c.kavach.clone(),
        false => ctype(&c.c).to_string(),
    }
}

/// The value C gave, `v`, as Python's.
fn back(v: &str, c: &Crossing) -> String {
    match kind(c) {
        Kind::Text => format!("_take({v})"),
        Kind::Json => format!("_json.loads(_take({v}))"),
        Kind::Plain | Kind::Ptr | Kind::Record => v.to_string(),
    }
}

fn function(e: &Export) -> String {
    let c = &e.c_name;
    let ret_type = e.ret.as_ref().map(ctype_of);
    let fails = e.fails.is_some();
    let mut argtypes: Vec<String> = (e.params.iter()).map(|p| ctype_of(&p.crossing)).collect();
    if fails && let Some(t) = &ret_type {
        argtypes.push(format!("_c.POINTER({t})"));
    }
    let mut out = String::new();
    let restype = match (fails, &ret_type) {
        (true, _) => "_c.c_int32",
        (false, Some(t)) => t.as_str(),
        (false, None) => "None",
    };
    let _ = write!(
        out,
        "\n\n_lib.{c}.argtypes = [{}]\n_lib.{c}.restype = {restype}\n\n\n",
        argtypes.join(", ")
    );
    let names: Vec<&str> = e.params.iter().map(|p| p.name.as_str()).collect();
    let _ = writeln!(out, "def {}({}):", e.name, names.join(", "));
    out.push_str(&docstring(&doc_lines(e), "    "));
    let mut args: Vec<String> = (e.params.iter())
        .map(|p| arg(&p.name, &p.crossing))
        .collect();
    if !fails {
        let call = format!("_lib.{c}({})", args.join(", "));
        match &e.ret {
            Some(r) => {
                let _ = writeln!(out, "    return {}", back(&call, r));
            }
            None => {
                let _ = writeln!(out, "    {call}");
            }
        }
        return out;
    }
    if let Some(t) = &ret_type {
        let _ = writeln!(out, "    _r = {t}()");
        args.push("_c.byref(_r)".into());
    }
    let _ = writeln!(out, "    _code = _lib.{c}({})", args.join(", "));
    let _ = writeln!(
        out,
        "    if _code != 0:\n        raise _fail(_code, {}, [{}])",
        error_name(e),
        variant_list(e)
    );
    if let Some(r) = &e.ret {
        let got = if r.record { "_r" } else { "_r.value" };
        let _ = writeln!(out, "    return {}", back(got, r));
    }
    out
}
