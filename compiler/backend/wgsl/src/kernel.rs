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
//! read, `w` written, `a` changed by atomics (its items `atomic<i32>`
//! or `atomic<u32>`), and its words per item (`// kernel w4 r1`). An item
//! out of range stops with code 29, its index and the list's length.
//! A texture it stores into (spec 15.7) is a storage texture bound after
//! `stop`, its number a word of `info`; `// textures 0 2` says which
//! words of the values are those numbers.

use crate::expr::{Body, Writer};
use crate::prelude::{PRELUDE, load, store, wgsl_type};
use crate::{LOOPS_END, struct_fields};
use kavach_kir::{Expr, ExprKind as K, FuncId, Local, Program, RtOp, Shape, Stmt, Type, walk};
use std::collections::HashMap;

/// The code of an item out of range (`runtime/native/features/src/rt_gpu.rs`).
const OUT_OF_RANGE: u32 = 29;

/// One of a kernel's lists, as it binds it.
pub(crate) struct List {
    /// The type of each word of an item: the item, or a record's fields.
    pub(crate) words: Vec<Type>,
    pub(crate) item: Type,
    pub(crate) written: bool,
    /// An atomic changes its items (`a` in the header): every item is
    /// an `atomic<i32>` or `atomic<u32>`, read and set as one.
    pub(crate) atomic: bool,
    /// Group memory of this many items, not a buffer (`group.rs`).
    pub(crate) group: Option<usize>,
}

/// The atomic whose value `v` is, as `compiler/lower` writes it: its
/// function's name here.
fn atomic_op(v: &Expr) -> Option<&'static str> {
    match &v.kind {
        K::Rt(RtOp::GpuAtomicAdd, _) => Some("add"),
        K::Rt(RtOp::GpuAtomicMin, _) => Some("min"),
        K::Rt(RtOp::GpuAtomicMax, _) => Some("max"),
        K::Rt(RtOp::GpuCompareExchange, _) => Some("cx"),
        _ => None,
    }
}

/// Word `k` of `info`, which holds four to an element.
fn info(k: usize) -> String {
    format!("info[{}u].{}", k / 4, ["x", "y", "z", "w"][k % 4])
}

/// Whether `t` is an `Int` or a `UInt64`: items only a kernel's 64-bit
/// atomics change (spec 15.8).
pub(crate) fn wide(t: Type) -> bool {
    matches!(t, Type::I64 | Type::U64)
}

impl List {
    /// The 32-bit words of each item in its buffer: two for an `Int`.
    fn buffer_words(&self) -> usize {
        if wide(self.item) { 2 } else { self.words.len() }
    }
}

/// List `k`'s length in items: `info` has its words.
fn length(l: &List, k: usize) -> String {
    if let Some(n) = l.group {
        return format!("{n}u");
    }
    match l.buffer_words() {
        1 => info(1 + k),
        n => format!("({} / {n}u)", info(1 + k)),
    }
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
    crate::wide::in_run(|| write_run_kernel(program, fid))
}

