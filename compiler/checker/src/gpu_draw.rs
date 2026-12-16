// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `gpu vertex fn` and `gpu fragment fn` (spec 15.3): what each takes and
//! gives; `gpu.pipeline(v, f)`, typed by what `v` takes and whether `f`
//! takes textures; and the arguments of `frame.draw`, which must give what
//! the two take.

use crate::checker::{Checker, Shape};
use crate::gpu::{gpu_type, vector};
use crate::op_impls::a_shown;
use crate::ty::{Prim, Ty};
use kavach_ast::Code;
use kavach_ast::*;
use kavach_resolver::DefId;

fn is_f32(t: &Ty) -> bool {
    matches!(t, Ty::Prim(Prim::Float32))
}

/// What a vertex's or instance's field may be: what a GPU reads from a
/// buffer as it is.
fn attribute(t: &Ty) -> bool {
    matches!(t, Ty::Prim(Prim::Float32 | Prim::Int32 | Prim::UInt32))
}

/// Four `Float32`s: a corner's `position`, or a pixel's color.
fn four(t: &Ty) -> bool {
    vector(t) && matches!(t, Ty::Tuple(ts) if ts.len() == 4)
}

const TAKES: &str = "a `gpu vertex fn` takes the vertex, then the instance and the value shared by the draw if it has them: one to three records of 1 to 16 `Float32`, `Int32` or `UInt32` fields (spec 15.3)";

/// The most fields a vertex and an instance have between them: what a
/// GPU reads from its buffers for each corner.
const ATTRIBUTES: usize = 16;
/// The most lists a draw's shared value holds: with its numbers, what
/// every GPU binds to one draw (spec 15.3).
const LISTS: usize = 6;
const SHARED: &str = "the value shared by a draw holds at most 6 lists, of `Float32`s, `Int32`s, `UInt32`s or `Bool`s or of records or tuples of 1 to 16 of them, and at most 16 other fields, each a `Float32`, `Int32` or `UInt32` (spec 15.3)";
const CORNER: &str = "a record with the field `position: (Float32, Float32, Float32, Float32)` and at most 8 more fields, each a `Float32` (spec 15.3)";

