// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What a library exports, and its C header (spec 10.10, decisions 0026
//! and 0221): every `pub(out) fn` of the library's own file that C can
//! call, under the name `<package>_<fn>`; `<package>_free` for the text
//! it gives; and `<package>_last_error` with a number for each error
//! variant, for functions that can fail. A record of numbers and `Bool`s
//! crosses by value as a C struct (`library_struct.rs`); a value of
//! another type crosses as JSON text, through a wrapper function
//! (`library_json.rs`).

use crate::library_json::{Crossing, Export, Param, wrappers};
use crate::library_struct::{CStruct, c_struct, typedefs};
use kavach_ast::{FnDecl, ItemKind, TypeBody, TypeExpr, TypeKind};
use kavach_driver::Compiled;
use kavach_resolver::DefKind;

/// A library's exported functions, the `pub` functions it doesn't
/// export with the reason, and its C header.
pub struct Library {
    /// Kavach name and C name of each export: a function whose values
    /// cross as JSON is exported through its wrapper.
    pub exports: Vec<(String, String)>,
    pub skipped: Vec<(String, String)>,
    pub header: String,
    /// The C name of the function that frees text the library gave.
    pub free: String,
    /// The C name of the function that gives the last error as text.
    pub last_error: String,
    /// The package's name as C names start with it (`-` as `_`).
    pub prefix: String,
    /// What each export takes and gives, for bindings (decision 0221).
    pub items: Vec<Export>,
    /// The records that cross by value, inner ones first (decision 0228).
    pub structs: Vec<CStruct>,
    /// The wrapper functions of exports whose values cross as JSON, as
    /// Kavach source to add to the library's file; empty when none.
    pub wrappers: String,
}

/// `AgeError` as `AGE_ERROR`, for the names of C constants.
pub fn upper_snake(name: &str) -> String {
    let mut out = String::new();
    for (i, c) in name.chars().enumerate() {
        if c.is_uppercase() && i > 0 {
            out.push('_');
        }
        out.push(c.to_ascii_uppercase());
    }
    out
}

/// Error type `t`'s name and its variants in order; no variants for an
/// error that isn't a union.
fn error_of(c: &Compiled, t: &TypeExpr) -> Option<(String, Vec<String>)> {
    let TypeKind::Named { path, .. } = &t.kind else {
        return None;
    };
    let first = &path.segments[0];
    let declared = c
        .resolution
        .uses
        .get(&first.span.start)
        .and_then(|d| c.resolution.defs[*d].span);
    let variants = c.file.items.iter().find_map(|i| match &i.kind {
        ItemKind::Type(t) if Some(t.name.span) == declared => match &t.body {
            TypeBody::Union(vs) => Some(vs.iter().map(|v| v.name.name.clone()).collect()),
            TypeBody::Record(_) | TypeBody::Alias(_) => None,
        },
        _ => None,
    });
    Some((first.name.clone(), variants.unwrap_or_default()))
}

/// A `#define` for each variant of error `name`, numbered from 1, as a
/// failing export returns them; one for an error that isn't a union.
fn error_codes(prefix: &str, (name, variants): &(String, Vec<String>)) -> Vec<String> {
    let name = format!("{}_{}", prefix.to_uppercase(), upper_snake(name));
    if variants.is_empty() {
        return vec![format!("#define {name} 1")];
    }
    (variants.iter().enumerate())
        .map(|(i, v)| format!("#define {name}_{} {}", upper_snake(v), i + 1))
        .collect()
}

