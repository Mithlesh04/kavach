// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Raw memory (`Ptr<T>`, spec 6.4) and text passed to C (10.7) in native
//! code. A `Ptr<T>` is an address (`I64`). `alloc` and `free` are C's
//! `calloc` and `free` (`runtime/native/src/rt_ptr.rs`); `p.read(i)` and
//! `p.write(i, v)` work out the address `p + i * size` here, and the
//! backends load or store there in one instruction; `p.read_volatile()`
//! and `p.write_volatile(v)` (6.5) at `p`, with volatile ones.

use crate::lower::{Lowered, Lowerer};
use kavach_ast as ast;
use kavach_checker::Ty;
use kavach_kir::RtOp;
use kavach_kir::ir::{self, Block, ExprKind as K, FastOp, Shape, Stmt, Type};

fn at(kind: K, ty: Type, line: u32) -> ir::Expr {
    ir::Expr { kind, ty, line }
}

/// A record's fields, each with its offset, as C lays them out.
pub(crate) type Fields = Option<Vec<(Type, i128)>>;

impl<'a> Lowerer<'a> {
    /// The type `Ptr<T>` points to, for the expression at `span`, with its
    /// size and, for a record, each field's type and offset.
    pub(crate) fn pointee(
        &mut self,
        ptr: Option<Ty>,
        span: ast::Span,
    ) -> Lowered<(Type, i128, Fields)> {
        let Some(Ty::Builtin("Ptr", args)) = ptr else {
            return Err(self.unsupported("this pointer", span));
        };
        let t = self.kir_type(&args[0], span)?;
        if let Some(size) = crate::lower_c_layout::size_of(t) {
            return Ok((t, size, None));
        }
        let Some(Shape::Record { .. }) = self.shapes.shape(t) else {
            return Err(self.unsupported("a `Ptr` to this type", span));
        };
        match self.c_layout(t) {
            Some((size, fields)) => Ok((t, size, Some(fields))),
            None => Err(self.unsupported("a `Ptr` to a record with this field", span)),
        }
    }

    pub(crate) fn type_at(&self, span: ast::Span) -> Option<Ty> {
        self.c.expr_types.get(&(span.start, span.end)).cloned()
    }

    /// `alloc(n)` and `free(p)`.
    pub(crate) fn ptr_builtin(
        &mut self,
        name: &str,
        arg: &'a ast::Expr,
        line: u32,
        span: ast::Span,
    ) -> Lowered<ir::Expr> {
        let value = self.expr(arg)?;
        if name == "free" {
            return Ok(at(K::Rt(RtOp::PtrFree, vec![value]), Type::Unit, line));
        }
        let (_, size, _) = self.pointee(self.type_at(span), span)?;
        let size = at(K::Int(size), Type::I64, line);
        Ok(at(
            K::Rt(RtOp::PtrAlloc, vec![value, size]),
            Type::I64,
            line,
        ))
    }

    /// `p.read(i)` and `p.write(i, v)`, or `None` when `base` isn't a
    /// pointer.
    pub(crate) fn ptr_method(
        &mut self,
        base: &'a ast::Expr,
        name: &str,
        args: &'a [ast::Arg],
        line: u32,
        span: ast::Span,
    ) -> Option<Lowered<ir::Expr>> {
        let ptr = self.type_at(base.span);
        let Some(Ty::Builtin("Ptr", pointee)) = &ptr else {
            return None;
        };
        // The address itself (spec 6.4): `cast` keeps it, `offset` moves
        // it by bytes.
        match (name, args) {
            ("cast", []) => return Some(self.expr(base)),
            ("offset", [n]) => return Some(self.ptr_bytes_on(base, &n.value, line)),
            _ => {}
        }
        // A C function's address (spec 10.7).
        if let Some(Ty::Fn(params, ret, _)) = pointee.first() {
            return Some(match (name, args) {
                ("address", []) => self.expr(base).map(|e| ir::Expr { ty: Type::I64, ..e }),
                _ => self.c_call_through((params, ret), base, args, line, span),
            });
        }
        Some(self.ptr_access(ptr, base, name, args, line, span))
    }

