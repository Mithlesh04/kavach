// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `Bytes` (spec 2.13): raw data, one byte per byte.

use crate::interp::Interp;
use crate::value::{Eval, Value};
use kavach_ast::Span;
use kavach_checker::Prim;
use kavach_kir::RtOp;
use std::rc::Rc;

fn byte<'a>(b: u8) -> Value<'a> {
    Value::Int(b as i128, Prim::UInt8)
}

/// How `Bytes` prints: its bytes in hexadecimal, `Bytes(6869)`.
pub(crate) fn show(b: &[u8]) -> String {
    let hex: String = b.iter().map(|x| format!("{x:02x}")).collect();
    format!("Bytes({hex})")
}

/// The panic for byte `i` of `n` bytes.
pub(crate) fn out_of_range(i: i128, n: usize) -> String {
    kavach_runtime_core::bytes_index_panic(i, n)
}

impl<'a> Interp<'a> {
    /// `Bytes(list)`: bytes from a list of `UInt8`.
    pub(crate) fn bytes_of(&mut self, list: Value<'a>) -> Value<'a> {
        let items = match list {
            Value::List(items) => items,
            _ => Rc::default(),
        };
        let b: Vec<u8> = items
            .iter()
            .map(|v| match v {
                Value::Int(n, _) => *n as u8,
                _ => 0,
            })
            .collect();
        Value::Bytes(b.into())
    }

    /// `b[i]`.
    pub(crate) fn byte_at(&self, b: &[u8], i: i128, span: Span) -> Eval<'a> {
        match usize::try_from(i).ok().and_then(|i| b.get(i)) {
            Some(x) => Ok(byte(*x)),
            None => Err(self.panic(out_of_range(i, b.len()), span)),
        }
    }

