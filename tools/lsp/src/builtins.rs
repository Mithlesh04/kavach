// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Built-in methods and standard library functions, from the built-in
//! catalog (decision 0168): their signatures for hover, and a module's
//! functions for completion after `fs.`.

use crate::navigate::def_at;
use kavach_checker::Ty;
use kavach_driver::Compiled;
use kavach_kir::catalog::{BUILTINS, Builtin, Tpl, builtin};
use kavach_resolver::DefKind;
use serde_json::Value;

/// A catalog type as Kavach writes it; `args` names the receiver's type
/// arguments and `fresh` the letters of the types a call settles, as the
/// catalog's line writes them (`F` for a float).
fn show(t: &Tpl, args: &[&str], fresh: &str) -> String {
    let all = |ts: &[Tpl]| {
        ts.iter()
            .map(|t| show(t, args, fresh))
            .collect::<Vec<_>>()
            .join(", ")
    };
    match t {
        Tpl::Named(n, []) => n.to_string(),
        Tpl::Named(n, ts) => format!("{n}<{}>", all(ts)),
        Tpl::Arg(i) => args.get(*i).unwrap_or(&"T").to_string(),
        Tpl::Fresh(i) => fresh.chars().nth(*i).unwrap_or('U').to_string(),
        Tpl::List(t) => format!("[{}]", show(t, args, fresh)),
        Tpl::Map(k, v) => format!("{{{}: {}}}", show(k, args, fresh), show(v, args, fresh)),
        Tpl::Optional(t) => format!("{}?", show(t, args, fresh)),
        Tpl::Tuple(ts) => format!("({})", all(ts)),
        Tpl::Fn(ps, r) => format!("fn({}) -> {}", all(ps), show(r, args, fresh)),
        Tpl::Fails(t, e) => format!("{} ! {}", show(t, args, fresh), show(e, args, fresh)),
        Tpl::Unit => "nothing".to_string(),
    }
}

/// `recv.name(params) -> ret`, as the catalog's line writes it.
pub(crate) fn signature(b: &Builtin) -> String {
    let (recv, args): (String, &[&str]) = match b.recv {
        "List" => ("[T]".into(), &["T"]),
        "Set" => ("Set<T>".into(), &["T"]),
        "Optional" => ("T?".into(), &["T"]),
        "Map" => ("{K: V}".into(), &["K", "V"]),
        r @ ("Ring" | "Shared" | "Weak") => (format!("{r}<T>"), &["T"]),
        r => (r.to_string(), &["T"]),
    };
    let mut params: Vec<String> = b.params.iter().map(|t| show(t, args, b.fresh)).collect();
    params.extend(b.named.iter().map(|(n, t, default)| {
        let t = show(t, args, b.fresh);
        if *default {
            format!("{n}: {t} = …")
        } else {
            format!("{n}: {t}")
        }
    }));
    let ret = match b.ret {
        Tpl::Unit => String::new(),
        ref r => format!(" -> {}", show(r, args, b.fresh)),
    };
    format!("{recv}.{}({}){ret}", b.name, params.join(", "))
}

/// The functions of standard library module `module` (`fs`, or
/// `std.fs`), as completion items; not the hooks only the standard
/// library may call (`fs.stat`).
pub(crate) fn functions(module: &str) -> Vec<Value> {
    let module = module.trim_start_matches("std.");
    (BUILTINS.iter())
        .filter(|b| b.recv == module && !b.std_only)
        .map(|b| {
            let mut i = crate::complete::item(b.name, 3);
            i["detail"] = signature(b).into();
            i
        })
        .collect()
}

/// The catalog's name for the type of a receiver, as the checker looks
/// methods up.
pub(crate) fn head(ty: &Ty) -> Option<&'static str> {
    Some(match ty {
        Ty::Prim(p) => p.name(),
        Ty::List(_) => "List",
        Ty::Map(..) => "Map",
        Ty::Set(_) => "Set",
        Ty::Optional(_) => "Optional",
        Ty::Builtin(n, _) => *n,
        _ => return None,
    })
}