    fn ptr_access(
        &mut self,
        ptr: Option<Ty>,
        base: &'a ast::Expr,
        name: &str,
        args: &'a [ast::Arg],
        line: u32,
        span: ast::Span,
    ) -> Lowered<ir::Expr> {
        let (t, size, fields) = self.pointee(ptr, span)?;
        if let ("text" | "text_ansi", []) = (name, args) {
            let text = self.str_type();
            let ty = self.optional_type(text);
            // UTF-16 for a `Ptr<UInt16>` (spec 6.4), the ANSI code page
            // on request (10.7).
            let op = match t {
                Type::U16 => RtOp::PtrReadText16,
                _ if name == "text_ansi" => RtOp::PtrReadTextAnsi,
                _ => RtOp::PtrReadText,
            };
            return Ok(at(K::Rt(op, vec![self.expr(base)?]), ty, line));
        }
        // `p.address()`, and the volatile reads and writes at `p` itself
        // (spec 6.5).
        match (name, args) {
            ("address", []) => {
                return Ok(ir::Expr {
                    ty: Type::I64,
                    ..self.expr(base)?
                });
            }
            ("read_volatile", []) | ("write_volatile", [_]) => {
                let addr = self.expr(base)?;
                let write = match args {
                    [v] => Some(self.expr(&v.value)?),
                    _ => None,
                };
                if let Some(fields) = fields {
                    return self.record_access_with(t, &fields, addr, write, line, true);
                }
                return Ok(match write {
                    None => at(K::Rt(RtOp::PtrReadVolatile, vec![addr]), t, line),
                    Some(v) => at(
                        K::Rt(RtOp::PtrWriteVolatile, vec![addr, v]),
                        Type::Unit,
                        line,
                    ),
                });
            }
            _ => {}
        }
        let (p, i) = match args.first() {
            Some(i) => (self.expr(base)?, self.expr(&i.value)?),
            None => return Err(self.unsupported(format!("`.{name}()`"), span)),
        };
        if name == "bytes" {
            let bytes = self.kir_type(&Ty::Prim(kavach_checker::Prim::Bytes), span)?;
            return Ok(at(K::Rt(RtOp::PtrReadBytes, vec![p, i]), bytes, line));
        }
        // No checks, as in C (spec 6.4): the address wraps like C's.
        let size = at(K::Int(size), Type::I64, line);
        let offset = at(
            K::Fast(FastOp::Mul, Box::new(i), Box::new(size)),
            Type::I64,
            line,
        );
        let addr = at(
            K::Fast(FastOp::Add, Box::new(p), Box::new(offset)),
            Type::I64,
            line,
        );
        if let Some(fields) = fields {
            let write = match (name, args) {
                ("read", [_]) => None,
                ("write", [_, v]) => Some(self.expr(&v.value)?),
                _ => return Err(self.unsupported(format!("`.{name}` of a `Ptr`"), span)),
            };
            return self.record_access(t, &fields, addr, write, line);
        }
        match (name, args) {
            ("read", [_]) => Ok(at(K::Rt(RtOp::PtrRead, vec![addr]), t, line)),
            ("write", [_, v]) => {
                let v = self.expr(&v.value)?;
                Ok(at(K::Rt(RtOp::PtrWrite, vec![addr, v]), Type::Unit, line))
            }
            _ => Err(self.unsupported(format!("`.{name}` of a `Ptr`"), span)),
        }
    }

    /// `read` and `write` of the record of type `t` at `addr`, field by
    /// field; a record read is checked against its invariants (spec 6.4).
    /// `write` is the record to store; `None` reads one.
    pub(crate) fn record_access(
        &mut self,
        t: Type,
        fields: &[(Type, i128)],
        addr: ir::Expr,
        write: Option<ir::Expr>,
        line: u32,
    ) -> Lowered<ir::Expr> {
        self.record_access_with(t, fields, addr, write, line, false)
    }

    /// `record_access`, each field with a volatile load or store when
    /// `volatile` (spec 6.5).
    fn record_access_with(
        &mut self,
        t: Type,
        fields: &[(Type, i128)],
        addr: ir::Expr,
        write: Option<ir::Expr>,
        line: u32,
        volatile: bool,
    ) -> Lowered<ir::Expr> {
        let (read, store) = if volatile {
            (RtOp::PtrReadVolatile, RtOp::PtrWriteVolatile)
        } else {
            (RtOp::PtrRead, RtOp::PtrWrite)
        };
        let a = self.new_local(Type::I64);
        let mut stmts = vec![Stmt::Let(a, addr)];
        let field_at = |l: &Self, offset: i128| -> ir::Expr {
            let offset = Box::new(at(K::Int(offset), Type::I64, line));
            let base = Box::new(l.local_expr(a, line));
            at(K::Fast(FastOp::Add, base, offset), Type::I64, line)
        };
        match write {
            None => {
                let mut values = Vec::new();
                for (ft, offset) in fields {
                    let place = field_at(self, *offset);
                    values.push(match self.c_layout(*ft) {
                        // A record or C union inside, read where it is.
                        Some((_, inner)) => {
                            self.record_access_with(*ft, &inner, place, None, line, volatile)?
                        }
                        None => at(K::Rt(read, vec![place]), *ft, line),
                    });
                }
                let record = at(
                    K::Record {
                        variant: 0,
                        fields: values,
                    },
                    t,
                    line,
                );
                let value = Some(Box::new(self.with_invariants(record)?));
                Ok(at(K::Block(Block { stmts, value }), t, line))
            }
            Some(v) => {
                let r = self.new_local(t);
                stmts.push(Stmt::Let(r, v));
                for (k, (ft, offset)) in fields.iter().enumerate() {
                    let base = Box::new(self.local_expr(r, line));
                    let field = at(K::GetField(base, k as u32), *ft, line);
                    let place = field_at(self, *offset);
                    let write = match self.c_layout(*ft) {
                        Some((_, inner)) => self.record_access_with(
                            *ft,
                            &inner,
                            place,
                            Some(field),
                            line,
                            volatile,
                        )?,
                        None => at(K::Rt(store, vec![place, field]), Type::Unit, line),
                    };
                    stmts.push(Stmt::Expr(write));
                }
                Ok(at(K::Block(Block { stmts, value: None }), Type::Unit, line))
            }
        }
    }
}