    /// `b.as_list<T>()` (spec 2.13): little-endian numbers, or `none`
    /// when `b` isn't a whole number of them.
    pub(crate) fn bytes_as_list(
        &mut self,
        b: &[u8],
        item: &kavach_ast::TypeExpr,
        span: Span,
    ) -> Eval<'a> {
        let prim = self.fixed_number(item, span)?;
        let size = size_of(prim);
        if !b.len().is_multiple_of(size) {
            return Ok(Value::None);
        }
        let read = |c: &[u8]| number(prim, word(c, false));
        Ok(Value::List(Rc::new(
            b.chunks_exact(size).map(read).collect(),
        )))
    }

    /// `b.read<T>(at, big_endian: false)` (spec 2.13): the number whose
    /// bytes start at `at`, or `none` when they don't all fit.
    pub(crate) fn bytes_read(
        &mut self,
        b: &[u8],
        item: &kavach_ast::TypeExpr,
        args: &crate::calls::Args<'a>,
        span: Span,
    ) -> Eval<'a> {
        let prim = self.fixed_number(item, span)?;
        let at = match args.first() {
            Some((_, Value::Int(n, _))) => usize::try_from(*n).ok(),
            _ => None,
        };
        let size = size_of(prim);
        Ok(match at.and_then(|at| b.get(at..at.checked_add(size)?)) {
            Some(c) => number(prim, word(c, big_endian(args))),
            None => Value::None,
        })
    }

    /// `b.write<T>(at, n, big_endian: false)` (spec 2.13): `b` with `n`'s
    /// bytes over its own from `at` on, changed in place when nothing else
    /// holds it; a panic when they don't all fit.
    pub(crate) fn bytes_write(
        &mut self,
        mut b: Rc<Vec<u8>>,
        item: &kavach_ast::TypeExpr,
        args: &crate::calls::Args<'a>,
        span: Span,
    ) -> Eval<'a> {
        let prim = self.fixed_number(item, span)?;
        let given = |name: &str, i: usize| {
            let by_name = args.iter().find(|(n, _)| *n == Some(name));
            by_name
                .or_else(|| args.get(i).filter(|(n, _)| n.is_none()))
                .map(|(_, v)| v)
        };
        let at = match given("at", 0) {
            Some(Value::Int(n, _)) => *n,
            _ => 0,
        };
        let big = matches!(given("big_endian", 2), Some(Value::Bool(true)));
        let mut piece = Vec::new();
        if let Some(v) = given("n", 1) {
            push_number(&mut piece, prim, v, big);
        }
        let end = usize::try_from(at)
            .ok()
            .and_then(|a| a.checked_add(piece.len()));
        match end.filter(|e| *e <= b.len()) {
            Some(end) => Rc::make_mut(&mut b)[end - piece.len()..end].copy_from_slice(&piece),
            None => {
                let message = kavach_runtime_core::bytes_write_panic(at, piece.len(), b.len());
                return Err(self.panic(message, span));
            }
        }
        Ok(Value::Bytes(b))
    }

    /// `Bytes.of<T>(n, big_endian: false)` (spec 2.13): the bytes of `n`.
    pub(crate) fn bytes_of_number(
        &mut self,
        item: &kavach_ast::TypeExpr,
        args: &crate::calls::Args<'a>,
        span: Span,
    ) -> Eval<'a> {
        let prim = self.fixed_number(item, span)?;
        let mut out = Vec::new();
        if let Some((_, v)) = args.first() {
            push_number(&mut out, prim, v, big_endian(args));
        }
        Ok(Value::Bytes(out.into()))
    }

    /// `Bytes.of_list<T>(xs, big_endian: false)` (spec 2.13): each
    /// number's bytes, as `Bytes.of` gives them, in order.
    pub(crate) fn bytes_of_list(
        &mut self,
        item: &kavach_ast::TypeExpr,
        args: &crate::calls::Args<'a>,
        span: Span,
    ) -> Eval<'a> {
        let prim = self.fixed_number(item, span)?;
        let big = big_endian(args);
        let mut out = Vec::new();
        if let Some((_, Value::List(items))) = args.first() {
            out.reserve(items.len() * size_of(prim));
            for v in items.iter() {
                push_number(&mut out, prim, v, big);
            }
        }
        Ok(Value::Bytes(out.into()))
    }

    /// The number type a `Bytes` method's type argument names.
    fn fixed_number(
        &self,
        item: &kavach_ast::TypeExpr,
        span: Span,
    ) -> Result<Prim, crate::value::Flow<'a>> {
        match self.ty_of(item) {
            Some(kavach_checker::Ty::Prim(p)) => Ok(p),
            _ => Err(self.panic("`Bytes` reads numbers", span)),
        }
    }

    /// `b.is_empty()` (spec 2.13); the other methods of `Bytes` are in
    /// the catalog (`bytes_op`).
    pub(crate) fn bytes_method(
        &mut self,
        b: &Rc<Vec<u8>>,
        name: &str,
        _args: &[Value<'a>],
        span: Span,
    ) -> Eval<'a> {
        match name {
            "is_empty" => Ok(Value::Bool(b.is_empty())),
            _ => Err(self.panic(format!("`Bytes` has no method `{name}`"), span)),
        }
    }

    /// A method of `Bytes` the catalog gives op `op` (spec 2.13).
    pub(crate) fn bytes_op(
        &mut self,
        op: RtOp,
        b: &Rc<Vec<u8>>,
        name: &str,
        args: &[Value<'a>],
        span: Span,
    ) -> Eval<'a> {
        let int = |i: usize| match args.get(i) {
            Some(Value::Int(n, _)) => *n,
            _ => 0,
        };
        Ok(match op {
            RtOp::BytesLen => Value::Int(b.len() as i128, Prim::Int),
            RtOp::BytesGet => match usize::try_from(int(0)).ok().and_then(|i| b.get(i)) {
                Some(x) => byte(*x),
                None => Value::None,
            },
            // `b.text(start, end)`: a range, clamped as a slice is (2.13).
            RtOp::BytesText => {
                let clamp = |n: i128| n.clamp(0, b.len() as i128) as usize;
                let start = clamp(int(0));
                let end = match args.len() {
                    0 | 1 => b.len(),
                    _ => clamp(int(1)),
                };
                match std::str::from_utf8(&b[start..end.max(start)]) {
                    Ok(s) => self.str_value(s),
                    Err(_) => Value::None,
                }
            }
            RtOp::BytesToList => Value::List(Rc::new(b.iter().map(|x| byte(*x)).collect())),
            RtOp::BytesCrc32c => {
                Value::Int(kavach_runtime_core::files::crc32c(b) as i128, Prim::Int)
            }
            RtOp::BytesXxhash64 => Value::Int(
                kavach_runtime_core::files::xxhash64(b) as i128,
                Prim::UInt64,
            ),
            RtOp::BytesIndexOf => {
                let part = match args.first() {
                    Some(Value::Bytes(p)) => p.clone(),
                    _ => Rc::new(Vec::new()),
                };
                match kavach_runtime_core::files::find_bytes(b, &part) {
                    Some(i) => Value::Int(i as i128, Prim::Int),
                    None => Value::None,
                }
            }
            _ => return Err(self.panic(format!("`Bytes` has no method `{name}`"), span)),
        })
    }
}

