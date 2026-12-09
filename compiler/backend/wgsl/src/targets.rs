// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A fragment fn giving several colours (spec 15.3, 14.24.1): a record of
//! 2 to 4, each a `vec4<f32>` at a location of its own, one for each
//! picture a frame draws into at once. Its entries are the ones a fn of
//! one colour has (`render.rs`): `fs_main`; `fs_mask`, which leaves out
//! the pixels whose first colour has no opacity; and, for multiplying,
//! `fs_premultiplied`, each colour multiplied by its own opacity.

use crate::vec::vec_type;
use kavach_kir::{Program, Type};

/// The entries of a fragment fn called as `call`, giving a record of the
/// colours `colors`, each four `f32`s or a `Vec4`, blended as `blend`.
pub(crate) fn fragments(
    program: &Program,
    call: &str,
    colors: &[Type],
    blend: Option<&str>,
) -> Option<String> {
    let mut outs = Vec::new();
    let mut sets = Vec::new();
    for (k, t) in colors.iter().enumerate() {
        outs.push(format!("@location({k}) c{k}: vec4<f32>"));
        let color = match vec_type(program, *t) {
            Some(_) => format!("c.f{k}"),
            None => {
                let f = format!("c.f{k}");
                format!("vec4<f32>({f}.f0, {f}.f1, {f}.f2, {f}.f3)")
            }
        };
        sets.push(format!("    o.c{k} = {color};\n"));
    }
    let mut text = format!("struct FOut {{ {} }}\n", outs.join(", "));
    text.push_str(&format!(
        "fn fs_colors(i: VOut) -> FOut {{\n    let c = {call};\n    var o: FOut;\n{}    return o;\n}}\n",
        sets.concat()
    ));
    text.push_str("@fragment\nfn fs_main(i: VOut) -> FOut {\n    return fs_colors(i);\n}\n");
    text.push_str("@fragment\nfn fs_mask(i: VOut) -> FOut {\n    let o = fs_colors(i);\n    if (o.c0.w <= 0.0) {\n        discard;\n    }\n    return o;\n}\n");
    if blend == Some("multiply") {
        let each: String = (0..colors.len())
            .map(|k| format!("    o.c{k} = vec4<f32>(o.c{k}.xyz * o.c{k}.w, o.c{k}.w);\n"))
            .collect();
        text.push_str(&format!(
            "@fragment\nfn fs_premultiplied(i: VOut) -> FOut {{\n    var o = fs_colors(i);\n{each}    return o;\n}}\n"
        ));
    }
    Some(text)
}
