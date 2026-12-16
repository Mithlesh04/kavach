// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `std.compress` in the interpreter (spec 14.21), from
//! `kavach_runtime_core::compress`, as native code does.

use crate::interp::Interp;
use crate::value::{Eval, Flow, Value};
use kavach_checker::Prim;
use kavach_runtime_core::compress::{self, Fail};

impl<'a> Interp<'a> {
    /// `compress.encode_bytes(data, format, level)`,
    /// `compress.decode_bytes(data, format, most)`,
    /// `compress.deflate_piece(data, level)` or
    /// `compress.crc32(data, before)`.
    pub(crate) fn compress_call(
        &mut self,
        name: &str,
        args: &[Value<'a>],
        span: kavach_ast::Span,
    ) -> Eval<'a> {
        let int = |i: usize| match args.get(i) {
            Some(Value::Int(n, _)) => *n as i64,
            _ => 0,
        };
        let Some(Value::Bytes(data)) = args.first() else {
            return Ok(Value::Unit);
        };
        if name == "deflate_piece" {
            if !(0..=9).contains(&int(1)) {
                return Err(self.panic(compress::LEVEL_REQUIRE, span));
            }
            let out = compress::deflate_piece(data, int(1));
            return Ok(Value::Bytes(out.into()));
        }
        if name == "crc32" {
            let Ok(before) = u32::try_from(int(1)) else {
                return Err(self.panic(compress::CRC_REQUIRE, span));
            };
            let crc = compress::crc32(data, before);
            return Ok(Value::Int(crc.into(), Prim::Int));
        }
        if !(0..=4).contains(&int(1)) {
            return Err(self.panic(compress::FORMAT_REQUIRE, span));
        }
        if name == "encode_bytes" {
            let out = compress::encode(data, int(1), int(2));
            return Ok(Value::Bytes(out.to_vec().into()));
        }
        let most = int(2);
        match compress::decode(data, int(1), most.max(0) as usize) {
            Ok(out) => Ok(Value::Bytes(out.to_vec().into())),
            Err(e) => {
                let (variant, fields) = match e {
                    Fail::TooLarge => (
                        "TooLarge",
                        vec![("most", Value::Int(most as i128, Prim::Int))],
                    ),
                    Fail::Corrupt(why) => ("Corrupt", vec![("reason", self.str_value(&why))]),
                };
                Err(Flow::Fail(self.builtin_variant(
                    "CompressError",
                    variant,
                    fields,
                )))
            }
        }
    }
}
