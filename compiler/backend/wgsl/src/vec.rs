// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `std.vec`'s types and operations in WGSL (spec 14.28, decision 0115).
//! A record `Vec2`, `Vec3` or `Vec4` of `Float32` fields `x`, `y`, `z`,
//! `w`, and a `Mat3` or `Mat4` of three `Vec3` or four `Vec4` columns, are WGSL's own
//! `vec2<f32>` to `mat4x4<f32>`: the same values, so this needs only their
//! shape. Their fields are read by index, as WGSL reads a vector's parts
//! and a matrix's columns. `std.vec`'s own methods, which `kavach-kir`
//! names `std.vec Vec3.dot` and so on, become WGSL's operations.

use crate::expr::{Body, Writer};
use kavach_kir::{Block, Expr, ExprKind as K, FieldShape, Program, Shape, Stmt, Type};

/// The WGSL type that record type `t` is written as, if it is one of
/// these.
/// The method of `std.vec` that call `fid(args)` is, when it has a WGSL
/// operation and its first argument is one of these types.
pub(crate) fn vec_op<'a>(program: &'a Program, fid: u32, args: &[Expr]) -> Option<&'a str> {
    let name = &program.functions.get(fid as usize)?.name;
    let method = name.strip_prefix("std.vec ")?.split_once('.')?.1;
    vec_type(program, args.first()?.ty)?;
    const OPS: [&str; 16] = [
        "add",
        "sub",
        "neg",
        "mul",
        "scale",
        "matmul",
        "product",
        "div",
        "dot",
        "length_squared",
        "length",
        "distance",
        "cross",
        "lerp",
        "transposed",
        "determinant",
    ];
    OPS.contains(&method).then_some(method)
}

pub(crate) fn vec_type(program: &Program, t: Type) -> Option<&'static str> {
    let Type::Ref(id) = t else { return None };
    let Shape::Record { name, fields, .. } = program.shapes.get(id as usize)? else {
        return None;
    };
    let names: Vec<&str> = fields
        .iter()
        .map(|f: &FieldShape| f.name.as_str())
        .collect();
    let floats = fields.iter().all(|f| f.ty == Type::F32);
    match (name.as_str(), &names[..]) {
        ("Vec2", ["x", "y"]) if floats => Some("vec2<f32>"),
        ("Vec3", ["x", "y", "z"]) if floats => Some("vec3<f32>"),
        ("Vec4", ["x", "y", "z", "w"]) if floats => Some("vec4<f32>"),
        ("Mat3", ["c0", "c1", "c2"])
            if fields
                .iter()
                .all(|f| vec_type(program, f.ty) == Some("vec3<f32>")) =>
        {
            Some("mat3x3<f32>")
        }
        ("Mat4", ["c0", "c1", "c2", "c3"])
            if fields
                .iter()
                .all(|f| vec_type(program, f.ty) == Some("vec4<f32>")) =>
        {
            Some("mat4x4<f32>")
        }
        _ => None,
    }
}

impl<'p> Body<'p> {
    /// A call of `std.vec`'s method `fid` on a value of one of these types,
    /// as WGSL's own operation; `None` to write it as a function.
    pub(crate) fn vec_call(
        &mut self,
        w: &mut Writer<'p>,
        fid: u32,
        args: &[Expr],
    ) -> Option<String> {
        let method = vec_op(w.program(), fid, args)?;
        let mut v = Vec::new();
        for a in args {
            v.push(self.expr(w, a)?);
        }
        let at = |k: usize| v.get(k).cloned().unwrap_or_default();
        Some(match method {
            "add" => format!("({} + {})", at(0), at(1)),
            "sub" => format!("({} - {})", at(0), at(1)),
            "neg" => format!("(-{})", at(0)),
            "mul" | "scale" | "matmul" | "product" => format!("({} * {})", at(0), at(1)),
            "div" => format!("({} / {})", at(0), at(1)),
            "dot" => format!("dot({}, {})", at(0), at(1)),
            "length_squared" => format!("dot({0}, {0})", at(0)),
            "length" => format!("length({})", at(0)),
            "distance" => format!("distance({}, {})", at(0), at(1)),
            "cross" => format!("cross({}, {})", at(0), at(1)),
            "lerp" => format!("mix({}, {}, {})", at(0), at(1), at(2)),
            "transposed" => format!("transpose({})", at(0)),
            "determinant" => format!("determinant({})", at(0)),
            _ => return None,
        })
    }
}