/// The built-in under byte `at`: a method called on a value
/// (`name.len()`) or a standard library function (`fs.read_text`), with
/// where its name starts and ends.
pub(crate) fn at(c: &Compiled, at: u32) -> Option<(&'static Builtin, u32, u32)> {
    let word = |ch: char| ch.is_alphanumeric() || ch == '_';
    let src = &c.src;
    let start = src[..at as usize].trim_end_matches(word).len();
    let end =
        at as usize + src[at as usize..].len() - src[at as usize..].trim_start_matches(word).len();
    let dot = start
        .checked_sub(1)
        .filter(|&d| src.as_bytes()[d] == b'.')?;
    let name = &src[start..end];
    // `fs.read_text`: a module the program brought in with `use std.fs`.
    let module_start = src[..dot].trim_end_matches(word).len();
    let module = def_at(c, module_start as u32)
        .filter(|(def, _)| {
            matches!(
                c.resolution.defs[*def].kind,
                DefKind::Module | DefKind::Import
            )
        })
        .and_then(|(def, _)| crate::hover::module_name(c, def))
        .or_else(|| std_use(c, &src[module_start..dot]));
    if let Some(module) = module.filter(|m| m.starts_with("std.")) {
        let b = builtin(module.trim_start_matches("std."), name)?;
        return Some((b, start as u32, end as u32));
    }
    let ty = (c.expr_types.iter())
        .filter(|((_, e), _)| *e == dot as u32)
        .min_by_key(|((s, e), _)| e - s)
        .map(|(_, t)| t)?;
    let ty = match ty {
        Ty::Result(ok, _) => ok.as_ref(),
        t => t,
    };
    Some((builtin(head(ty)?, name)?, start as u32, end as u32))
}

/// The standard library module a `use std.…` line of the program binds
/// to `name` (`fs` for `use std.fs`).
pub(crate) fn std_use(c: &Compiled, name: &str) -> Option<String> {
    c.file.items.iter().find_map(|i| match &i.kind {
        kavach_ast::ItemKind::Use(u) if u.names.is_empty() => {
            let segs = &u.path.segments;
            let bound = u.alias.as_ref().or(segs.last())?;
            let parts: Vec<&str> = segs.iter().map(|s| s.name.as_str()).collect();
            (segs.len() > 1 && segs[0].name == "std" && bound.name == name).then(|| parts.join("."))
        }
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn signatures_as_the_catalog_writes_them() {
        let sig = |recv: &str, name: &str| super::signature(super::builtin(recv, name).unwrap());
        assert_eq!(
            sig("fs", "read_text"),
            "fs.read_text(path: String) -> String ! FsError"
        );
        assert_eq!(sig("Map", "get"), "{K: V}.get(K) -> V?");
        assert_eq!(sig("String", "len"), "String.len() -> Int");
        assert_eq!(sig("math", "sqrt"), "math.sqrt(x: F) -> F");
        assert_eq!(sig("Ring", "first"), "Ring<T>.first() -> T?");
        assert_eq!(sig("math", "clamp"), "math.clamp(x: N, lo: N, hi: N) -> N");
        assert_eq!(
            sig("base64", "encode"),
            "base64.encode(data: Bytes, url: Bool = …, pad: Bool = …) -> String"
        );
        assert_eq!(
            sig("crypto", "encrypt"),
            "crypto.encrypt(key: Bytes, data: Bytes) -> Bytes ! CryptoError"
        );
        assert_eq!(
            sig("json", "of"),
            "json.of(value: T, big_as_text: Bool = …) -> Json"
        );
        assert_eq!(
            sig("json", "encode_texts"),
            "json.encode_texts(value: T) -> [String?]"
        );
        assert_eq!(
            sig("json", "parse"),
            "json.parse(text: String, max_depth: Int = …, max_bytes: Int = …, \
             max_fields: Int = …, comments: Bool = …) -> Json ! JsonError"
        );
    }

    /// Hover on a built-in method or a standard library function shows
    /// its signature; after `fs.`, completion offers the module's functions.
    #[test]
    fn built_ins_in_hover_and_completion() {
        let text = "use std.fs\n\nfn main() {\n    const word = \"hi\"\n    print(word.upper())\n    print(fs.exists(\"a\"))\n}\n";
        let check = |t: &str| kavach_driver::compile(t, "b.kav", Default::default());
        let c = check(text);
        let hover = |line: u64, character: u64| {
            let at = serde_json::json!({"line": line, "character": character});
            let h = crate::hover::hover(&c, "b.kav", text, &at);
            h["contents"]["value"].as_str().unwrap_or("").to_string()
        };
        assert!(
            hover(4, 16).contains("String.upper() -> String"),
            "{}",
            hover(4, 16)
        );
        assert!(
            hover(5, 14).contains("fs.exists(path: String) -> Bool"),
            "{}",
            hover(5, 14)
        );
        let typed = text.replace("print(fs.exists(\"a\"))", "print(fs.)");
        let at = serde_json::json!({"line": 5, "character": 13});
        let found = crate::complete::complete("b.kav", &typed, &at, check);
        let labels: Vec<&str> = (found["items"].as_array().unwrap().iter())
            .filter_map(|i| i["label"].as_str())
            .collect();
        assert!(labels.contains(&"read_text"), "{labels:?}");
        // Not the hooks only the standard library may call.
        assert!(
            !labels.contains(&"stat") && !labels.contains(&"writer_open_id"),
            "{labels:?}"
        );
    }
}
