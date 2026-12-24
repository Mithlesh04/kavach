// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Textures in a fragment fn (spec 15.3): each `Texture` parameter is read
//! through the pipeline's one sampler (`runtime/gpu/src/texture.rs`) as
//! its calls need: `texture_2d<f32>` for its first layer, a
//! `texture_2d_array<f32>` read by layer, or a `texture_cube<f32>` once
//! `sample_dir` reads it. A call is written before all of them are seen,
//! so parameter `l`'s calls are to `ks<l>` (`sample`) and `kd<l>`
//! (`sample_dir`), written at the end for the view it got. A parameter
//! read with `t.sample_compare(u, v, depth)` is a canvas's depths, a
//! `texture_depth_2d`, compared through the sampler that compares,
//! `kcompare`. Pictures sample with the GPU's own choice of mipmap level (spec 14.24.1), which it
//! makes from how the spot changes between neighbouring pixels: so the
//! module turns off WGSL's rule that such reads happen in uniform
//! control flow (`render.rs`), as a texture read inside an `if` is.
//!
//! A kernel's texture (spec 15.7) is a storage texture of the sRGB bytes
//! it keeps, the global `ktw<k>`, which `t.store(x, y, colour)` writes
//! through `kstore<k>`.

use crate::expr::{Body, Writer};
use kavach_kir::{Expr, ExprKind as K, FuncId, Local, Program, RtOp, Stmt, Type};
use std::collections::BTreeMap;

/// How a fragment fn reads a texture parameter, the least first: a call
/// needing more makes every call read it so.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum View {
    Flat,
    Layers,
    Cube,
    /// A canvas's depths, read only with `sample_compare`.
    Depth,
    /// The fragment fn's list of textures, the last: `klist`, each read
    /// by `xs[i].sample(u, v)` through `kls`, `klen` of them, which the
    /// runtime sets for each length a draw gives (spec 15.3).
    List,
}

/// The WGSL type of a texture a kernel stores into: its sRGB bytes as
/// they are (`runtime/gpu/src/store.rs`).
pub(crate) const STORED: &str = "texture_storage_2d<rgba8unorm, write>";

/// The panic of a pixel outside the texture: `Texture.store`'s contract
/// (`stdlib/gpu/gpu.kav`), as the CPU says it.
pub(crate) const OUTSIDE: &str =
    "contract failed: require x >= 0 and y >= 0 and Int(x) < self.width and Int(y) < self.height";

/// `kstore<k>`, which stores colour `c`, linear, as sRGB into pixel `x`,
/// `y` of the kernel's texture `k`, or stops the item with `code` when
/// the pixel is outside it. WGSL takes no storage texture as a
/// parameter, so each texture has its own.
pub(crate) fn kstore(k: usize) -> String {
    format!("fn kstore{k}(x: i32, y: i32, c: vec4<f32>, code: u32, line: u32) {{
    let d = textureDimensions(ktw{k});
    if (x < 0 || y < 0 || u32(x) >= d.x || u32(y) >= d.y) {{ halt(code, 0u, 0u, line); return; }}
    let v = clamp(c, vec4<f32>(0.0), vec4<f32>(1.0));
    let s = select(1.055 * pow(v.xyz, vec3<f32>(1.0 / 2.4)) - 0.055, v.xyz * 12.92, v.xyz <= vec3<f32>(0.0031308));
    textureStore(ktw{k}, vec2<i32>(x, y), vec4<f32>(s, v.w));
}}
")
}

/// Whether function `fid` is `Texture.store`.
pub(crate) fn is_store(program: &Program, fid: FuncId) -> bool {
    (program.functions.get(fid as usize)).is_some_and(|f| f.name == "std.gpu Texture.store")
}

/// Whether function `fid` is `Texture.sample_compare`.
fn is_compare(program: &Program, fid: FuncId) -> bool {
    (program.functions.get(fid as usize))
        .is_some_and(|f| f.name == "std.gpu Texture.sample_compare")
}

impl View {
    fn wgsl(self) -> &'static str {
        match self {
            View::Flat => "texture_2d<f32>",
            View::Layers => "texture_2d_array<f32>",
            View::Cube => "texture_cube<f32>",
            View::Depth => "texture_depth_2d",
            View::List => "binding_array<texture_2d<f32>, klen>",
        }
    }
}

/// What the calls on textures written so far need.
#[derive(Default)]
pub(crate) struct Sampled {
    /// The shape of the colours `sample` gives, once one is written.
    pub(crate) color: Option<u32>,
    /// How each texture parameter is read.
    views: BTreeMap<Local, View>,
    /// An item of the list of textures is sampled: `kls` is needed.
    pub(crate) list: bool,
}

impl Sampled {
    /// How parameter `l` is read: flat when no call reads it.
    pub(crate) fn view(&self, l: Local) -> View {
        self.views.get(&l).copied().unwrap_or(View::Flat)
    }

    /// The WGSL type of texture parameter `l`.
    pub(crate) fn wgsl(&self, l: Local) -> &'static str {
        self.view(l).wgsl()
    }
}

