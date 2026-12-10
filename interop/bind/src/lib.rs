// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Bindings of a library made by `kavach build --lib` (spec 10.10,
//! decision 0221): one source file per language, using only what the
//! language ships with (Node.js: the npm package `koffi`). Each loads the
//! library, declares its exports, copies text both ways, frees what the
//! library gives, turns JSON text into the language's own values, passes
//! records of numbers by value as the language's own C structs (decision
//! 0228), and turns error codes into the language's own errors.

mod csharp;
mod go;
mod java;
mod node;
mod python;
mod rust;

use kavach_lower::{CStruct, Crossing, Export, Library};

/// A language bindings are written for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    Python,
    CSharp,
    Java,
    Go,
    Node,
    Rust,
}

/// The languages of `--bind`'s value, separated by commas.
pub fn languages(list: &str) -> Result<Vec<Language>, String> {
    let mut out = Vec::new();
    for name in list.split(',').map(str::trim) {
        let lang = match name {
            "python" => Language::Python,
            "csharp" => Language::CSharp,
            "java" => Language::Java,
            "go" => Language::Go,
            "node" => Language::Node,
            "rust" => Language::Rust,
            _ => {
                return Err(format!(
                    "`--bind` doesn't know `{name}`: it takes python, csharp, java, go, node and rust"
                ));
            }
        };
        if !out.contains(&lang) {
            out.push(lang);
        }
    }
    Ok(out)
}

/// The bindings of `lib` in `lang`: the file's name and its text.
pub fn bindings(lang: Language, lib: &Library) -> (String, String) {
    let p = &lib.prefix;
    match lang {
        Language::Python => (format!("{p}.py"), python::write(lib)),
        Language::CSharp => (format!("{}.cs", pascal(p)), csharp::write(lib)),
        Language::Java => (format!("{}.java", pascal(p)), java::write(lib)),
        Language::Go => (format!("{p}.go"), go::write(lib)),
        Language::Node => (format!("{p}.js"), node::write(lib)),
        Language::Rust => (format!("{p}.rs"), rust::write(lib)),
    }
}

/// `check_age` as `CheckAge`.
pub(crate) fn pascal(name: &str) -> String {
    let mut out = String::new();
    for part in name.split(['_', '-']).filter(|p| !p.is_empty()) {
        let mut cs = part.chars();
        if let Some(c) = cs.next() {
            out.extend(c.to_uppercase());
            out.push_str(cs.as_str());
        }
    }
    out
}

/// `check_age` as `checkAge`.
pub(crate) fn camel(name: &str) -> String {
    let p = pascal(name);
    let mut cs = p.chars();
    match cs.next() {
        Some(c) => c.to_lowercase().chain(cs).collect(),
        None => p,
    }
}

/// The library's file on Windows, macOS and Linux.
pub(crate) fn files(prefix: &str) -> [String; 3] {
    [
        format!("{prefix}.dll"),
        format!("lib{prefix}.dylib"),
        format!("lib{prefix}.so"),
    ]
}

/// Each error type the exports fail with, once, with its variants.
pub(crate) fn errors(lib: &Library) -> Vec<(String, Vec<String>)> {
    let mut out: Vec<(String, Vec<String>)> = Vec::new();
    for e in lib.items.iter().filter_map(|e| e.error.as_ref()) {
        if !out.iter().any(|o| o.0 == e.0) {
            out.push(e.clone());
        }
    }
    out
}

/// What a value is, for the languages' types.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    /// A number or `Bool`, by its C type.
    Plain,
    Ptr,
    Text,
    Json,
    /// A record by value, as a C struct (decision 0228).
    Record,
}

pub(crate) fn kind(c: &Crossing) -> Kind {
    if c.record {
        Kind::Record
    } else if c.json {
        Kind::Json
    } else if c.c.contains("char*") {
        Kind::Text
    } else if c.c.ends_with('*') {
        Kind::Ptr
    } else {
        Kind::Plain
    }
}

/// The Kavach name of struct `c_name`, a field's type.
pub(crate) fn record_name<'a>(structs: &'a [CStruct], c_name: &'a str) -> &'a str {
    (structs.iter().find(|s| s.c_name == c_name)).map_or(c_name, |s| s.name.as_str())
}

/// An export's comment: its `///` lines, what it uses, and what it can
/// fail with.
pub(crate) fn doc_lines(e: &Export) -> Vec<String> {
    let mut lines: Vec<String> = e.docs.iter().map(|d| d.trim().to_string()).collect();
    if !e.uses.is_empty() {
        lines.push(format!("Uses {} (spec 8.1).", e.uses.join(", ")));
    }
    if let Some((name, _)) = &e.error {
        lines.push(format!("Fails with {name}; a panic in it is Panicked."));
    }
    lines
}

/// The variants of `e`'s error, quoted and separated by commas.
pub(crate) fn variant_list(e: &Export) -> String {
    let none = Vec::new();
    let vs = e.error.as_ref().map_or(&none, |e| &e.1);
    vs.iter()
        .map(|v| format!("\"{v}\""))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The error type's name of `e`, or `KavachError` for an error that
/// isn't a named type.
pub(crate) fn error_name(e: &Export) -> String {
    e.error
        .as_ref()
        .map_or("KavachError".into(), |e| e.0.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_change_case() {
        for (name, p, c) in [
            ("check_age", "CheckAge", "checkAge"),
            ("area", "Area", "area"),
            ("my-lib", "MyLib", "myLib"),
        ] {
            assert_eq!(pascal(name), p);
            assert_eq!(camel(name), c);
        }
    }

    #[test]
    fn languages_are_read_from_a_list() {
        assert_eq!(
            languages("python, go,python").unwrap(),
            [Language::Python, Language::Go]
        );
        assert!(languages("cobol").unwrap_err().contains("cobol"));
    }
}