/// `run_kernel`'s text, with 64-bit values allowed (`wide.rs`).
fn write_run_kernel(program: &Program, fid: FuncId) -> Option<String> {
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
        if let (true, Type::Ref(id)) = (crate::render::is_named(program, t, "Texture"), t) {
            w.texture = Some(id);
            w.stored.insert(p, w.stored.len());
        }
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
                    // A list of `Int`s or `UInt64`s only atomics change
                    // (spec 15.8).
                    atomic: wide(item),
                    group: None,
                });
            }
            None => values.push((p, t)),
        }
    }
    // A list an atomic changes is bound as atomics.
    walk::any_in_block(&f.body, &mut |e| {
        if let K::Rt(RtOp::ListSet, args) = &e.kind
            && let [base, _, v] = &args[..]
            && atomic_op(v).is_some()
            && let K::Local(l) | K::Move(l) = base.kind
            && let Some(&k) = lists.get(&l)
        {
            w.lists[k].atomic = true;
        }
        false
    });
    // A kernel run in groups takes its `Group` first of its values.
    let grouped = values
        .first()
        .is_some_and(|(_, t)| crate::group::is_group(program, *t));
    w.group = grouped;
    let name = w.kernel_function(fid, lists)?;
    // 64-bit values need the GPU's 64-bit atomics, and helpers (15.8).
    let wide_helpers = crate::wide::used(&w).then(|| crate::wide::helpers(&mut w));
    let buffers = w.lists.iter().filter(|l| l.group.is_none()).count();
    // The values after the lists' lengths in `info`.
    let mut at = 1 + buffers;
    let mut args = vec!["bitcast<i32>(i)".to_string()];
    let mut textures = Vec::new();
    for (_, t) in values {
        let arg = match wgsl_type(t) {
            _ if grouped && args.len() == 1 => crate::group::group_value(&mut w, t)?,
            // A texture's number, which the runtime binds it by.
            None if crate::render::is_named(program, t, "Texture") => {
                textures.push(at - 1 - buffers);
                at += 1;
                continue;
            }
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
    let kinds: Vec<String> = (w.lists.iter().filter(|l| l.group.is_none()))
        .map(|l| {
            let kind = match (l.atomic, l.written) {
                (true, _) => "a",
                (false, true) => "w",
                (false, false) => "r",
            };
            format!("{kind}{}", l.buffer_words())
        })
        .collect();
    let mut text = format!(
        "// work {}\n// kernel {}\n",
        crate::cost::work(program, fid),
        kinds.join(" ")
    );
    if grouped {
        text.push_str("// group\n");
    }
    if !textures.is_empty() {
        let places: Vec<String> = textures.iter().map(usize::to_string).collect();
        text.push_str(&format!("// textures {}\n", places.join(" ")));
    }
    if !w.open_loop {
        text.push_str(LOOPS_END);
        text.push('\n');
    }
    if wide_helpers.is_some() {
        text.push_str(crate::wide::NEEDS);
        text.push('\n');
    }
    if w.subgroups {
        text.push_str(crate::subgroup::NEEDS);
        text.push('\n');
    }
    for (code, message) in w.panics.iter().enumerate() {
        let message = message.replace('\n', " ");
        text.push_str(&format!("// stop {}: {message}\n", 100 + code));
    }
    let n = buffers;
    for (k, l) in w.lists.iter().enumerate() {
        if let Some(memory) = crate::group::memory(l, k) {
            text.push_str(&memory);
            continue;
        }
        let (access, word) = match l.atomic {
            true => ("read_write", format!("atomic<{}>", wgsl_type(l.item)?)),
            false if l.written => ("read_write", "u32".to_string()),
            false => ("read", "u32".to_string()),
        };
        text.push_str(&format!(
            "@group(0) @binding({k}) var<storage, {access}> b{k}: array<{word}>;\n"
        ));
    }
    let elements = at.div_ceil(4).max(1);
    text.push_str(&format!(
        "@group(0) @binding({n}) var<uniform> info: array<vec4<u32>, {elements}>;\n@group(0) @binding({}) var<storage, read_write> stop: array<atomic<u32>, 5>;\n",
        n + 1
    ));
    for k in 0..textures.len() {
        text.push_str(&format!(
            "@group(0) @binding({}) var ktw{k}: {};\n",
            n + 2 + k,
            crate::texture::STORED
        ));
    }
    for k in 0..textures.len() {
        text.push_str(&crate::texture::kstore(k));
    }
    // The frame of every kernel, but its buffers.
    for line in PRELUDE.lines().filter(|l| !l.starts_with("@group")) {
        text.push_str(&line.replace("info[0] ==", "info[0].x =="));
        text.push('\n');
    }
    for k in 0..w.lists.len() {
        text.push_str(&helpers(&mut w, k)?);
    }
    if let Some(h) = &wide_helpers {
        text.push_str(h);
    }
    if w.subgroups {
        text.push_str(crate::subgroup::HELPERS);
    }
    for &id in &w.structs {
        let fields = struct_fields(program, Type::Ref(id))?;
        let typed: Vec<String> = (fields.iter().enumerate())
            .map(|(k, t)| Some(format!("f{k}: {}", wgsl_type(*t)?)))
            .collect::<Option<_>>()?;
        text.push_str(&format!("struct S{id} {{ {} }}\n", typed.join(", ")));
    }
    text.push_str(&w.out);
    if grouped {
        let call = format!("{name}({})", args.join(", "));
        text.push_str(&crate::group::group_main(&call));
        return Some(text);
    }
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
    let (len, width) = (length(l, k), l.words.len());
    let mut text = format!(
        "fn at{k}(j: i32, line: u32) -> u32 {{\n    if (j < 0 || u32(j) >= {len}) {{ halt({OUT_OF_RANGE}u, bitcast<u32>(j), {len}, line); return 0xffffffffu; }}\n    return u32(j) * {width}u;\n}}\n"
    );
    let (words, item, atomic) = (l.words.clone(), l.item, l.atomic);
    let ty = w.name_of(item)?;
    if atomic {
        text.push_str(&atomics(k, &ty));
        return Some(text);
    }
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

/// The functions of list `k`, of `ty`, whose items are atomics: read,
/// set, added to (checked as `+` is: an overflow stops the item, though
/// the GPU's add wraps), made smaller or larger, and set if they are what
/// is expected, which fails never by chance.
fn atomics(k: usize, ty: &str) -> String {
    let checked = match ty {
        "i32" => "add_i",
        "u32" => "add_u",
        // 64-bit sums (`wide.rs`).
        "i64" => "add_l",
        _ => "add_lu",
    };
    let head = |f: &str, params: &str| {
        format!(
            "fn {f}{k}(j: i32, {params}line: u32) -> {ty} {{\n    let a = at{k}(j, line);\n    if (a == 0xffffffffu) {{ return {ty}(); }}\n"
        )
    };
    let v = format!("v: {ty}, ");
    let mut text = format!("{}    return atomicLoad(&b{k}[a]);\n}}\n", head("get", ""));
    text.push_str(&format!(
        "fn set{k}(j: i32, v: {ty}, line: u32) {{\n    let a = at{k}(j, line);\n    if (a == 0xffffffffu) {{ return; }}\n    atomicStore(&b{k}[a], v);\n}}\n"
    ));
    text.push_str(&format!(
        "{}    let old = atomicAdd(&b{k}[a], v);\n    _ = {checked}(old, v, line);\n    return old;\n}}\n",
        head("add", &v)
    ));
    for (f, op) in [("min", "atomicMin"), ("max", "atomicMax")] {
        text.push_str(&format!(
            "{}    return {op}(&b{k}[a], v);\n}}\n",
            head(f, &v)
        ));
    }
    text.push_str(&format!(
        "{}    var r = atomicCompareExchangeWeak(&b{k}[a], e, n);\n    loop {{\n        if (r.exchanged || r.old_value != e) {{ break; }}\n        r = atomicCompareExchangeWeak(&b{k}[a], e, n);\n    }}\n    return r.old_value;\n}}\n",
        head("cx", &format!("e: {ty}, n: {ty}, "))
    ));
    text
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
        if let Some(done) = self.group_expr(e) {
            return Some(Some(done));
        }
        Some(match &e.kind {
            K::Index(base, key) | K::InRange(base, key) => {
                let (k, line) = (self.list_at(base)?, self.program.written(e.line));
                self.key(w, key).map(|j| format!("get{k}({j}, {line}u)"))
            }
            // `xs.len()`: an `Int32` in a kernel.
            K::Convert(x, _) if e.ty == Type::I32 => match &x.kind {
                K::Rt(RtOp::ListLen, args) => {
                    let k = self.list_at(args.first()?)?;
                    Some(format!("i32({})", length(&w.lists[k], k)))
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
        if let Some(done) = self.group_stmt(w, s) {
            return Some(done);
        }
        Some(match s {
            Stmt::Let(l, v) if self.list_value(v) => self.set_list(w, *l, v),
            // Its `inout` lists and textures, held together to give back.
            Stmt::Let(l, v) if matches!(v.kind, K::Tuple(_)) && self.gives_lists(v) => {
                self.given.push(*l);
                Some(())
            }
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
                w.lists[k].written = true;
                match (atomic_op(value), &value.kind) {
                    // `old = atomic(…)`: the item's old value, as the
                    // atomic gives it (`compiler/lower/src/lower_gpu_run.rs`).
                    (Some(f), K::Rt(_, parts)) if w.lists[k].atomic => {
                        let (K::Local(old) | K::Move(old)) = parts.first()?.kind else {
                            return None;
                        };
                        let mut given = vec![j];
                        for p in &parts[1..] {
                            given.push(self.expr(w, p)?);
                        }
                        w.open_loop |= f == "cx";
                        let given = given.join(", ");
                        self.line(&format!("l{old} = {f}{k}({given}, {}u);", v.line));
                    }
                    (Some(_), _) => return None,
                    (None, _) => {
                        let x = self.expr(w, value)?;
                        self.line(&format!("set{k}({j}, {x}, {}u);", v.line));
                    }
                }
                k
            }
            _ => self.list_at(v)?,
        };
        self.lists.insert(l, k);
        Some(())
    }
}