/// `m.inverse() ?? fallback` (spec 15.1), as `kavach-lower` writes it:
/// `{ let o = inverse(m); if is_some(o) { unwrap(o) } else { fallback } }`.
/// Gives the matrix `m`, the size, 3 or 4, and the fallback's block.
pub(crate) fn inverse_or<'b>(program: &Program, b: &'b Block) -> Option<(&'b Expr, u8, &'b Block)> {
    let [Stmt::Let(o, call)] = &b.stmts[..] else {
        return None;
    };
    let K::Call(fid, args) = &call.kind else {
        return None;
    };
    let name = &program.functions.get(*fid as usize)?.name;
    let n = match (name.as_str(), vec_type(program, args.first()?.ty)?) {
        ("std.vec Mat3.inverse", "mat3x3<f32>") => 3,
        ("std.vec Mat4.inverse", "mat4x4<f32>") => 4,
        _ => return None,
    };
    let K::If(present, _, fallback) = &b.value.as_ref()?.kind else {
        return None;
    };
    let K::IsSome(x) = &present.kind else {
        return None;
    };
    matches!(x.kind, K::Local(l) | K::Move(l) if l == *o).then_some((&args[0], n, fallback))
}

/// The determinant and the inverse of a `Mat3` or `Mat4`, worked out as
/// `stdlib/vec/vec.kav` does on the CPU.
const INVERSES: [&str; 2] = [
    "fn kv_det3(m: mat3x3<f32>) -> f32 { return dot(m[0], cross(m[1], m[2])); }
fn kv_inverse3(m: mat3x3<f32>) -> mat3x3<f32> {
    let d = kv_det3(m);
    return transpose(mat3x3<f32>(cross(m[1], m[2]) / d, cross(m[2], m[0]) / d, cross(m[0], m[1]) / d));
}

",
    "fn kv_det4(m: mat4x4<f32>) -> f32 {
    let a = m[0].xyz; let b = m[1].xyz; let c = m[2].xyz; let d = m[3].xyz;
    let u = a * m[1].w - b * m[0].w; let v = c * m[3].w - d * m[2].w;
    return dot(cross(a, b), v) + dot(cross(c, d), u);
}
fn kv_inverse4(m: mat4x4<f32>) -> mat4x4<f32> {
    let a = m[0].xyz; let b = m[1].xyz; let c = m[2].xyz; let d = m[3].xyz;
    let x = m[0].w; let y = m[1].w; let z = m[2].w; let w = m[3].w;
    let det = kv_det4(m);
    let s = cross(a, b) / det; let t = cross(c, d) / det;
    let u = (a * y - b * x) / det; let v = (c * w - d * z) / det;
    let r0 = cross(b, v) + t * y; let r1 = cross(v, a) - t * x;
    let r2 = cross(d, u) + s * w; let r3 = cross(u, c) - s * z;
    return transpose(mat4x4<f32>(vec4<f32>(r0, -dot(b, t)), vec4<f32>(r1, dot(a, t)),
        vec4<f32>(r2, -dot(d, s)), vec4<f32>(r3, dot(c, s))));
}

",
];

impl<'p> Body<'p> {
    /// `m.inverse() ?? fallback`: the inverse when the determinant isn't
    /// 0, else the fallback, computed only then.
    pub(crate) fn inverse_or(&mut self, w: &mut Writer<'p>, b: &Block, t: Type) -> Option<String> {
        let (m, n, fallback) = inverse_or(w.program(), b)?;
        let text = INVERSES[usize::from(n - 3)];
        if !w.out.contains(&format!("fn kv_inverse{n}(")) {
            w.out.push_str(text);
        }
        let v = self.expr(w, m)?;
        let (tm, r) = (self.temp(m.ty)?, self.temp(t)?);
        self.line(&format!("{tm} = {v};"));
        self.line(&format!("if (kv_det{n}({tm}) != 0.0) {{"));
        self.line(&format!("    {r} = kv_inverse{n}({tm});"));
        self.line("} else {");
        self.arm(w, fallback, Some(&r))?;
        self.line("}");
        Some(r)
    }
}
