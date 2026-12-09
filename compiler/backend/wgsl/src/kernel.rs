// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The kernel of a `gpu.run` (spec 15.7): a `gpu kernel fn` run once for
//! each number from 0 to `n - 1`, all at once. Its lists are the
//! kernel's storage buffers, in the order it takes them, one 32-bit word
//! per item or per field of a record item: read only, or read and written
//! when it sets their items. `info`, a uniform buffer, holds `n`, then
//! each list's length, then the values it takes, a word each (a record's
//! fields one after another); `stop` follows, as in every kernel
//! (`lib.rs`). The header says what each list is, after `// kernel`: `r`
//! read, `w` written, and its words per item (`// kernel w4 r1`). An item
//! out of range stops with code 29, its index and the list's length.

use crate::expr::{Body, Writer};
use crate::prelude::{PRELUDE, load, store, wgsl_type};
use crate::{LOOPS_END, struct_fields};
use kavach_kir::{Expr, ExprKind as K, FuncId, Local, Program, RtOp, Shape, Stmt, Type};
use std::collections::HashMap;

/// The code of an item out of range (`runtime/native/src/rt_gpu.rs`).
const OUT_OF_RANGE: u32 = 29;

/// One of a kernel's lists, as it binds it.
pub(crate) struct List {
    /// The type of each word of an item: the item, or a record's fields.
    pub(crate) words: Vec<Type>,
    pub(crate) item: Type,
    pub(crate) written: bool,
}

/// Word `k` of `info`, which holds four to an element.
fn info(k: usize) -> String {
    format!("info[{}u].{}", k / 4, ["x", "y", "z", "w"][k % 4])
}

/// The item type of list type `t`, when it is a list.
fn list_item(program: &Program, t: Type) -> Option<Type> {
    let Type::Ref(id) = t else { return None };
    match program.shapes.get(id as usize)? {
        Shape::List(item) => Some(*item),
        _ => None,
    }
}

/// The WGSL of the kernel `gpu.run` runs as function `fid`, or `None`
/// when it uses something a GPU can't do: then the CPU runs it.
pub(crate) fn run_kernel(program: &Program, fid: FuncId) -> Option<String> {
    let f = program.functions.get(fid as usize)?;
    let (&first, rest) = f.params.split_first()?;
    if f.locals[first as usize] != Type::I32 {
        return None;
    }
    let mut w = Writer::new(program);
    let mut lists = HashMap::new();
    let mut values = Vec::new();
    for &p in rest {
        let t = f.locals[p as usize];
        match list_item(program, t) {
            Some(item) => {
                let words = match wgsl_type(item) {
                    Some(_) => vec![item],
                    None => struct_fields(program, item)?,
                };
                lists.insert(p, w.lists.len());
                w.lists.push(List {
                    words,
                    item,
                    written: false,
                });
            }
            None => values.push((p, t)),
        }
    }
    let name = w.kernel_function(fid, lists)?;
    // The values after the lists' lengths in `info`.
    let mut at = 1 + w.lists.len();
    let mut args = vec!["bitcast<i32>(i)".to_string()];
    for (_, t) in values {
        let arg = match wgsl_type(t) {
            Some(_) => load(&info(at), t),
            None => {
                let fields = struct_fields(program, t)?;
                let made = w.name_of(t)?;
                let parts: Vec<String> = (fields.iter().enumerate())
                    .map(|(k, t)| load(&info(at + k), *t))
                    .collect();
                at += fields.len() - 1;
                format!("{made}({})", parts.join(", "))
            }
        };
        at += 1;
        args.push(arg);
    }
    let kinds: Vec<String> = (w.lists.iter())
        .map(|l| format!("{}{}", if l.written { "w" } else { "r" }, l.words.len()))
        .collect();
    let mut text = format!(
        "// work {}\n// kernel {}\n",
        crate::cost::work(program, fid),
        kinds.join(" ")
    );
    if !w.open_loop {
        text.push_str(LOOPS_END);
        text.push('\n');
    }
    for (code, message) in w.panics.iter().enumerate() {
        let message = message.replace('\n', " ");
        text.push_str(&format!("// stop {}: {message}\n", 100 + code));
    }
    let n = w.lists.len();
    for (k, l) in w.lists.iter().enumerate() {
        let access = if l.written { "read_write" } else { "read" };
        text.push_str(&format!(
            "@group(0) @binding({k}) var<storage, {access}> b{k}: array<u32>;\n"
        ));
    }
    let elements = at.div_ceil(4).max(1);
    text.push_str(&format!(
        "@group(0) @binding({n}) var<uniform> info: array<vec4<u32>, {elements}>;\n@group(0) @binding({}) var<storage, read_write> stop: array<atomic<u32>, 5>;\n",
        n + 1
    ));
    // The frame of every kernel, but its buffers.
    for line in PRELUDE.lines().filter(|l| !l.starts_with("@group")) {
        text.push_str(&line.replace("info[0] ==", "info[0].x =="));
        text.push('\n');
    }
    for k in 0..n {
        text.push_str(&helpers(&mut w, k)?);
    }
    for &id in &w.structs {
        let fields = struct_fields(program, Type::Ref(id))?;
        let typed: Vec<String> = (fields.iter().enumerate())
            .map(|(k, t)| Some(format!("f{k}: {}", wgsl_type(*t)?)))
            .collect::<Option<_>>()?;
        text.push_str(&format!("struct S{id} {{ {} }}\n", typed.join(", ")));
    }
    text.push_str(&w.out);
    text.push_str(&format!(
        "@compute @workgroup_size(256)\nfn main(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {{\n    let i = id.x + id.y * groups.x * 256u;\n    if (i >= info[0].x) {{ return; }}\n    {name}({});\n}}\n",
        args.join(", ")
    ));
    Some(text)
}