/// How many bytes a number of type `prim` takes (spec 2.13).
pub(crate) fn size_of(prim: Prim) -> usize {
    match prim {
        Prim::Int8 | Prim::UInt8 => 1,
        Prim::Int16 | Prim::UInt16 => 2,
        Prim::Int32 | Prim::UInt32 | Prim::Float32 => 4,
        _ => 8,
    }
}

/// The bytes of number `v` of type `prim` onto `out`, in either order.
fn push_number(out: &mut Vec<u8>, prim: Prim, v: &Value<'_>, big_endian: bool) {
    let bits = match v {
        Value::Int(n, _) => *n as u64,
        Value::Float32(f) => u64::from(f.to_bits()),
        Value::Float(f) if prim == Prim::Float32 => u64::from((*f as f32).to_bits()),
        Value::Float(f) => f.to_bits(),
        _ => 0,
    };
    let at = out.len();
    out.extend_from_slice(&bits.to_le_bytes()[..size_of(prim)]);
    if big_endian {
        out[at..].reverse();
    }
}

/// Bytes `c` (at most 8) as the low bytes of a word, in either order.
fn word(c: &[u8], big_endian: bool) -> u64 {
    let mut w = [0; 8];
    w[..c.len()].copy_from_slice(c);
    if big_endian {
        w[..c.len()].reverse();
    }
    u64::from_le_bytes(w)
}

/// The number of type `prim` whose bytes are the low ones of `bits`.
fn number<'a>(prim: Prim, bits: u64) -> Value<'a> {
    match prim {
        Prim::Float => Value::Float(f64::from_bits(bits)),
        Prim::Float32 => Value::Float32(f32::from_bits(bits as u32)),
        Prim::Int8 => Value::Int(i128::from(bits as u8 as i8), prim),
        Prim::Int16 => Value::Int(i128::from(bits as u16 as i16), prim),
        Prim::Int32 => Value::Int(i128::from(bits as u32 as i32), prim),
        Prim::Int => Value::Int(i128::from(bits as i64), prim),
        _ => Value::Int(i128::from(bits), prim),
    }
}

/// Whether `big_endian: true` was given, by name or second.
fn big_endian(args: &crate::calls::Args<'_>) -> bool {
    let given = |(i, (name, _)): &(usize, &(Option<&str>, Value<'_>))| match name {
        Some(n) => *n == "big_endian",
        None => *i == 1,
    };
    args.iter()
        .enumerate()
        .filter(given)
        .any(|(_, (_, v))| matches!(v, Value::Bool(true)))
}