/// A defaulted argument, `{ let h = value; h }` (`lower_calls.rs`), as
/// its value; drops run before it may come first.
fn peel(e: &Expr) -> &Expr {
    if let K::Block(b) = &e.kind
        && let ([drops @ .., Stmt::Let(h, v)], Some(r)) = (&b.stmts[..], b.value.as_deref())
        && matches!(r.kind, K::Local(l) | K::Move(l) if l == *h)
        && (drops.iter())
            .all(|s| matches!(s, Stmt::Expr(d) if matches!(d.kind, K::Rt(RtOp::DropRun, _))))
    {
        return peel(v);
    }
    e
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

    /// A kernel's `t.store(x, y, colour)`, on line `line`: a statement,
    /// with no value.
    pub(crate) fn store(&mut self, w: &mut Writer<'p>, args: &[Expr], line: u32) -> Option<String> {
        let [t, x, y, c] = args else { return None };
        let (K::Local(l) | K::Move(l)) = peel(t).kind else {
            return None;
        };
        let k = *w.stored.get(self.textures.get(&l).unwrap_or(&l))?;
        let (x, y, colour) = (self.expr(w, x)?, self.expr(w, y)?, self.expr(w, c)?);
        w.name_of(c.ty)?;
        let held = self.temp(c.ty)?;
        self.line(&format!("{held} = {colour};"));
        w.panics.push(OUTSIDE.to_string());
        let code = 99 + w.panics.len();
        let c = format!("vec4<f32>({held}.f0, {held}.f1, {held}.f2, {held}.f3)");
        self.line(&format!("kstore{k}({x}, {y}, {c}, {code}u, {line}u);"));
        Some(String::new())
    }

    /// `t.sample(u, v, layer)` or `t.sample_dir(x, y, z)` (function
    /// `fid`), giving a color of type `color`; or
    /// `t.sample_compare(u, v, depth)`, giving 0 to 1.
    pub(crate) fn sample(
        &mut self,
        w: &mut Writer<'p>,
        fid: FuncId,
        args: &[Expr],
        color: Type,
    ) -> Option<String> {
        let [t, a, b, c] = args else { return None };
        if is_compare(w.program(), fid) {
            if let K::Local(l) | K::Move(l) = peel(t).kind {
                w.sampled.views.insert(l, View::Depth);
            }
            let (t, u, v) = (self.expr(w, t)?, self.expr(w, a)?, self.expr(w, b)?);
            let depth = self.expr(w, c)?;
            // Depths are kept in 24 bits, so one within a step of 2⁻²⁴ of
            // the kept one is as near (spec 15.3), on every GPU: one that
            // keeps depths as floats, or rounds the two apart, would
            // otherwise find an equal depth farther.
            return Some(format!(
                "textureSampleCompareLevel({t}, kcompare, vec2<f32>({u}, {v}), ({depth}) - 5.9604645e-8)"
            ));
        }
        let Type::Ref(id) = color else { return None };
        w.name_of(color)?;
        w.sampled.color = Some(id);
        // `xs[i].sample(u, v)` of the list of textures (spec 15.3).
        if let K::Index(list, key) = &peel(t).kind
            && let K::Local(l) | K::Move(l) = list.kind
            && self.is_texture_list(l)
        {
            w.sampled.list = true;
            let j = self.int32_key(w, key)?;
            let (a, b) = (self.expr(w, a)?, self.expr(w, b)?);
            return Some(format!("kls({j}, {a}, {b})"));
        }
        let (K::Local(l) | K::Move(l)) = peel(t).kind else {
            return None;
        };
        let f = w.program().functions.get(fid as usize)?;
        let dir = f.name.ends_with("sample_dir");
        let view = match peel(c).kind {
            _ if dir => View::Cube,
            K::Int(0) => View::Flat,
            _ => View::Layers,
        };
        let seen = w.sampled.views.entry(l).or_insert(view);
        *seen = (*seen).max(view);
        let (a, b, c) = (self.expr(w, a)?, self.expr(w, b)?, self.expr(w, c)?);
        let call = if dir { "kd" } else { "ks" };
        Some(format!("{call}{l}(p{l}, {a}, {b}, {c})"))
    }
}

/// The last part of a pipeline's first line: how many textures, then how
/// each is read when not all are flat (`2 f c`).
pub(crate) fn header(views: &[View]) -> String {
    let mut text = views.len().to_string();
    if views.iter().any(|v| *v != View::Flat) {
        for v in views {
            text.push_str(match v {
                View::Flat => " f",
                View::Layers => " a",
                View::Cube => " c",
                View::Depth => " d",
                View::List => " l",
            });
        }
    }
    text
}

/// The length of the list of textures, which the runtime sets for each
/// length a draw gives (`runtime/gpu/src/pipelines.rs`).
pub(crate) const KLEN: &str = "const klen: u32 = 1u;\n";