/// The C type of a written Kavach type: text is a `const char*` coming
/// in (`out` false) and a `char*` the caller frees going out.
fn c_type(c: &Compiled, t: &TypeExpr, out: bool) -> Option<String> {
    let TypeKind::Named { path, args } = &t.kind else {
        return None;
    };
    let first = &path.segments[0];
    let def = c.resolution.uses.get(&first.span.start)?;
    let d = &c.resolution.defs[*def];
    if d.kind == DefKind::Type {
        return None;
    }
    Some(match (first.name.as_str(), args.as_slice()) {
        ("Int", []) => "int64_t".into(),
        ("Int32", []) => "int32_t".into(),
        ("Int16", []) => "int16_t".into(),
        ("Int8", []) => "int8_t".into(),
        ("UInt64", []) => "uint64_t".into(),
        ("UInt32", []) => "uint32_t".into(),
        ("UInt16", []) => "uint16_t".into(),
        ("UInt8", []) => "uint8_t".into(),
        ("Float", []) => "double".into(),
        ("Float32", []) => "float".into(),
        ("Bool", []) => "bool".into(),
        ("String", []) if out => "char*".into(),
        ("String", []) => "const char*".into(),
        ("Ptr", [item]) => match c_type(c, item, false).filter(|t| !t.contains("char*")) {
            Some(inner) => format!("{inner}*"),
            // A pointer to a record (spec 6.4): its layout is the
            // library's business.
            None => "void*".into(),
        },
        _ => return None,
    })
}

/// Where a library's C names start, and its structs so far.
type Structs<'s> = (&'s str, &'s mut Vec<CStruct>);

/// How a value of written type `t` crosses: as its C type, as a C struct
/// (decision 0228), or as JSON text (decision 0221). A function or a
/// pointer inside another type can't.
fn crossing(c: &Compiled, t: &TypeExpr, out: bool, s: &mut Structs) -> Result<Crossing, String> {
    let shown = c.src[t.span.start as usize..t.span.end as usize].to_string();
    if let Some(ty) = c_type(c, t, out) {
        return Ok(Crossing {
            c: ty,
            kavach: shown,
            json: false,
            record: false,
        });
    }
    let number = |f: &TypeExpr| c_type(c, f, false).filter(|t| !t.ends_with('*'));
    if let Some(name) = c_struct(c, t, s.0, &mut *s.1, &number) {
        return Ok(Crossing {
            c: name,
            kavach: shown,
            json: false,
            record: true,
        });
    }
    if matches!(t.kind, TypeKind::Fn { .. }) || shown.contains("Ptr<") {
        let how = if out { "gives" } else { "takes" };
        return Err(format!("it {how} `{shown}`, which C can't pass yet"));
    }
    let c = if out { "char*" } else { "const char*" };
    Ok(Crossing {
        c: c.into(),
        kavach: shown,
        json: true,
        record: false,
    })
}

/// What `f` takes and gives, under C name `c_name`, or why it can't be
/// exported.
fn export(c: &Compiled, f: &FnDecl, c_name: &str, s: &mut Structs) -> Result<Export, String> {
    if !f.generics.is_empty() {
        return Err("it has type parameters".into());
    }
    if f.is_hook {
        return Err("it is a hook, which only Kavach code calls (spec 3.11)".into());
    }
    let mut params = Vec::new();
    for p in &f.params {
        let ty = p.ty.as_ref().ok_or("it takes `self`")?;
        params.push(Param {
            name: p.name.name.clone(),
            crossing: crossing(c, ty, false, s)?,
        });
    }
    let ret = (f.ret.as_ref().map(|t| crossing(c, t, true, s))).transpose()?;
    let uses = (f.uses.iter())
        .map(|p| {
            p.segments
                .iter()
                .map(|s| s.name.as_str())
                .collect::<Vec<_>>()
                .join(".")
        })
        .collect();
    Ok(Export {
        name: f.name.name.clone(),
        c_name: c_name.to_string(),
        params,
        ret,
        error: f.errors.as_ref().and_then(|e| error_of(c, e)),
        fails: (f.errors.as_ref())
            .map(|t| c.src[t.span.start as usize..t.span.end as usize].to_string()),
        uses,
        docs: Vec::new(),
    })
}