impl Checker<'_> {
    /// The fields of `t`, if it is a record with no type arguments.
    fn record_fields(&self, t: &Ty) -> Option<Vec<(String, Ty)>> {
        let Ty::Adt(def, args) = t else {
            return None;
        };
        match self.types.get(def).map(|i| &i.shape) {
            Some(Shape::Record(fs)) if args.is_empty() => Some(
                (fs.iter())
                    .map(|f| (f.name.clone(), self.defaulted(&f.ty)))
                    .collect(),
            ),
            _ => None,
        }
    }

    /// A vertex, an instance or a shared value.
    fn draw_input(&self, t: &Ty) -> bool {
        self.record_fields(t)
            .is_some_and(|fs| (1..=16).contains(&fs.len()) && fs.iter().all(|(_, t)| attribute(t)))
    }

    /// A draw's shared value: up to 16 numbers, as a vertex's, and up to
    /// 6 lists read by index (spec 15.3).
    fn shared_input(&self, t: &Ty) -> bool {
        self.record_fields(t).is_some_and(|fs| {
            let lists = fs.iter().filter(|(_, t)| matches!(t, Ty::List(_))).count();
            !fs.is_empty()
                && fs.len() - lists <= ATTRIBUTES
                && lists <= LISTS
                && fs.iter().all(|(_, t)| attribute(t) || self.draw_list(t))
        })
    }

    /// A list a draw's shared value may hold: of numbers or `Bool`s, or
    /// of records or tuples of 1 to 16 of them, a GPU reads as words.
    fn draw_list(&self, t: &Ty) -> bool {
        let Ty::List(item) = t else { return false };
        let item = self.defaulted(item);
        let fields = match &item {
            Ty::Tuple(ts) => Some(ts.clone()),
            t => (self.record_fields(t)).map(|fs| fs.into_iter().map(|(_, t)| t).collect()),
        };
        gpu_type(&item)
            || fields
                .is_some_and(|fs| (1..=ATTRIBUTES).contains(&fs.len()) && fs.iter().all(gpu_type))
    }

    /// The lists of the shared value a vertex or fragment fn takes: its
    /// parameter and each list field's name, which its body reads by
    /// index (spec 15.3).
    pub(crate) fn draw_lists(&self, f: &FnDecl, def: DefId) -> Vec<(DefId, String)> {
        let (true, Some(sig)) = (
            matches!(f.gpu_stage, GpuStage::Vertex | GpuStage::Fragment),
            self.fns.get(&def),
        ) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for (p, info) in f.params.iter().zip(&sig.params) {
            let fields = self.record_fields(&self.inf.resolve(&info.ty));
            let Some(&d) = self.decl.get(&p.name.span.start) else {
                continue;
            };
            for (name, t) in fields.unwrap_or_default() {
                if matches!(t, Ty::List(_)) {
                    out.push((d, name));
                }
            }
        }
        out
    }

    /// What a vertex fn gives and a fragment fn takes.
    fn corner(&self, t: &Ty) -> bool {
        self.record_fields(t).is_some_and(|fs| {
            fs.len() <= 9
                && fs
                    .iter()
                    .filter(|(n, t)| n == "position" && self.four_floats(t))
                    .count()
                    == 1
                && fs
                    .iter()
                    .all(|(n, t)| (n == "position" && self.four_floats(t)) || is_f32(t))
        })
    }

    /// A vertex or fragment fn's parameters and result.
    pub(crate) fn stage_signature(&mut self, f: &FnDecl, def: DefId) {
        let Some(sig) = self.fns.get(&def).cloned() else {
            return;
        };
        let params: Vec<Ty> = sig.params.iter().map(|p| self.inf.resolve(&p.ty)).collect();
        let ret = self.inf.resolve(&sig.ret);
        let name = &f.name.name;
        if f.gpu_stage == GpuStage::Vertex {
            let inputs = params.iter().take(2).all(|t| self.draw_input(t));
            let shared = params.get(2).is_none_or(|t| self.shared_input(t));
            if !(1..=3).contains(&params.len()) || !inputs {
                self.error(f.name.span, Code::Gpu, TAKES);
            } else if !shared {
                self.error(f.name.span, Code::Gpu, SHARED);
            }
            let count = |t: &Ty| self.record_fields(t).map_or(0, |fs| fs.len());
            let read: usize = params.iter().take(2).map(count).sum();
            if read > ATTRIBUTES {
                self.error(f.name.span, Code::Gpu, format!("a vertex and an instance have at most {ATTRIBUTES} fields between them, and `{name}` takes {read}: a GPU reads at most {ATTRIBUTES} for each corner (spec 15.3)"));
            }
            if !self.corner(&ret) {
                self.error(
                    f.name.span,
                    Code::Gpu,
                    format!("`{name}` must give {CORNER}"),
                );
            }
        } else {
            if params.is_empty() || !self.corner(&params[0]) {
                self.error(
                    f.name.span,
                    Code::Gpu,
                    format!("a `gpu fragment fn` takes what the vertex fn gives: {CORNER}"),
                );
            }
            let texture = self.builtin_ty("Texture");
            // The draw's shared value may come first (spec 15.3), and a
            // list of textures last.
            let list = Ty::List(Box::new(texture.clone()));
            let shared = params
                .get(1)
                .is_some_and(|t| *t != texture && *t != list && self.shared_input(t));
            let lists = (params.get(1).filter(|t| **t != texture))
                .and_then(|t| self.record_fields(t))
                .is_some_and(|fs| fs.iter().any(|(_, t)| matches!(t, Ty::List(_))));
            if lists && !shared {
                self.error(f.name.span, Code::Gpu, SHARED);
            } else if params
                .iter()
                .enumerate()
                .skip(1 + usize::from(shared))
                .any(|(k, t)| *t != texture && (*t != list || k + 1 != params.len()))
            {
                self.error(f.name.span, Code::Gpu, "after what the vertex fn gives, a `gpu fragment fn` takes the value shared by the draw, if it reads it, then only `Texture`s, and last a `[Texture]` it picks from (spec 15.3)");
            }
            // One colour, or a record of 2 to 4, one for each picture a
            // frame draws into at once (spec 15.3, 14.24.1).
            let colors = self.record_fields(&ret).is_some_and(|fs| {
                (2..=4).contains(&fs.len()) && fs.iter().all(|(_, t)| self.four_floats(t))
            });
            if !self.four_floats(&ret) && !colors {
                self.error(f.name.span, Code::Gpu, format!("`{name}` must give the pixel's color: `(Float32, Float32, Float32, Float32)`, red, green, blue and opacity, each from 0 to 1; or a record of 2 to 4 such colours, one for each picture (spec 15.3)"));
            }
        }
    }

    /// `gpu.pipeline(v, f)`: a `Pipeline<V, I, S, T>`, where `V`, `I` and
    /// `S` are what `v` takes, `NoInput` for what it doesn't, and `T` is
    /// `Texture` when `f` takes textures. `depth:` is `true` or `false`.
    pub(crate) fn pipeline_call(&mut self, all: &[Arg], span: Span) -> Ty {
        for a in all {
            self.value(&a.value, None);
        }
        let args: Vec<Arg> = all.iter().filter(|a| a.name.is_none()).cloned().collect();
        for a in all.iter().filter(|a| a.name.is_some()) {
            self.pipeline_option(a);
        }
        let stage = |c: &Self, a: &Arg| match &a.value.kind {
            ExprKind::Name(id) => c
                .res
                .uses
                .get(&id.span.start)
                .and_then(|d| Some((*d, *c.gpu_stages.get(d)?))),
            _ => None,
        };
        let found = match &args[..] {
            [v, f] => (stage(self, v), stage(self, f)),
            _ => (None, None),
        };
        let (Some((vd, GpuStage::Vertex)), Some((fd, GpuStage::Fragment))) = found else {
            self.error(span, Code::Gpu, "`gpu.pipeline` takes a `gpu vertex fn` and a `gpu fragment fn`, by name: `gpu.pipeline(place, glow)` (spec 15.3)");
            return Ty::Error;
        };
        let (Some(vs), Some(fs)) = (self.fns.get(&vd).cloned(), self.fns.get(&fd).cloned()) else {
            return Ty::Error;
        };
        let gives = self.inf.resolve(&vs.ret);
        let takes = fs.params.first().map(|p| self.inf.resolve(&p.ty));
        if takes.as_ref() != Some(&gives) {
            let (v, f) = (&self.res.defs[vd].name, &self.res.defs[fd].name);
            let (gives, takes) = (
                a_shown(&self.show(&gives)),
                takes.map_or("no value".into(), |t| a_shown(&self.show(&t))),
            );
            self.error(args[1].value.span, Code::Gpu, format!("`{f}` takes {takes}, and `{v}` gives {gives}: a fragment fn takes what the vertex fn gives (spec 15.3)"));
        }
        self.pipelines.insert((span.start, span.end), (vd, fd));
        let nothing = self.builtin_ty("NoInput");
        let mut inputs: Vec<Ty> = (0..3)
            .map(|k| {
                vs.params
                    .get(k)
                    .map_or(nothing.clone(), |p| self.inf.resolve(&p.ty))
            })
            .collect();
        // The value shared by the draw, which the fragment fn may read
        // too, or alone (spec 15.3).
        let texture = self.builtin_ty("Texture");
        let after: Vec<Ty> = fs
            .params
            .iter()
            .skip(1)
            .map(|p| self.inf.resolve(&p.ty))
            .collect();
        let list = Ty::List(Box::new(texture.clone()));
        if let Some(shared) = after.first().filter(|t| **t != texture && **t != list) {
            if inputs[2] == nothing {
                inputs[2] = shared.clone();
            } else if inputs[2] != *shared {
                let (v, s) = (self.show(&inputs[2]), a_shown(&self.show(shared)));
                self.error(args[1].value.span, Code::Gpu, format!("the vertex fn takes a shared `{v}` and the fragment fn {s}: a draw has one value shared by both (spec 15.3)"));
            }
        }
        inputs.push(match after.contains(&texture) || after.contains(&list) {
            true => texture,
            false => nothing,
        });
        Ty::Builtin("Pipeline", inputs)
    }

    /// A named argument of `gpu.pipeline`: `depth:` written `true` or
    /// `false`, `shape:` a `Shape` and `blend:` a `Blend` written by
    /// name, as `Shape.Lines`: each is part of the pipeline, compiled
    /// before it draws (spec 15.3).
    fn pipeline_option(&mut self, a: &Arg) {
        let name = a.name.as_ref().map_or("", |n| n.name.as_str());
        let named = |c: &Self, ty: &str| {
            let variant = match &a.value.kind {
                ExprKind::Field { base, .. } => matches!(base.kind, ExprKind::Name(_)),
                _ => false,
            };
            let typed = c.type_at(a.value.type_span()).map(|t| c.inf.resolve(&t));
            variant
                && matches!((typed, c.res.std_type(ty)), (Some(Ty::Adt(d, _)), Some(s)) if d == s)
        };
        let why = match name {
            "depth" if !matches!(a.value.kind, ExprKind::Bool(_)) => {
                "`depth:` is written `true` or `false`"
            }
            "shape" if !named(self, "Shape") => {
                "`shape:` is written `Shape.Triangles`, `Shape.Lines` or `Shape.Points`"
            }
            "blend" if !named(self, "Blend") => {
                "`blend:` is written `Blend.Over`, `Blend.Add` or `Blend.Multiply`"
            }
            "depth" | "shape" | "blend" => return,
            _ => {
                self.error(a.value.span, Code::Gpu, "`gpu.pipeline` takes a `gpu vertex fn`, a `gpu fragment fn`, and `depth:`, `shape:` and `blend:` (spec 15.3)");
                return;
            }
        };
        self.error(
            a.value.span,
            Code::Gpu,
            format!("{why}: it is part of the pipeline, compiled before it draws (spec 15.3)"),
        );
    }

    /// `frame.draw(p, vertices, …)` must give the instances and the shared
    /// value `p`'s vertex fn takes.
    pub(crate) fn check_draw_args(&mut self, args: &[Arg], span: Span) {
        let Some(first) = args.first() else {
            return;
        };
        let typed = self
            .type_at(first.value.type_span())
            .map(|t| self.inf.resolve(&t));
        let Some(Ty::Builtin("Pipeline", inputs)) = typed else {
            return;
        };
        let nothing = self.builtin_ty("NoInput");
        for (k, name) in [(1, "instances"), (2, "shared"), (3, "textures")] {
            let given = args
                .iter()
                .any(|a| a.name.as_ref().is_some_and(|n| n.name == name));
            if inputs.get(k).is_some_and(|t| *t != nothing) && !given {
                let t = a_shown(&self.show(&inputs[k]));
                let who = if k == 3 { "fragment" } else { "vertex" };
                self.error(
                    span,
                    Code::Gpu,
                    format!(
                        "this pipeline's {who} fn takes {t} too: give it as `{name}:` (spec 15.3)"
                    ),
                );
            }
        }
    }
}

impl Checker<'_> {
    /// `std.vec`'s type `t` is (spec 14.28): `Vec4`, `Mat4` and the rest.
    pub(crate) fn std_vec_def(&self, def: DefId) -> bool {
        ["Vec2", "Vec3", "Vec4", "Mat3", "Mat4", "Quat"]
            .iter()
            .any(|n| self.res.std_type(n) == Some(def))
    }

    /// Four `Float32`s: a tuple of them, or `std.vec`'s `Vec4<Float32>`, as
    /// a corner's `position` or a pixel's color (spec 15.3, 14.28).
    pub(crate) fn four_floats(&self, t: &Ty) -> bool {
        match t {
            Ty::Adt(def, args) => {
                self.res.std_type("Vec4") == Some(*def)
                    && matches!(args[..], [Ty::Prim(Prim::Float32)])
            }
            t => four(t),
        }
    }
}