/// List `k`'s functions: where item `j` starts (`at`), reading it
/// (`get`) and setting it (`set`). Out of range, `at` stops the item and
/// gives `0xffffffff`, and `set` writes nothing.
fn helpers(w: &mut Writer<'_>, k: usize) -> Option<String> {
    let l = &w.lists[k];
    let (len, width) = (info(1 + k), l.words.len());
    let mut text = format!(
        "fn at{k}(j: i32, line: u32) -> u32 {{\n    if (j < 0 || u32(j) >= {len}) {{ halt({OUT_OF_RANGE}u, bitcast<u32>(j), {len}, line); return 0xffffffffu; }}\n    return u32(j) * {width}u;\n}}\n"
    );
    let (words, item) = (l.words.clone(), l.item);
    let ty = w.name_of(item)?;
    let loads: Vec<String> = (words.iter().enumerate())
        .map(|(f, t)| load(&format!("b{k}[a + {f}u]"), *t))
        .collect();
    let value = match wgsl_type(item) {
        Some(_) => loads[0].clone(),
        None => format!("{ty}({})", loads.join(", ")),
    };
    text.push_str(&format!(
        "fn get{k}(j: i32, line: u32) -> {ty} {{\n    let a = at{k}(j, line);\n    return {value};\n}}\n"
    ));
    if w.lists[k].written {
        let stores: Vec<String> = (words.iter().enumerate())
            .map(|(f, t)| {
                let part = match wgsl_type(item) {
                    Some(_) => "v".to_string(),
                    None => format!("v.f{f}"),
                };
                format!("    b{k}[a + {f}u] = {};\n", store(&part, *t))
            })
            .collect();
        text.push_str(&format!(
            "fn set{k}(j: i32, v: {ty}, line: u32) {{\n    let a = at{k}(j, line);\n    if (a == 0xffffffffu) {{ return; }}\n{}}}\n",
            stores.concat()
        ));
    }
    Some(text)
}

