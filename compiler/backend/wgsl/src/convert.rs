// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Conversions in a kernel, checked as the CPU checks them, and the
//! `std.math` functions a `Float32` power or root arrives as.

use crate::expr::{Body, Writer};
use kavach_kir::{Expr, ExprKind as K, RtOp, Type};

impl<'p> Body<'p> {
    /// `x` converted to `to`, checked as the CPU checks it. A `Float32`
    /// power arrives as `Float32(Float(a) ** Float(b))` (`lower_power.rs`).
    pub(crate) fn convert(&mut self, w: &mut Writer<'p>, x: &Expr, to: Type) -> Option<String> {
        if let (Type::F32, K::Rt(op, args)) = (to, &x.kind) {
            let name = match op {
                RtOp::MathPow => "kpow",
                RtOp::MathSqrt => "sqrt",
                RtOp::MathFloor => "floor",
                RtOp::MathCeil => "ceil",
                RtOp::MathRound => "kround",
                RtOp::MathSin => "sin",
                RtOp::MathCos => "cos",
                RtOp::MathTan => "tan",
                RtOp::MathAsin => "asin",
                RtOp::MathAcos => "acos",
                RtOp::MathAtan => "atan",
                RtOp::MathAtan2 => "atan2",
                RtOp::MathExp => "exp",
                RtOp::MathLn => "log",
                RtOp::MathLog2 => "log2",
                RtOp::MathExp2 => "exp2",
                RtOp::MathSinh => "sinh",
                RtOp::MathCosh => "cosh",
                RtOp::MathTanh => "tanh",
                RtOp::MathAsinh => "asinh",
                RtOp::MathAcosh => "acosh",
                RtOp::MathAtanh => "atanh",
                RtOp::MathTrunc => "trunc",
                RtOp::MathSign => "sign",
                RtOp::MathToRadians => "radians",
                RtOp::MathToDegrees => "degrees",
                RtOp::MathFma => "fma",
                _ => return None,
            };
            // `fma`'s last operand says whether it is of `Float32`s
            // (`lower_power.rs`); in a kernel, it is.
            let args = match op {
                RtOp::MathFma => args.get(..3).unwrap_or(&args[..]),
                _ => &args[..],
            };
            let mut vals = Vec::new();
            for a in args {
                let K::Convert(inner, _) = &a.kind else {
                    return None;
                };
                if inner.ty != Type::F32 {
                    return None;
                }
                vals.push(self.expr(w, inner)?);
            }
            return Some(format!("{name}({})", vals.join(", ")));
        }
        let v = self.expr(w, x)?;
        let line = self.program.written(x.line);
        Some(match (x.ty, to) {
            (from, to) if from == to => v,
            (Type::I32 | Type::U32, Type::F32) => format!("f32({v})"),
            (Type::F32, Type::I32) => format!("f_to_i({v}, {}u)", line),
            (Type::F32, Type::U32) => format!("f_to_u({v}, {}u)", line),
            (Type::I32, Type::U32) => format!("i_to_u({v}, {}u)", line),
            (Type::U32, Type::I32) => format!("u_to_i({v}, {}u)", line),
            // Into a kernel's 64-bit values, which always fit (spec 15.8).
            (Type::I32 | Type::U32, Type::I64) => format!("i64({v})"),
            (Type::U32, Type::U64) => format!("u64({v})"),
            _ => return None,
        })
    }
}
