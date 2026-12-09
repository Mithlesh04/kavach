// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A KIR function as a WGSL function: its parameters, its locals and
//! temporaries, and its body (`expr.rs`). A kernel's own function (spec
//! 15.7) takes its lists as the kernel's buffers, not as parameters,
//! its textures as storage textures, and gives nothing back.

use crate::expr::{Body, Writer};
use crate::{ty_name, wgsl_type};
use kavach_kir::{ExprKind as K, FuncId, Local};
use std::collections::HashMap;

impl<'p> Writer<'p> {
    /// Writes function `fid` and those it calls; gives its WGSL name. With
    /// `env`, that parameter is the closure, whose fields are captures.
    pub(crate) fn function(&mut self, fid: FuncId, env: Option<Local>) -> Option<String> {
        self.write_function(fid, env, HashMap::new(), false)
    }

    /// Writes kernel `fid`, whose list parameters `lists` holds, each with
    /// its place among the kernel's lists.
    pub(crate) fn kernel_function(
        &mut self,
        fid: FuncId,
        lists: HashMap<Local, usize>,
    ) -> Option<String> {
        self.write_function(fid, None, lists, true)
    }

    fn write_function(
        &mut self,
        fid: FuncId,
        env: Option<Local>,
        lists: HashMap<Local, usize>,
        kernel: bool,
    ) -> Option<String> {
        if let Some(name) = self.names.get(&fid) {
            return Some(name.clone());
        }
        // `f16`, `f32` and `f64` are WGSL's own names, never a function's.
        let name = match fid {
            16 | 32 | 64 => format!("f{fid}_"),
            _ => format!("f{fid}"),
        };
        self.names.insert(fid, name.clone());
        let f = self.program().functions.get(fid as usize)?;
        let ret = match kernel {
            true => String::new(),
            false => format!(" -> {}", self.name_of(f.ret)?),
        };
        // Only the entry (the closure's function) takes the item.
        let item = self.item.clone().filter(|_| env.is_some());
        let mut b = Body {
            program: self.program(),
            f,
            env,
            item: item.as_ref().map(|(l, _)| *l),
            code: String::new(),
            temps: Vec::new(),
            depth: 1,
            texture: self.texture,
            lists,
            kernel,
            textures: HashMap::new(),
            given: Vec::new(),
        };
        let params: Vec<Local> = (f.params.iter().copied())
            // A kernel's textures are its globals (`kernel.rs`).
            .filter(|p| {
                Some(*p) != env
                    && !b.lists.contains_key(p)
                    && !(kernel && b.is_texture(*p))
                    && !b.is_texture_list(*p)
            })
            .collect();
        let whole = b.item;
        let plain: Vec<Local> = (params.iter().copied())
            .filter(|p| Some(*p) != whole && !b.is_texture(*p))
            .collect();
        for p in plain {
            b.line(&format!("l{p} = p{p};"));
        }
        // The item as one value too, for a use of all of it.
        if let (Some(l), Some((_, fields))) = (whole, &item)
            && let Some(made) = ty_name(self.program(), f.locals[l as usize])
        {
            let parts: Vec<String> = (0..fields.len()).map(|k| format!("p{l}_{k}")).collect();
            b.line(&format!("l{l} = {made}({});", parts.join(", ")));
        }
        for s in &f.body.stmts {
            b.stmt(self, s)?;
        }
        match (kernel, f.body.value.as_deref()) {
            // A kernel's value is its `inout` lists, given back: nothing
            // on the GPU, where they are its buffers.
            (true, Some(v)) if b.gives_lists(v) => {}
            (true, Some(v)) => {
                let v = b.expr(self, v)?;
                if !v.is_empty() {
                    b.line(&format!("_ = {v};"));
                }
            }
            (true, None) => {}
            (false, v) => {
                let value = b.expr(self, v?)?;
                b.line(&format!("return {value};"));
            }
        }
        let mut text = format!("fn {name}(");
        let mut typed = Vec::new();
        for p in &params {
            match &item {
                Some((l, fields)) if l == p => {
                    for (k, t) in fields.iter().enumerate() {
                        typed.push(format!("p{p}_{k}: {}", wgsl_type(*t)?));
                    }
                }
                _ if b.is_texture(*p) => typed.push(format!("p{p}: {}", self.sampled.wgsl(*p))),
                _ => typed.push(format!("p{p}: {}", self.name_of(f.locals[*p as usize])?)),
            }
        }
        text.push_str(&typed.join(", "));
        text.push_str(&format!("){ret} {{\n"));
        for (l, t) in f.locals.iter().enumerate() {
            if Some(l as Local) != env
                && !b.given.contains(&(l as Local))
                && let Some(wt) = self.name_of(*t)
            {
                text.push_str(&format!("    var l{l}: {wt};\n"));
            }
        }
        for (k, t) in b.temps.iter().enumerate() {
            text.push_str(&format!("    var t{k}: {};\n", self.name_of(*t)?));
        }
        match self.group {
            true => text.push_str(&crate::group::without_early_ends(&b.code)),
            false => text.push_str(&b.code),
        }
        text.push_str("}\n\n");
        self.out.push_str(&text);
        Some(name)
    }
}

impl Body<'_> {
    /// Whether `v` is a kernel's lists given back: one of them, or a tuple
    /// of them.
    pub(crate) fn gives_lists(&self, v: &kavach_kir::Expr) -> bool {
        match &v.kind {
            // A texture is a handle: giving it back does nothing.
            _ if self.texture_ty(v.ty) => true,
            K::Local(l) | K::Move(l) => self.lists.contains_key(l) || self.given.contains(l),
            K::Tuple(items) => items.iter().all(|x| self.gives_lists(x)),
            _ => false,
        }
    }
}