impl<'p> Body<'p> {
    /// The list of the kernel's that `e` names, if any.
    fn list_at(&self, e: &Expr) -> Option<usize> {
        match &e.kind {
            K::Local(l) | K::Move(l) => self.lists.get(l).copied(),
            _ => None,
        }
    }

    /// A list's key, an `Int` made from an `Int32` (`lower_gpu_run.rs`),
    /// as the `Int32`.
    fn key(&mut self, w: &mut Writer<'p>, key: &Expr) -> Option<String> {
        match &key.kind {
            K::Convert(x, _) if x.ty == Type::I32 => self.expr(w, x),
            K::Int(n) => Some(format!("{}", i32::try_from(*n).ok()?)),
            _ if key.ty == Type::I32 => self.expr(w, key),
            _ => None,
        }
    }

    /// In a kernel: `e` when it reads or sets one of its lists, or uses
    /// one; `None` for anything else, and `Some(None)` for a use a GPU
    /// can't make.
    pub(crate) fn list_expr(&mut self, w: &mut Writer<'p>, e: &Expr) -> Option<Option<String>> {
        if self.lists.is_empty() {
            return None;
        }
        Some(match &e.kind {
            K::Index(base, key) | K::InRange(base, key) => {
                let k = self.list_at(base)?;
                self.key(w, key)
                    .map(|j| format!("get{k}({j}, {}u)", e.line))
            }
            // `xs.len()`: an `Int32` in a kernel.
            K::Convert(x, _) if e.ty == Type::I32 => match &x.kind {
                K::Rt(RtOp::ListLen, args) => {
                    let k = self.list_at(args.first()?)?;
                    Some(format!("i32({})", info(1 + k)))
                }
                _ => return None,
            },
            K::Rt(RtOp::ListPrefetch, _) => Some(String::new()),
            K::Assign(l, v) if self.lists.contains_key(l) || self.list_value(v) => {
                self.set_list(w, *l, v).map(|_| String::new())
            }
            K::Local(l) | K::Move(l) if self.lists.contains_key(l) => None,
            K::Rt(RtOp::ListLen | RtOp::ListSet, _) => None,
            _ => return None,
        })
    }

    /// In a kernel: a `let` of one of its lists, and a `return`, which
    /// gives nothing; `None` for any other statement.
    pub(crate) fn list_stmt(&mut self, w: &mut Writer<'p>, s: &Stmt) -> Option<Option<()>> {
        if !self.kernel {
            return None;
        }
        Some(match s {
            Stmt::Let(l, v) if self.list_value(v) => self.set_list(w, *l, v),
            Stmt::Return(None) => {
                self.line("return;");
                Some(())
            }
            Stmt::Return(Some(v)) if self.gives_lists(v) => {
                self.line("return;");
                Some(())
            }
            _ => return None,
        })
    }

    /// Whether `v` is one of the kernel's lists, or one with an item set.
    fn list_value(&self, v: &Expr) -> bool {
        match &v.kind {
            K::Rt(RtOp::ListSet, args) => args.first().and_then(|b| self.list_at(b)).is_some(),
            _ => self.list_at(v).is_some(),
        }
    }

    /// `l = v`, where `v` is one of the kernel's lists, maybe with an item
    /// set: `l` names that list from here on.
    fn set_list(&mut self, w: &mut Writer<'p>, l: Local, v: &Expr) -> Option<()> {
        let k = match &v.kind {
            K::Rt(RtOp::ListSet, args) => {
                let [base, key, value] = &args[..] else {
                    return None;
                };
                let k = self.list_at(base)?;
                let j = self.key(w, key)?;
                let x = self.expr(w, value)?;
                w.lists[k].written = true;
                self.line(&format!("set{k}({j}, {x}, {}u);", v.line));
                k
            }
            _ => self.list_at(v)?,
        };
        self.lists.insert(l, k);
        Some(())
    }
}
