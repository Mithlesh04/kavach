// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Records that cross a library's C interface by value, as C structs
//! (spec 10.10, decision 0228): a record of numbers, `Bool`s and such
//! records, laid out as C lays out a `struct` (each field at the next
//! multiple of its size, the whole a multiple of the largest), as
//! `extern c` lays one out (10.7). The header declares each as
//! `<package>_<Record>`, and the bindings each as the language's own.

use kavach_ast::{ItemKind, TypeBody, TypeExpr, TypeKind};
use kavach_driver::Compiled;
use kavach_resolver::DefKind;
use std::fmt::Write;

/// A record laid out as a C struct.
#[derive(Clone, Debug)]
pub struct CStruct {
    /// Its Kavach name, `Point`.
    pub name: String,
    /// Its C name, `<package>_Point`.
    pub c_name: String,
    /// Its size in bytes, padding at the end included.
    pub size: u64,
    pub fields: Vec<CField>,
}

/// A field of a C struct.
#[derive(Clone, Debug)]
pub struct CField {
    pub name: String,
    /// Its C type: a number's, `bool`, or another struct's C name.
    pub c: String,
    /// Whether it is another struct.
    pub record: bool,
    /// Its offset from the struct's start.
    pub offset: u64,
}

/// The size and alignment of C type `c`, a number's or `bool`.
fn number_size(c: &str) -> Option<u64> {
    Some(match c {
        "int64_t" | "uint64_t" | "double" => 8,
        "int32_t" | "uint32_t" | "float" => 4,
        "int16_t" | "uint16_t" => 2,
        "int8_t" | "uint8_t" | "bool" => 1,
        _ => return None,
    })
}

/// The C name of record `t` when it crosses as a C struct, with it and
/// the records inside it added to `structs` (inner ones first, each
/// once); `None` for any other type. `number` gives a field's C type.
pub(crate) fn c_struct(
    c: &Compiled,
    t: &TypeExpr,
    prefix: &str,
    structs: &mut Vec<CStruct>,
    number: &dyn Fn(&TypeExpr) -> Option<String>,
) -> Option<String> {
    laid(c, t, prefix, structs, number, 0).map(|(name, _, _)| name)
}

/// `c_struct` with the struct's size and alignment, `depth` records in.
fn laid(
    c: &Compiled,
    t: &TypeExpr,
    prefix: &str,
    structs: &mut Vec<CStruct>,
    number: &dyn Fn(&TypeExpr) -> Option<String>,
    depth: u32,
) -> Option<(String, u64, u64)> {
    let TypeKind::Named { path, args } = &t.kind else {
        return None;
    };
    let first = &path.segments[0];
    let def = c.resolution.uses.get(&first.span.start)?;
    let d = &c.resolution.defs[*def];
    if d.kind != DefKind::Type || !args.is_empty() || path.segments.len() > 1 || depth > 16 {
        return None;
    }
    let c_name = format!("{prefix}_{}", first.name);
    if let Some(s) = structs.iter().find(|s| s.c_name == c_name) {
        let align = s.fields.iter().map(|f| align_of(f, structs)).max()?;
        return Some((c_name, s.size, align));
    }
    let body = c.file.items.iter().find_map(|i| match &i.kind {
        ItemKind::Type(td) if Some(td.name.span) == d.span && td.generics.is_empty() => {
            match &td.body {
                TypeBody::Record(r) => Some(r),
                _ => None,
            }
        }
        _ => None,
    })?;
    if body.distinct || body.c_union || body.fields.is_empty() {
        return None;
    }
    let (mut end, mut align, mut fields) = (0u64, 1u64, Vec::new());
    for f in &body.fields {
        if f.is_secret {
            return None;
        }
        let (ty, record, size, a) = match number(&f.ty) {
            Some(n) => {
                let size = number_size(&n)?;
                (n, false, size, size)
            }
            None => {
                let (inner, size, a) = laid(c, &f.ty, prefix, structs, number, depth + 1)?;
                (inner, true, size, a)
            }
        };
        let offset = end.div_ceil(a) * a;
        fields.push(CField {
            name: f.name.name.clone(),
            c: ty,
            record,
            offset,
        });
        end = offset + size;
        align = align.max(a);
    }
    let size = end.div_ceil(align) * align;
    structs.push(CStruct {
        name: first.name.clone(),
        c_name: c_name.clone(),
        size,
        fields,
    });
    Some((c_name, size, align))
}

/// The alignment of field `f`.
fn align_of(f: &CField, structs: &[CStruct]) -> u64 {
    match structs.iter().find(|s| s.c_name == f.c) {
        Some(s) => s
            .fields
            .iter()
            .map(|g| align_of(g, structs))
            .max()
            .unwrap_or(1),
        None => number_size(&f.c).unwrap_or(8),
    }
}

/// The header's `typedef` of each struct, inner ones first.
pub(crate) fn typedefs(structs: &[CStruct]) -> String {
    let mut out = String::new();
    for s in structs {
        let _ = writeln!(out, "typedef struct {} {{", s.c_name);
        for f in &s.fields {
            let _ = writeln!(out, "    {} {};", f.c, f.name);
        }
        let _ = writeln!(out, "}} {};\n", s.c_name);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fields_are_aligned_as_c_aligns_them() {
        let field = |c: &str, offset| CField {
            name: "f".into(),
            c: c.into(),
            record: false,
            offset,
        };
        let point = CStruct {
            name: "Point".into(),
            c_name: "p_Point".into(),
            size: 16,
            fields: vec![field("double", 0), field("double", 8)],
        };
        assert_eq!(align_of(&field("bool", 0), &[]), 1);
        assert_eq!(
            align_of(&field("p_Point", 0), std::slice::from_ref(&point)),
            8
        );
        let text = typedefs(&[point]);
        assert!(text.starts_with("typedef struct p_Point {\n    double f;"));
        assert!(text.contains("} p_Point;"));
    }
}