impl Body<'_> {
    /// Whether local `l` holds the fragment fn's list of textures.
    pub(crate) fn is_texture_list(&self, l: Local) -> bool {
        (self.f.locals.get(l as usize))
            .and_then(|t| crate::render_lists::list_item(self.program, *t))
            .is_some_and(|item| self.texture_ty(item))
    }

    /// `xs.len()` of the list of textures, an `Int32`; `None` for anything
    /// else.
    pub(crate) fn texture_list_len(&self, e: &Expr) -> Option<String> {
        let K::Convert(x, _) = &e.kind else {
            return None;
        };
        let K::Rt(RtOp::ListLen, args) = &x.kind else {
            return None;
        };
        let (K::Local(l) | K::Move(l)) = args.first()?.kind else {
            return None;
        };
        (e.ty == Type::I32 && self.is_texture_list(l)).then(|| "i32(klen)".to_string())
    }
}

impl<'p> Body<'p> {
    /// A list's key, an `Int32` made an `Int` for the CPU's list.
    fn int32_key(&mut self, w: &mut Writer<'p>, key: &Expr) -> Option<String> {
        match &key.kind {
            K::Convert(x, _) if x.ty == Type::I32 => self.expr(w, x),
            K::Int(n) => i32::try_from(*n).ok().map(|n| format!("i32({n})")),
            _ if key.ty == Type::I32 => self.expr(w, key),
            _ => None,
        }
    }
}

/// From a cube map's layer and its `u`, `v`, the direction to read
/// (spec 15.3's table, the other way).
const FACE: &str = "fn kface(u: f32, v: f32, layer: i32) -> vec3<f32> {
    let s = clamp(2.0 * u - 1.0, -1.0, 1.0);
    let t = clamp(2.0 * v - 1.0, -1.0, 1.0);
    var d = vec3<f32>(-s, -t, -1.0);
    switch clamp(layer, 0, 5) {
        case 0: { d = vec3<f32>(1.0, -t, -s); }
        case 1: { d = vec3<f32>(-1.0, -t, s); }
        case 2: { d = vec3<f32>(s, 1.0, t); }
        case 3: { d = vec3<f32>(s, -1.0, -t); }
        case 4: { d = vec3<f32>(s, -t, 1.0); }
        default: {}
    }
    return d;
}
";

/// The sampler and the textures a fragment fn reads, `views` saying how,
/// then the sampler that compares when one is a canvas's depths, and the
/// functions its calls on them call.
pub(crate) fn declarations(views: &[View], sampled: &Sampled) -> String {
    let mut text = String::from("@group(1) @binding(0) var ksampler: sampler;\n");
    for (k, v) in views.iter().enumerate() {
        let name = match v {
            View::List => "klist".to_string(),
            _ => format!("ktex{k}"),
        };
        text.push_str(&format!(
            "@group(1) @binding({}) var {name}: {};\n",
            k + 1,
            v.wgsl()
        ));
    }
    if views.contains(&View::List) {
        text.push_str(KLEN);
    }
    if views.contains(&View::Depth) {
        text.push_str(&format!(
            "@group(1) @binding({}) var kcompare: sampler_comparison;\n",
            views.len() + 1
        ));
    }
    let Some(s) = sampled.color else { return text };
    let give = format!("    return S{s}(c.x, c.y, c.z, c.w);\n}}\n");
    // Each texture of the list in turn, read by the pixels that picked
    // it: an index the same for every pixel, which every GPU with binding
    // arrays reads (software ones read no index that differs between
    // pixels), at the mipmap level the spot's own change picks. One out
    // of range reads none, and gives 0.
    if sampled.list {
        text.push_str(&format!(
            "fn kls(j: i32, u: f32, v: f32) -> S{s} {{\n    let uv = vec2<f32>(u, v);\n    let dx = dpdx(uv);\n    let dy = dpdy(uv);\n    var c = vec4<f32>(0.0);\n    for (var k = 0u; k < klen; k++) {{\n        if (j >= 0 && u32(j) == k) {{ c = textureSampleGrad(klist[k], ksampler, uv, dx, dy); }}\n    }}\n{give}"
        ));
    }
    if sampled.views.values().any(|v| *v == View::Cube) {
        text.push_str(FACE);
    }
    for (l, v) in &sampled.views {
        let at = match v {
            View::Depth | View::List => continue,
            View::Flat => "vec2<f32>(u, v)",
            View::Layers => "vec2<f32>(u, v), clamp(layer, 0, i32(textureNumLayers(t)) - 1)",
            View::Cube => "kface(u, v, layer)",
        };
        text.push_str(&format!(
            "fn ks{l}(t: {}, u: f32, v: f32, layer: i32) -> S{s} {{\n    let c = textureSample(t, ksampler, {at});\n{give}",
            v.wgsl()
        ));
        if *v == View::Cube {
            text.push_str(&format!(
                "fn kd{l}(t: texture_cube<f32>, x: f32, y: f32, z: f32) -> S{s} {{\n    let d = vec3<f32>(x, y, z);\n    let c = textureSample(t, ksampler, select(d, vec3<f32>(1.0, 0.0, 0.0), all(d == vec3<f32>(0.0))));\n{give}"
            ));
        }
    }
    text
}
