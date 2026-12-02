// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Records and C unions laid out as C lays out a `struct` and a `union`
//! (spec 6.4, 10.7). A record may hold records and unions, laid out
//! inside it. A union is a record of its fields, all at offset 0: each
//! field holds the union's bytes read as its type, so a union read from
//! memory reads every field, and one written writes every field, which
//! agree. `Name(field: value)` writes that field into zeroed C memory
//! and reads the union back from it.

use crate::lower::{Lowered, Lowerer};
use kavach_kir::RtOp;
use kavach_kir::ir::{self, Block, ExprKind as K, Shape, Stmt, Type};

/// A record's size, its alignment, and each field's type and offset.
type Laid = (i128, i128, Vec<(Type, i128)>);

fn at(kind: K, ty: Type, line: u32) -> ir::Expr {
    ir::Expr { kind, ty, line }
}

/// The bytes a value of `t` takes in memory, as C has it.
pub(crate) fn size_of(t: Type) -> Option<i128> {
    Some(match t {
        Type::I8 | Type::U8 | Type::Bool => 1,
        Type::I16 | Type::U16 => 2,
        Type::I32 | Type::U32 => 4,
        Type::I64 | Type::U64 | Type::F64 => 8,
        Type::F32 => 4,
        _ => return None,
    })
}

impl Lowerer<'_> {
    /// Record or C union `t` laid out as C lays it out (spec 6.4): its
    /// size and each field's type and offset. `None` when `t` isn't a
    /// record of C's types.
    pub(crate) fn c_layout(&self, t: Type) -> Option<(i128, Vec<(Type, i128)>)> {
        self.c_layout_in(t, 0)
            .map(|(size, _, fields)| (size, fields))
    }

    /// `c_layout`, `depth` records deep, with the alignment too: each
    /// field at the next multiple of its alignment (a union's all at 0),
    /// the whole a multiple of the largest.
    fn c_layout_in(&self, t: Type, depth: u32) -> Option<Laid> {
        let Some(Shape::Record { fields, .. }) = self.shapes.shape(t) else {
            return None;
        };
        let union = matches!(t, Type::Ref(id) if self.c_unions.contains(&id));
        let (mut end, mut align, mut out) = (0, 1, Vec::new());
        for f in fields {
            let (size, a) = match size_of(f.ty) {
                Some(size) => (size, size),
                None if depth < 16 => {
                    let (size, a, _) = self.c_layout_in(f.ty, depth + 1)?;
                    (size, a)
                }
                None => return None,
            };
            let offset = if union { 0 } else { (end + a - 1) / a * a };
            out.push((f.ty, offset));
            end = end.max(offset + size);
            align = align.max(a);
        }
        Some(((end + align - 1) / align * align, align, out))
    }

    /// The numbers, `Bool`s and `Ptr`s of C record `t`, each with its
    /// offset from its start, through the records and unions inside: what
    /// C's rules for passing it by value look at.
    pub(crate) fn c_scalars(&self, t: Type) -> Vec<(Type, i128)> {
        let mut out = Vec::new();
        for (ft, offset) in self.c_layout(t).map(|(_, f)| f).unwrap_or_default() {
            match self.c_layout(ft) {
                Some(_) => out.extend(self.c_scalars(ft).into_iter().map(|(t, o)| (t, o + offset))),
                None => out.push((ft, offset)),
            }
        }
        out
    }

    /// `Name(field: value)` for C union `ty` (spec 10.7): `value`, field
    /// `index` of it, written into zeroed C memory, and the union read
    /// back from it.
    pub(crate) fn c_union_value(
        &mut self,
        ty: Type,
        index: usize,
        value: ir::Expr,
        line: u32,
    ) -> Lowered<ir::Expr> {
        let (size, fields) = self.c_layout(ty).expect("a C union is laid out");
        let ft = fields[index].0;
        let mem = self.new_local(Type::I64);
        let count = at(K::Int(1), Type::I64, line);
        let bytes = at(K::Int(size), Type::I64, line);
        let alloc = at(K::Rt(RtOp::PtrAlloc, vec![count, bytes]), Type::I64, line);
        let mut stmts = vec![Stmt::Let(mem, alloc)];
        let place = self.local_expr(mem, line);
        stmts.push(Stmt::Expr(match self.c_layout(ft) {
            Some((_, inner)) => self.record_access(ft, &inner, place, Some(value), line)?,
            None => at(K::Rt(RtOp::PtrWrite, vec![place, value]), Type::Unit, line),
        }));
        let got = self.new_local(ty);
        let place = self.local_expr(mem, line);
        stmts.push(Stmt::Let(
            got,
            self.record_access(ty, &fields, place, None, line)?,
        ));
        let free = K::Rt(RtOp::PtrFree, vec![self.local_expr(mem, line)]);
        stmts.push(Stmt::Expr(at(free, Type::Unit, line)));
        let value = Some(Box::new(self.local_expr(got, line)));
        Ok(at(K::Block(Block { stmts, value }), ty, line))
    }
}
