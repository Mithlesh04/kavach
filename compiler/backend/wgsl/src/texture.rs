// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Textures in a fragment fn (spec 15.3): a `Texture` parameter is a
//! `texture_2d<f32>`, and `t.sample(u, v)` is `ksample`, which reads it
//! through the pipeline's one sampler (`runtime/gpu/src/sampler.rs`). A
//! parameter read with `t.sample_compare(u, v, depth)` is a canvas's
//! depths, a `texture_depth_2d`, compared through the sampler that
//! compares, `kcompare`.

use crate::expr::{Body, Writer};
use kavach_kir::{Expr, ExprKind, FuncId, Local, Program, Type, walk};

/// Whether function `fid` is `Texture.sample_compare`.
fn is_compare(program: &Program, fid: FuncId) -> bool {
    (program.functions.get(fid as usize))
        .is_some_and(|f| f.name == "std.gpu Texture.sample_compare")
}

impl<'p> Body<'p> {
    /// Whether `t` is `Texture`.
    pub(crate) fn texture_ty(&self, t: Type) -> bool {
        matches!((t, self.texture), (Type::Ref(id), Some(tex)) if id == tex)
    }

    /// Whether local `l` holds a texture.
    pub(crate) fn is_texture(&self, l: Local) -> bool {
        (self.f.locals.get(l as usize)).is_some_and(|t| self.texture_ty(*t))
    }

    /// `t.sample(u, v)`, giving a color of type `color`, or, when `fid`
    /// is `sample_compare`, `t.sample_compare(u, v, depth)`, giving 0 to
    /// 1.
    pub(crate) fn sample(
        &mut self,
        w: &mut Writer<'p>,
        fid: FuncId,
        args: &[Expr],
        color: Type,
    ) -> Option<String> {
        if let [t, u, v, depth] = args
            && is_compare(w.program(), fid)
        {
            let (t, u, v) = (self.expr(w, t)?, self.expr(w, u)?, self.expr(w, v)?);
            let depth = self.expr(w, depth)?;
            return Some(format!(
                "textureSampleCompareLevel({t}, kcompare, vec2<f32>({u}, {v}), {depth})"
            ));
        }
        let [t, u, v] = args else { return None };
        let Type::Ref(id) = color else { return None };
        w.name_of(color)?;
        w.sampled = Some(id);
        let (t, u, v) = (self.expr(w, t)?, self.expr(w, u)?, self.expr(w, v)?);
        Some(format!("ksample({t}, {u}, {v})"))
    }
}

/// The parameters of function `fid` that it reads with `sample_compare`:
/// a canvas's depths each (spec 15.3).
pub(crate) fn compared(program: &Program, fid: FuncId) -> Vec<Local> {
    let mut out = Vec::new();
    let Some(f) = program.functions.get(fid as usize) else {
        return out;
    };
    walk::any_in_block(&f.body, &mut |e| {
        if let ExprKind::Call(callee, args) = &e.kind
            && is_compare(program, *callee)
            && let Some(ExprKind::Local(l) | ExprKind::Move(l)) = args.first().map(|a| &a.kind)
            && !out.contains(l)
        {
            out.push(*l);
        }
        false
    });
    out
}

/// Function `name`'s WGSL text in `out`, its parameters `depths` made
/// canvases' depths, `texture_depth_2d`, as `compared` found them.
pub(crate) fn depth_parameters(out: &str, name: &str, depths: &[Local]) -> String {
    let start = format!("fn {name}(");
    let Some(at) = out.find(&start) else {
        return out.to_string();
    };
    let end = at + out[at..].find('\n').unwrap_or(out.len() - at);
    let mut line = out[at..end].to_string();
    for l in depths {
        line = line.replace(
            &format!("p{l}: texture_2d<f32>"),
            &format!("p{l}: texture_depth_2d"),
        );
    }
    format!("{}{line}{}", &out[..at], &out[end..])
}

/// The sampler and the textures a fragment fn reads, `depths` saying for
/// each whether it is a canvas's depths, then the sampler that compares
/// when one is; and `ksample`, giving colors of shape `sampled`.
pub(crate) fn declarations(depths: &[bool], sampled: Option<u32>) -> String {
    let mut text = String::from("@group(1) @binding(0) var ksampler: sampler;\n");
    for (k, depth) in depths.iter().enumerate() {
        let kind = if *depth {
            "texture_depth_2d"
        } else {
            "texture_2d<f32>"
        };
        text.push_str(&format!(
            "@group(1) @binding({}) var ktex{k}: {kind};\n",
            k + 1
        ));
    }
    if depths.contains(&true) {
        text.push_str(&format!(
            "@group(1) @binding({}) var kcompare: sampler_comparison;\n",
            depths.len() + 1
        ));
    }
    if let Some(s) = sampled {
        text.push_str(&format!(
            "fn ksample(t: texture_2d<f32>, u: f32, v: f32) -> S{s} {{\n    let c = textureSampleLevel(t, ksampler, vec2<f32>(u, v), 0.0);\n    return S{s}(c.x, c.y, c.z, c.w);\n}}\n"
        ));
    }
    text
}
