// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Which words of a program bring in a standard library module (decision
//! 0024). `Stream` once brought `std.grpc`, so all of HTTP, by its variant
//! `GrpcReply.Stream`: ten seconds more for each program with a stream.

use kavach_ast::{ItemKind, TypeBody};
use std::collections::BTreeSet;
use std::path::Path;

/// The standard library files a program gets.
fn files(src: &str) -> Vec<String> {
    let compiled = kavach_driver::compile(src, "main.kav", Default::default());
    let paths = compiled.files.into_iter().map(|f| f.path.to_string());
    paths.filter(|p| p != "main.kav").collect()
}

/// The text of each file in `dir`, at any depth, that ends in `.kav`.
fn texts(dir: &Path, out: &mut Vec<String>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            texts(&path, out);
        } else if path.extension().is_some_and(|e| e == "kav") {
            out.push(std::fs::read_to_string(&path).unwrap());
        }
    }
}

#[test]
fn a_built_in_types_name_brings_no_module() {
    for name in kavach_resolver::PRELUDE_TYPES {
        let got = files(&format!("fn f(x: {name}) {{}}\n\nfn main() {{}}\n"));
        // A channel's `take()` gives `std.tasks`' `Taken` (spec 9.4).
        let want: &[&str] = match *name {
            "Channel" => &["std/tasks.kav"],
            _ => &[],
        };
        assert_eq!(got, want, "{name}");
    }
}

#[test]
fn no_variants_name_alone_brings_http() {
    let mut modules = Vec::new();
    texts(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../stdlib"),
        &mut modules,
    );
    let (mut names, mut types) = (BTreeSet::new(), BTreeSet::new());
    for text in &modules {
        for item in kavach_parser::parse(text).file.items {
            let ItemKind::Type(t) = item.kind else {
                continue;
            };
            types.insert(t.name.name);
            if let TypeBody::Union(variants) = t.body {
                names.extend(variants.into_iter().map(|v| v.name.name));
            }
        }
    }
    assert!(
        names.len() > 200,
        "the library's variants, not {}",
        names.len()
    );
    // A type's name does bring its module: `Link` is one of HTTP/2's.
    for name in names.difference(&types) {
        let got = files(&format!("fn main() {{\n    print({name}(1))\n}}\n"));
        let http = got.iter().find(|p| p.starts_with("std/http"));
        assert_eq!(http, None, "`{name}`");
    }
}

#[test]
fn grpc_still_comes_with_its_own_names() {
    for src in [
        "use std.grpc\n\nfn main() {}\n",
        "fn f(r: GrpcReply) {}\n\nfn main() {}\n",
    ] {
        assert!(files(src).iter().any(|p| p == "std/grpc.kav"), "{src}");
    }
}

#[test]
fn a_web_variant_without_its_type_says_what_to_write() {
    for (name, fix) in [
        ("BadUrl", "write `HttpError.BadUrl`, with `use std.http`"),
        ("Status", "write `HttpError.Status`, with `use std.http`"),
    ] {
        let src = format!("fn main() {{\n    print({name}(1))\n}}\n");
        let compiled = kavach_driver::compile(&src, "main.kav", Default::default());
        let said: Vec<String> = compiled.messages.into_iter().map(|m| m.text).collect();
        assert!(said.iter().any(|m| m.contains(fix)), "{said:#?}");
    }
    // With HTTP there, its own message says it, once.
    let src = "use std.http\n\nfn main() {\n    print(BadUrl(1))\n}\n";
    let compiled = kavach_driver::compile(src, "main.kav", Default::default());
    let said: Vec<String> = compiled.messages.into_iter().map(|m| m.text).collect();
    assert_eq!(
        said.join("\n").matches("write `HttpError.BadUrl`").count(),
        1,
        "{said:#?}"
    );
}
