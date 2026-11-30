// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Constant data in the module's read-only data: text constants, and the
//! bytes of embedded files (spec 10.16), which a `Bytes` reads in place
//! (`kv_bytes_embedded`).

use crate::codegen::FnGen;
use cranelift_codegen::ir::{InstBuilder, Value, types};
use cranelift_module::{DataDescription, DataId, Module};
use kavach_kir::{Expr, ExprKind, Type};
use std::sync::Arc;

/// Puts `bytes` in the module's read-only data. A zero byte follows them,
/// so even no bytes have an address.
fn place(module: &mut dyn Module, bytes: &[u8]) -> DataId {
    let id = module
        .declare_anonymous_data(false, false)
        .expect("declare constant data");
    let mut data = DataDescription::new();
    let mut all = Vec::with_capacity(bytes.len() + 1);
    all.extend_from_slice(bytes);
    all.push(0);
    data.define(all.into_boxed_slice());
    module.define_data(id, &data).expect("define constant data");
    id
}

/// Puts `text` in the module's read-only data, followed by a zero byte.
pub(crate) fn place_text(module: &mut dyn Module, text: &str) -> DataId {
    place(module, text.as_bytes())
}

/// Puts each embedded file's bytes in the module's read-only data, with
/// how many there are.
pub(crate) fn place_blobs(module: &mut dyn Module, blobs: &[Arc<[u8]>]) -> Vec<(DataId, usize)> {
    blobs.iter().map(|b| (place(module, b), b.len())).collect()
}

impl FnGen<'_, '_> {
    /// `RtOp::BytesData`: a new `Bytes` of type `ty` over blob `index`.
    pub(crate) fn embedded_bytes(&mut self, index: &Expr, ty: Type) -> Option<Value> {
        let ExprKind::Int(i) = index.kind else {
            unreachable!("an embedded file's blob is named by a number")
        };
        let (id, len) = self.blobs[i as usize];
        let gv = self.module.declare_data_in_func(id, self.b.func);
        let ptr = self.b.ins().symbol_value(types::I64, gv);
        let len = self.int(types::I64, len as i64);
        let code = self.code(ty);
        Some(self.call_rt("kv_bytes_embedded", &[ptr, len, code])[0])
    }
}