/// The C prototype of `e`: one that can fail returns its error's number,
/// and its value through `result`.
fn prototype(e: &Export) -> String {
    let mut params: Vec<String> = (e.params.iter())
        .map(|p| format!("{} {}", p.crossing.c, p.name))
        .collect();
    let value = e.ret.as_ref().map_or("void".to_string(), |r| r.c.clone());
    let ret = match (e.fails.is_some(), value.as_str()) {
        (false, _) => value,
        (true, "void") => "int32_t".to_string(),
        (true, value) => {
            params.push(format!("{value}* result"));
            "int32_t".to_string()
        }
    };
    let params = if params.is_empty() {
        "void".to_string()
    } else {
        params.join(", ")
    };
    let mut notes = Vec::new();
    if !e.uses.is_empty() {
        notes.push(format!("uses {}", e.uses.join(", ")));
    }
    let json: Vec<String> = (e.params.iter())
        .filter(|p| p.crossing.json)
        .map(|p| format!("{}: {}", p.name, p.crossing.kavach))
        .chain((e.ret.iter().filter(|r| r.json)).map(|r| format!("result: {}", r.kavach)))
        .collect();
    if !json.is_empty() {
        notes.push(format!("JSON text: {}", json.join(", ")));
    }
    let note = if notes.is_empty() {
        String::new()
    } else {
        format!("/* {} */\n", notes.join("; "))
    };
    format!("{note}{ret} {}({params});", e.c_name)
}

/// The exports of the library `package` compiled in `c`, from its own
/// file (`src/lib.kav`); not those `refused` names, with the reason.
pub fn library(c: &Compiled, package: &str, refused: &[(String, String)]) -> Library {
    let prefix = package.replace('-', "_");
    let (mut exports, mut skipped, mut prototypes) = (Vec::new(), Vec::new(), Vec::new());
    let (mut codes, mut items): (Vec<String>, Vec<Export>) = (Vec::new(), Vec::new());
    let mut structs = Vec::new();
    for item in c.own_items() {
        let ItemKind::Fn(f) = &item.kind else {
            continue;
        };
        let in_lib = c.location(item.span.start).0 == c.path;
        if !item.is_out || !in_lib || f.c_library.is_some() {
            continue;
        }
        let c_name = format!("{prefix}_{}", f.name.name);
        if let Some(r) = refused.iter().find(|r| r.0 == f.name.name) {
            skipped.push(r.clone());
            continue;
        }
        // A function that isn't exported adds no struct.
        let mut its = structs.clone();
        match export(c, f, &c_name, &mut (prefix.as_str(), &mut its)) {
            Ok(mut e) => {
                structs = its;
                e.docs.clone_from(&item.docs);
                prototypes.push(prototype(&e));
                exports.push((e.kavach_name(), c_name));
                for code in e.error.iter().flat_map(|err| error_codes(&prefix, err)) {
                    if !codes.contains(&code) {
                        codes.push(code);
                    }
                }
                items.push(e);
            }
            Err(why) => skipped.push((f.name.name.clone(), why)),
        }
    }
    if items.iter().any(|e| e.fails.is_some()) {
        // A panic in a function that can fail (decision 0221).
        codes.push(format!("#define {}_PANICKED -1", prefix.to_uppercase()));
    }
    prototypes.push(format!(
        "\n/* Frees text this library gave (a `char*` result). */\nvoid {prefix}_free(char* text);"
    ));
    prototypes.push(format!(
        "/* The last error, as text to free with {prefix}_free; null before any. */\nchar* {prefix}_last_error(void);"
    ));
    if !codes.is_empty() {
        codes.push(String::new());
        prototypes.insert(0, codes.join("\n"));
    }
    if !structs.is_empty() {
        prototypes.insert(0, typedefs(&structs));
    }
    let guard = format!("{}_H", prefix.to_uppercase());
    let header = format!(
        "/* {package}.h: the C interface of the Kavach library `{package}`,\n   made by `kavach build --lib` (spec 10.10). */\n\n\
         #ifndef {guard}\n#define {guard}\n\n#include <stdbool.h>\n#include <stdint.h>\n\n\
         #ifdef __cplusplus\nextern \"C\" {{\n#endif\n\n{}\n\n#ifdef __cplusplus\n}}\n#endif\n\n#endif\n",
        prototypes.join("\n")
    );
    Library {
        exports,
        skipped,
        header,
        free: format!("{prefix}_free"),
        last_error: format!("{prefix}_last_error"),
        wrappers: wrappers(&items),
        prefix,
        items,
        structs,
    }
}
