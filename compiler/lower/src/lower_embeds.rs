// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Embedded files in native code (spec 10.16): the compiler read each
//! file. Text is a text constant; bytes are a blob of the program's
//! read-only data (`Program::blobs`), each file's once, made into a new
//! `Bytes` where the call runs (`RtOp::BytesData`); a folder is a map of
//! its files.

use crate::lower::Lowerer;
use kavach_driver::Embedded;
use kavach_kir::RtOp;
use kavach_kir::ir::{self, ExprKind as K, Shape, Type};
use std::sync::Arc;

impl Lowerer<'_> {
    /// The value of an embedded file's call, of type `ty`.
    pub(crate) fn embedded(&mut self, data: &Embedded, ty: Type, line: u32) -> ir::Expr {
        let at = |kind, ty| ir::Expr { kind, ty, line };
        match data {
            Embedded::Text(text) => at(K::Str(text.to_string()), ty),
            Embedded::Bytes(bytes) => self.blob(bytes, ty, line),
            Embedded::Dir(files) => {
                let (key, value) = match self.shapes.shape(ty) {
                    Some(Shape::Map(k, v)) => (*k, *v),
                    _ => (self.str_type(), self.shapes.intern(Shape::Bytes)),
                };
                let entries = (files.iter())
                    .map(|(name, bytes)| {
                        (at(K::Str(name.clone()), key), self.blob(bytes, value, line))
                    })
                    .collect();
                at(K::Map(entries), ty)
            }
        }
    }

    /// A new `Bytes` of type `ty` from `bytes`, placed in the program's
    /// data once however many calls read the same file.
    fn blob(&mut self, bytes: &Arc<[u8]>, ty: Type, line: u32) -> ir::Expr {
        let i = match self.blobs.iter().position(|b| Arc::ptr_eq(b, bytes)) {
            Some(i) => i,
            None => {
                self.blobs.push(bytes.clone());
                self.blobs.len() - 1
            }
        };
        let index = ir::Expr {
            kind: K::Int(i as i128),
            ty: Type::I64,
            line,
        };
        ir::Expr {
            kind: K::Rt(RtOp::BytesData, vec![index]),
            ty,
            line,
        }
    }
}
