// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `b.read<T>(at, big_endian)`, `b.write<T>(at, n, big_endian)`,
//! `Bytes.of<T>(n, big_endian)` and `Bytes.of_list<T>(xs, big_endian)`
//! (spec 2.13), each an op of the bytes entry
//! (`runtime/native/src/rt_bytes.rs`). `read`'s result type names `T`;
//! `of` and `of_list` pass the size of `T`.

use crate::lower::{Lowered, Lowerer};
use kavach_ast as ast;
use kavach_kir::RtOp;
use kavach_kir::ir::{self, ExprKind as K, Shape, Type};

impl<'a> Lowerer<'a> {
    /// `b.read<T>(at, big_endian: false)`: the bytes, `at` and the flag.
    pub(crate) fn bytes_read(
        &mut self,
        receiver: ir::Expr,
        args: &'a [ast::Arg],
        ty: Type,
        line: u32,
    ) -> Lowered<ir::Expr> {
        let [at, big] = self.number_args(args, "at", line)?;
        Ok(self.at(K::Rt(RtOp::BytesRead, vec![receiver, at, big]), ty, line))
    }

    /// `b.write<T>(at, n, big_endian: false)`: the bytes, `at`, and `n`'s
    /// bytes as `Bytes.of` gives them. The changed bytes come back, and
    /// the caller stores them in `b` (`lower_stmt.rs`).
    pub(crate) fn bytes_write(
        &mut self,
        receiver: ir::Expr,
        args: &'a [ast::Arg],
        line: u32,
    ) -> Lowered<ir::Expr> {
        let [at, n, big] = self.given(args, ["at", "n", "big_endian"]);
        let at = match at {
            Some(e) => self.expr(e)?,
            None => self.at(K::Int(0), Type::I64, line),
        };
        let [n, big] = self.number_values([n, big], line)?;
        let ty = receiver.ty;
        let size = self.at(K::Int(size_of(n.ty)), Type::I64, line);
        let piece = self.at(K::Rt(RtOp::BytesOfNumber, vec![n, big, size]), ty, line);
        Ok(self.at(K::Rt(RtOp::BytesWrite, vec![receiver, at, piece]), ty, line))
    }

    /// `Bytes.of<T>(n, big_endian: false)`: `n`, the flag and the size.
    pub(crate) fn bytes_of(
        &mut self,
        args: &'a [ast::Arg],
        ty: Type,
        line: u32,
    ) -> Lowered<ir::Expr> {
        let [n, big] = self.number_args(args, "n", line)?;
        let size = self.at(K::Int(size_of(n.ty)), Type::I64, line);
        Ok(self.at(K::Rt(RtOp::BytesOfNumber, vec![n, big, size]), ty, line))
    }

    /// `Bytes.of_list<T>(xs, big_endian: false)`: `xs`, the flag and the
    /// size of `T`.
    pub(crate) fn bytes_of_list(
        &mut self,
        args: &'a [ast::Arg],
        ty: Type,
        line: u32,
    ) -> Lowered<ir::Expr> {
        let [xs, big] = self.number_args(args, "xs", line)?;
        let item = match self.shapes.shape(xs.ty) {
            Some(Shape::List(t)) => *t,
            _ => Type::I64,
        };
        let size = self.at(K::Int(size_of(item)), Type::I64, line);
        Ok(self.at(K::Rt(RtOp::BytesOfList, vec![xs, big, size]), ty, line))
    }

    /// The two arguments, `first` and `big_endian` (`false` when not
    /// given), by name or in order.
    fn number_args(
        &mut self,
        args: &'a [ast::Arg],
        first: &str,
        line: u32,
    ) -> Lowered<[ir::Expr; 2]> {
        let given = self.given(args, [first, "big_endian"]);
        self.number_values(given, line)
    }

    /// The arguments for `params`, by name or in order.
    fn given<const N: usize>(
        &self,
        args: &'a [ast::Arg],
        params: [&str; N],
    ) -> [Option<&'a ast::Expr>; N] {
        let mut given: [Option<&'a ast::Expr>; N] = [None; N];
        for (i, a) in args.iter().enumerate() {
            let at = match &a.name {
                Some(n) => params.iter().position(|p| *p == n.name),
                None => Some(i),
            };
            if let Some(slot) = at.and_then(|p| given.get_mut(p)) {
                *slot = Some(&a.value);
            }
        }
        given
    }

    /// A number (`0` when not given) and the `big_endian` flag (`false`).
    fn number_values(
        &mut self,
        given: [Option<&'a ast::Expr>; 2],
        line: u32,
    ) -> Lowered<[ir::Expr; 2]> {
        let value = match given[0] {
            Some(e) => self.expr(e)?,
            None => self.at(K::Int(0), Type::I64, line),
        };
        let big = match given[1] {
            Some(e) => self.expr(e)?,
            None => self.at(K::Bool(false), Type::Bool, line),
        };
        Ok([value, big])
    }
}

/// How many bytes a number of type `t` takes.
fn size_of(t: Type) -> i128 {
    match t {
        Type::I8 | Type::U8 => 1,
        Type::I16 | Type::U16 => 2,
        Type::I32 | Type::U32 | Type::F32 => 4,
        _ => 8,
    }
}
