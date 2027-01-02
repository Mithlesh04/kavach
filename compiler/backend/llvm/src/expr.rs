// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Expressions. Each gives its value as an LLVM operand, or `None` for
//! `Unit`. A value made in branches (`if`, `and`, `or`) goes through a
//! stack slot, which LLVM turns into a register.

use crate::func::FnEmit;
use kavach_kir::{Block, Expr, ExprKind, Type};

impl FnEmit<'_> {
    pub(crate) fn block(&mut self, b: &Block) -> Option<String> {
        for s in &b.stmts {
            self.stmt(s);
        }
        b.value.as_deref().and_then(|v| self.expr(v))
    }

    /// `e`'s value; `expr` (`debug.rs`) marks its line first.
    pub(crate) fn expr_here(&mut self, e: &Expr) -> Option<String> {
        if let Some(v) = self.data_expr(e) {
            return v;
        }
        if let Some(v) = self.json_read(e) {
            return v;
        }
        if let Some(v) = self.inout_slot(e) {
            return v;
        }
        if let Some(v) = self.view_expr(e) {
            return v;
        }
        match &e.kind {
            // In two's complement at the type's width, as LLVM reads it.
            ExprKind::Int(n) => {
                let shift = 64 - e.ty.bits().max(1);
                Some((((*n as i64) << shift) >> shift).to_string())
            }
            // A float constant as its exact bits, as LLVM wants.
            // A `Float32` constant too: LLVM writes it as the double it widens to.
            ExprKind::Float(f) if e.ty == Type::F32 => {
                Some(format!("0x{:016X}", f64::from(*f as f32).to_bits()))
            }
            ExprKind::Float(f) => Some(format!("0x{:016X}", f.to_bits())),
            ExprKind::Bool(v) => Some(v.to_string()),
            ExprKind::Char(c) => Some((*c as u32).to_string()),
            ExprKind::Local(l) => {
                let v = self.load_local(*l)?;
                if e.ty.is_ref() {
                    self.retain(&v);
                }
                Some(v)
            }
            // The last read: hand the value over and empty the variable.
            ExprKind::Move(l) => {
                let v = self.load_local(*l)?;
                if e.ty.is_ref() && self.borrowed[*l as usize] {
                    // It holds no reference of its own: the value given out
                    // is a new one.
                    self.retain(&v);
                } else if e.ty.is_ref() {
                    self.empty_local(*l);
                }
                Some(v)
            }
            ExprKind::Assign(l, value) => {
                self.assign(*l, value);
                None
            }
            ExprKind::Str(text) => Some(self.new_text(text, e.ty)),
            ExprKind::Format(parts) => Some(self.format(parts, e.ty)),
            ExprKind::Binary(op, l, r) if l.ty.is_ref() => {
                if let Some((text, constant, yes)) = kavach_kir::against_text(*op, l, r) {
                    return self.same_as_text(text, constant, yes);
                }
                let (a, b) = (self.expr(l)?, self.expr(r)?);
                Some(self.ref_binary(*op, l.ty, &a, &b))
            }
            ExprKind::Rt(kavach_kir::RtOp::BoardBuffer, args) => Some(self.board_buffer(&args[0])),
            ExprKind::Rt(kavach_kir::RtOp::BoardLiteral, args) => {
                Some(self.board_literal(&args[0]))
            }
            ExprKind::Rt(kavach_kir::RtOp::BoardPrint, args) => {
                self.board_print(&args[0]);
                None
            }
            ExprKind::Rt(op, args) if format!("{op:?}").starts_with("Board") => {
                self.board_call(*op, args, e.ty)
            }
            ExprKind::Rt(kavach_kir::RtOp::PanicText, args) if self.m.board.is_some() => {
                self.board_panic(&args[0], e.line);
                None
            }
            ExprKind::Rt(kavach_kir::RtOp::StrLen, args) => self.str_len(&args[0]),
            ExprKind::Rt(kavach_kir::RtOp::StrSplit, args) if crate::text::written(&args[1]) => {
                self.split_by_text(e, args)
            }
            ExprKind::Rt(kavach_kir::RtOp::BytesLen, args) => self.bytes_len(&args[0]),
            ExprKind::Rt(kavach_kir::RtOp::BytesData, args) => self.embedded_bytes(&args[0], e.ty),
            ExprKind::Rt(kavach_kir::RtOp::BytesAt, args) => {
                self.bytes_at(&args[0], &args[1], e.line)
            }
            // An item of a list of text, as a text object.
            ExprKind::Index(x, i) if self.text_list(x.ty) => {
                let (list, owned) = self.borrow(x, kavach_kir::walk::keeps_base(x, i))?;
                let (ptr, len) = self.view(x, &list, owned);
                let index = self.expr(i)?;
                self.check_index(&index, &len, e.line);
                let item = self.text_item(&ptr, &index, e.ty);
                if owned {
                    self.release(&list);
                }
                Some(item)
            }
            ExprKind::Rt(kavach_kir::RtOp::ListPush, args) if self.text_list(e.ty) => {
                let list = self.slot_of(&args[0]);
                let text = self.holding(&list, |g| g.pushed_text(&args[1]));
                Some(self.text_push(&list, text, e.ty, e.line))
            }
            // A flat list's items are stored by the runtime, field by field;
            // so are a list of text's.
            ExprKind::List(items) if self.flat_width(e.ty) > 0 || self.text_list(e.ty) => {
                let n = items.len().to_string();
                let args = [("i64", Self::code(e.ty)), ("i64", n)];
                let list = self.call_rt("kv_list", "i64", &args, false);
                for (i, item) in items.iter().enumerate() {
                    let slot = self.slot_holding(&list, item);
                    let args = [("i64", list.clone()), ("i64", i.to_string()), ("i64", slot)];
                    self.call_rt("kv_init", "void", &args, false);
                }
                Some(list)
            }
            ExprKind::Record { fields, .. } | ExprKind::Tuple(fields) => {
                let slots = self.operands(fields);
                Some(self.new_fixed(e.ty, &slots))
            }
            ExprKind::GetField(x, f) => self.get_field(x, *f, e.ty),
            // Element `n` of a tuple.
            ExprKind::Index(x, i) if self.fixed(x.ty) => {
                let ExprKind::Int(n) = i.kind else {
                    unreachable!("a constant index")
                };
                self.get_field(x, n as u32, e.ty)
            }
            // An item of a flat list, used whole: boxed.
            ExprKind::Index(x, i) if self.flat_width(x.ty) > 0 => {
                let (list, owned) = self.borrow(x, kavach_kir::walk::keeps_base(x, i))?;
                let (ptr, len) = self.view(x, &list, owned);
                let index = self.expr(i)?;
                if owned || !self.known_in_range(x, i) {
                    self.check_index(&index, &len, e.line);
                }
                let width = self.flat_width(x.ty);
                let view = self.item_view(&list, &ptr, &index, x.ty);
                let item = self.flat_box(&view, e.ty, width);
                if owned {
                    self.release(&list);
                }
                Some(item)
            }
            ExprKind::SetField(x, i, value) => {
                let obj = self.expr(x)?;
                let slot = self.slot_holding(&obj, value);
                let args = [("i64", obj), ("i64", i.to_string()), ("i64", slot)];
                Some(self.call_rt("kv_set", "i64", &args, false))
            }
            ExprKind::List(items) => {
                let n = items.len().to_string();
                let list = self.call_rt(
                    "kv_list",
                    "i64",
                    &[("i64", Self::code(e.ty)), ("i64", n)],
                    false,
                );
                let packed = self.item_bytes_of(e.ty) > 0;
                for (i, item) in items.iter().enumerate() {
                    let slot = self.slot_holding(&list, item);
                    if packed {
                        // The runtime packs the items (0030, 0045).
                        let args = [("i64", list.clone()), ("i64", i.to_string()), ("i64", slot)];
                        self.call_rt("kv_init", "void", &args, false);
                        continue;
                    }
                    let buffer = self.load_at(&list, kavach_runtime_native::heap::PTR);
                    self.store_item_at(&slot, &buffer, 8 * i as i32);
                }
                Some(list)
            }
            ExprKind::Index(x, i) | ExprKind::InRange(x, i) => {
                let (list, owned) = self.borrow(x, kavach_kir::walk::keeps_base(x, i))?;
                let view = self.view(x, &list, owned);
                let index = self.expr(i)?;
                let checked =
                    matches!(e.kind, ExprKind::Index(..)) && (owned || !self.known_in_range(x, i));
                let item = self.item(view, &index, e.ty, e.line, checked);
                if e.ty.is_ref() {
                    self.retain(&item);
                }
                if owned {
                    self.release(&list);
                }
                Some(item)
            }
            ExprKind::Rt(kavach_kir::RtOp::ListPrefetch, args) => {
                self.prefetch(&args[0], &args[1]);
                None
            }
            // Whether a `checked_*` result fits (`checked_fits.rs`): one
            // instruction and its overflow flag.
            ExprKind::Rt(kavach_kir::RtOp::CheckedFits, args) if args[0].ty == Type::I64 => {
                let (a, b) = (self.expr(&args[0])?, self.expr(&args[1])?);
                let kind = match args[2].kind {
                    ExprKind::Int(0) => "sadd",
                    ExprKind::Int(1) => "ssub",
                    // `checked_div`: not by 0, and not `MIN / -1`.
                    ExprKind::Int(3) => {
                        let zero = self.val(format!("icmp eq i64 {b}, 0"));
                        let minus_one = self.val(format!("icmp eq i64 {b}, -1"));
                        let min = self.val(format!("icmp eq i64 {a}, {}", i64::MIN));
                        let over = self.val(format!("and i1 {minus_one}, {min}"));
                        let bad = self.val(format!("or i1 {zero}, {over}"));
                        return Some(self.val(format!("xor i1 {bad}, true")));
                    }
                    _ => "smul",
                };
                let (_, overflow) = self.with_overflow(kind, Type::I64, &a, &b);
                Some(self.val(format!("xor i1 {overflow}, true")))
            }
            // Wrapping arithmetic (`a.wrapping_add(b)`, spec 5.6): one
            // instruction, no overflow check.
            ExprKind::Rt(
                op @ (kavach_kir::RtOp::WrappingAdd
                | kavach_kir::RtOp::WrappingSub
                | kavach_kir::RtOp::WrappingMul),
                args,
            ) if e.ty == Type::I64 => {
                let (a, b) = (self.expr(&args[0])?, self.expr(&args[1])?);
                let name = match op {
                    kavach_kir::RtOp::WrappingAdd => "add",
                    kavach_kir::RtOp::WrappingSub => "sub",
                    _ => "mul",
                };
                Some(self.val(format!("{name} i64 {a}, {b}")))
            }
            ExprKind::Rt(kavach_kir::RtOp::ListLen, args) => {
                let (list, owned) = self.borrow(&args[0], true)?;
                let n = self.list_len(&list);
                if owned {
                    self.release(&list);
                }
                Some(n)
            }
            ExprKind::Map(pairs) => {
                let code = Self::code(e.ty);
                let mut map = self.call_rt("kv_map_new", "i64", &[("i64", code)], false);
                for (k, v) in pairs {
                    let (ks, vs) = self.holding(&map, |g| {
                        let ks = g.slot_of(k);
                        let vs = match k.ty.is_ref() {
                            true => g.slot_holding(&ks, v),
                            false => g.slot_of(v),
                        };
                        (ks, vs)
                    });
                    let op = kavach_kir::RtOp::MapInsert;
                    map = self.rt_op(op, &map, &ks, &vs, e.ty, e.line);
                }
                Some(map)
            }
            ExprKind::Rt(kavach_kir::RtOp::MapGetOr | kavach_kir::RtOp::MapGet, args)
                if self.reads_map_in_place(e, args) =>
            {
                self.map_read(e, args)
            }
            ExprKind::Rt(kavach_kir::RtOp::ListPush, args) if self.flat_width(e.ty) > 0 => {
                let list = self.slot_of(&args[0]);
                let width = self.flat_width(e.ty);
                let fields = self.holding(&list, |g| g.flat_fields(&args[1], width));
                Some(self.flat_push(&list, &fields, e.ty, e.line))
            }
            ExprKind::Rt(kavach_kir::RtOp::ListPush, args) => {
                let slots = self.operands(args);
                Some(self.list_push(&slots[0], &slots[1], e.ty, e.line))
            }
            ExprKind::Rt(kavach_kir::RtOp::ListSet, args) if self.plain_list(args[0].ty) => {
                let slots = self.operands(args);
                Some(self.list_set(&slots[0], &slots[1], &slots[2], e.ty, e.line))
            }
            // `math.sqrt` and friends: one exactly rounded instruction,
            // not a runtime call (the runtime's Rust calls round the
            // same way, so results don't change).
            ExprKind::Rt(
                op @ (kavach_kir::RtOp::MathSqrt
                | kavach_kir::RtOp::MathFloor
                | kavach_kir::RtOp::MathCeil
                | kavach_kir::RtOp::MathRound
                | kavach_kir::RtOp::MathSin
                | kavach_kir::RtOp::MathCos
                | kavach_kir::RtOp::MathExp
                | kavach_kir::RtOp::MathLn),
                args,
            ) => {
                // `sin` to `ln` call the runtime's own code, never LLVM's
                // intrinsics, which use the machine's C library: the same
                // bits everywhere (decision 0122).
                let name = match op {
                    kavach_kir::RtOp::MathSqrt => "llvm.sqrt.f64",
                    kavach_kir::RtOp::MathFloor => "llvm.floor.f64",
                    kavach_kir::RtOp::MathCeil => "llvm.ceil.f64",
                    kavach_kir::RtOp::MathSin => "kv_math_sin",
                    kavach_kir::RtOp::MathCos => "kv_math_cos",
                    kavach_kir::RtOp::MathExp => "kv_math_exp",
                    kavach_kir::RtOp::MathLn => "kv_math_ln",
                    _ => "llvm.round.f64",
                };
                let x = self.expr(&args[0])?;
                Some(self.call_rt(name, "double", &[("double", x)], false))
            }
            // Any other built-in method: the runtime's generic entry, with
            // every operand handed over as a slot.
            // Waiting `drop`s (spec 6.1) are run at statement boundaries:
            // the runtime is called only when some value waits for one.
            ExprKind::Rt(kavach_kir::RtOp::DropRun, _) => {
                let n =
                    self.val("load atomic i64, ptr @kv_drops_waiting monotonic, align 8".into());
                let some = self.val(format!("icmp ne i64 {n}, 0"));
                let (run, done) = (self.label(), self.label());
                self.cond_br(&some, &run, &done);
                self.start(&run);
                self.rt_op(kavach_kir::RtOp::DropRun, "0", "0", "0", Type::Unit, e.line);
                self.br(&done);
                self.start(&done);
                None
            }
            ExprKind::Rt(kavach_kir::RtOp::CallAddress, args) => self.call_address(e.ty, args),
            ExprKind::Rt(kavach_kir::RtOp::CVariable, args) => Some(self.c_variable(args)),
            ExprKind::Rt(kavach_kir::RtOp::CallbackThread, args) => self.c_callback(args, e.line),
            ExprKind::Rt(kavach_kir::RtOp::CallC, args) => self.call_c(e.ty, args),
            ExprKind::Rt(op, args) if op.is_ptr_access() => self.ptr_access(*op, e.ty, args),
            ExprKind::Rt(
                op @ (kavach_kir::RtOp::ParFor
                | kavach_kir::RtOp::ParForRed
                | kavach_kir::RtOp::ParForRows),
                args,
            ) => self.par_for(*op, args),
            ExprKind::Rt(op, args) => {
                let slots = self.operands(args);
                let slot = self.rt_op_slots(*op, slots, e.ty, e.line);
                (e.ty != Type::Unit).then(|| self.unpack(&slot, e.ty))
            }
            ExprKind::Unary(op, x) => {
                let v = self.expr(x)?;
                Some(self.unary(*op, x.ty, &v, e.line))
            }
            ExprKind::Binary(op, l, r) => {
                let (a, b) = (self.expr(l)?, self.expr(r)?);
                Some(self.binary(*op, l.ty, &a, &b, e.line))
            }
            ExprKind::Fast(op, l, r) => {
                let (a, b) = (self.expr(l)?, self.expr(r)?);
                Some(self.fast(*op, l.ty, &a, &b))
            }
            ExprKind::And(l, r) | ExprKind::Or(l, r) => {
                Some(self.short_circuit(matches!(e.kind, ExprKind::And(..)), l, r))
            }
            ExprKind::Call(f, args) => self.call(*f as usize, args, e.ty, e.line),
            ExprKind::If(cond, then, otherwise) => self.if_else(cond, then, otherwise, e.ty),
            ExprKind::Fallback(fast, slow) => self.fallback(fast, slow, e.ty),
            ExprKind::Block(b) => {
                let v = self.block(b);
                if e.ty == Type::Unit {
                    None
                } else {
                    v.or_else(|| Self::zero(e.ty))
                }
            }
            ExprKind::Convert(x, checked) => {
                let v = self.expr(x)?;
                Some(self.convert(&v, x.ty, e.ty, *checked, e.line))
            }
            ExprKind::Panic(message) => {
                self.panic(message, e.line);
                Self::zero(e.ty)
            }
            _ => unreachable!("checked by `check.rs`"),
        }
    }

    /// `e` as a 64-bit slot (owned).
    pub(crate) fn slot_of(&mut self, e: &Expr) -> String {
        match self.expr(e) {
            Some(v) => self.pack(&v, e.ty),
            None => "0".into(),
        }
    }
}
