// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The pipelines a program can make, and the forms it can draw them in,
//! as `KAVACH_PAR_LOG=1 kavach build` lists them (spec 14.24.1). Each
//! `gpu.pipeline` call is compiled ahead in its usual form. Another form
//! comes from a frame's state: premultiplied blending, from
//! `frame.set_premultiplied` given anything but `false`, and each mask
//! `frame.set_mask` is given (all three for a mask that isn't written
//! out). Any pipeline may be drawn in any of them, so each form the
//! program's frames ask for is listed once, for all its pipelines.

use crate::Compiled;
use kavach_ast::visit::{VisitMut, walk_expr, walk_file};
use kavach_ast::{Expr, ExprKind};
use kavach_checker::Ty;

/// The masks a frame can draw with, besides none (spec 14.24.1).
const MASKS: [&str; 3] = ["Write", "Inside", "Outside"];

struct States<'c> {
    c: &'c Compiled,
    premultiplied: bool,
    masks: [bool; 3],
}

impl VisitMut for States<'_> {
    fn expr(&mut self, e: &mut Expr) {
        walk_expr(self, e);
        let ExprKind::Call { callee, args, .. } = &e.kind else {
            return;
        };
        let ExprKind::Field { base, name, .. } = &callee.kind else {
            return;
        };
        let frame = match self.c.expr_types.get(&(base.span.start, base.span.end)) {
            Some(Ty::Adt(d, _)) => self.c.resolution.defs[*d].name == "Frame",
            _ => false,
        };
        let ([arg], true) = (args.as_slice(), frame) else {
            return;
        };
        match (name.name.as_str(), &arg.value.kind) {
            ("set_premultiplied", ExprKind::Bool(false)) => {}
            ("set_premultiplied", _) => self.premultiplied = true,
            ("set_mask", ExprKind::Field { name: mask, .. }) if mask.name == "Off" => {}
            ("set_mask", ExprKind::Field { name: mask, .. })
                if MASKS.contains(&mask.name.as_str()) =>
            {
                let k = MASKS.iter().position(|m| *m == mask.name);
                self.masks[k.unwrap_or(0)] = true;
            }
            ("set_mask", _) => self.masks = [true; 3],
            _ => {}
        }
    }
}

/// The forms besides the usual one that `c`'s frames can draw a pipeline
/// in, as `KAVACH_PAR_LOG` names them when one is compiled during a
/// frame: `premultiplied`, `mask Inside`, `premultiplied, mask Inside`.
pub fn draw_forms(c: &Compiled) -> Vec<String> {
    let mut states = States {
        c,
        premultiplied: false,
        masks: [false; 3],
    };
    walk_file(&mut states, &mut c.file.clone());
    let mut masks = vec![None];
    masks.extend((MASKS.iter().zip(states.masks)).filter_map(|(m, on)| on.then_some(Some(*m))));
    let mut forms = Vec::new();
    for premultiplied in [false, true] {
        if premultiplied && !states.premultiplied {
            continue;
        }
        for mask in &masks {
            let mut parts = Vec::new();
            if premultiplied {
                parts.push("premultiplied".to_string());
            }
            if let Some(m) = mask {
                parts.push(format!("mask {m}"));
            }
            if !parts.is_empty() {
                forms.push(parts.join(", "));
            }
        }
    }
    forms
}

/// What `KAVACH_PAR_LOG=1 kavach build` prints of `c`'s pipelines: a line
/// for each `gpu.pipeline` call, in the order of the source, then the
/// forms compiled at a pipeline's first draw in them. Nothing for a
/// program with no pipeline.
pub fn pipeline_list(c: &Compiled) -> Vec<String> {
    let mut calls: Vec<_> = c.gpu_pipelines.iter().collect();
    calls.sort_by_key(|(span, _)| **span);
    let mut out: Vec<String> = calls
        .iter()
        .map(|((start, _), (v, f))| {
            let (file, line) = c.shown_location(*start);
            let (v, f) = (&c.resolution.defs[*v].name, &c.resolution.defs[*f].name);
            format!(
                "kavach: pipeline ({v}, {f}) at {file}:{line}, compiled ahead in its usual form"
            )
        })
        .collect();
    if !out.is_empty() {
        let forms = draw_forms(c);
        let forms = if forms.is_empty() {
            "none".to_string()
        } else {
            forms.join("; ")
        };
        out.push(format!(
            "kavach: forms a pipeline is compiled in at its first draw in them: {forms}"
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{draw_forms, pipeline_list};

    /// A program drawing with a pipeline, its frame's state set by `body`.
    fn drawing(body: &str) -> String {
        format!(
            "use std.gpu\n\ntype Corner {{\n    x: Float32\n    y: Float32\n}}\n\ntype Spot {{\n    position: (Float32, Float32, Float32, Float32)\n}}\n\ngpu vertex fn place(c: Corner) -> Spot {{\n    Spot(position: (c.x, c.y, 0.0, 1.0))\n}}\n\ngpu fragment fn solid(s: Spot) -> (Float32, Float32, Float32, Float32) {{\n    (1.0, 1.0, 1.0, 1.0)\n}}\n\nfn drawn(on: Bool, m: Mask) -> Int ! GpuError uses Window {{\n    const canvas = try gpu.canvas(4, 1)\n    const frame = try canvas.frame()\n    const p = gpu.pipeline(place, solid)\n{body}\n    frame.draw(p, [Corner(x: 0.0, y: 0.0)])\n    frame.show()\n    0\n}}\n\nfn main() uses Window, Console {{\n    print(drawn(true, Mask.Off) catch _ => 1)\n}}\n"
        )
    }

    fn forms_of(body: &str) -> Vec<String> {
        let c = crate::compile(&drawing(body), "main.kav", Default::default());
        assert!(!c.has_errors(), "{}", c.render());
        draw_forms(&c)
    }

    #[test]
    fn the_forms_come_from_the_frames_state() {
        let table: [(&str, &[&str]); 7] = [
            ("", &[]),
            (
                "    frame.set_premultiplied(false)\n    frame.set_mask(Mask.Off)",
                &[],
            ),
            ("    frame.set_premultiplied(true)", &["premultiplied"]),
            ("    frame.set_premultiplied(on)", &["premultiplied"]),
            ("    frame.set_mask(Mask.Inside)", &["mask Inside"]),
            (
                "    frame.set_mask(Mask.Write)\n    frame.set_premultiplied(true)",
                &["mask Write", "premultiplied", "premultiplied, mask Write"],
            ),
            (
                "    frame.set_mask(m)",
                &["mask Write", "mask Inside", "mask Outside"],
            ),
        ];
        for (body, forms) in table {
            assert_eq!(forms_of(body), forms.to_vec(), "{body}");
        }
    }

    #[test]
    fn the_list_names_each_pipeline_where_it_is_made() {
        let src = drawing("    frame.set_mask(Mask.Outside)");
        let c = crate::compile(&src, "main.kav", Default::default());
        assert_eq!(
            pipeline_list(&c),
            [
                "kavach: pipeline (place, solid) at main.kav:23, compiled ahead in its usual form",
                "kavach: forms a pipeline is compiled in at its first draw in them: mask Outside",
            ]
        );
        let none = crate::compile("fn main() {\n}\n", "main.kav", Default::default());
        assert!(pipeline_list(&none).is_empty());
    }
}
