// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The functions of `extern c library Name { … }` (spec 10.7), which the
//! parser made methods of the type `Name` (`kavach_parser::loaded`):
//! `open` loads the library and finds each function in it, keeping
//! their addresses in the record; each other method calls C through the
//! address it keeps.

use crate::lower::{Lowered, Lowerer};
use kavach_ast::{self as ast, CLoaded, ItemKind, TypeBody};
use kavach_kir::RtOp;
use kavach_kir::ir::{self, Block, ExprKind as K, Stmt, Type};

fn at(kind: K, ty: Type, line: u32) -> ir::Expr {
    ir::Expr { kind, ty, line }
}

impl<'a> Lowerer<'a> {
    /// The body of `f`, a function of a library loaded while running, of
    /// type `owner`; `params` are its locals, `self` first for a C
    /// function, each callback already the address of a function (an
    /// `I64`). A call the program writes is made where it is written
    /// (`loaded_call`), as a linked C function's is, so text, callbacks
    /// and `Shared`s go as they go to that.
    pub(crate) fn loaded_body(
        &mut self,
        f: &'a ast::FnDecl,
        loaded: CLoaded,
        owner: kavach_resolver::DefId,
        params: &[ir::Local],
        ret: Type,
    ) -> Lowered<Block> {
        let line = self.line(f.name.span);
        let CLoaded::Function(number) = loaded else {
            return self.open_body(owner, params[0], ret, line);
        };
        let address = self.loaded_address(self.local_expr(params[0], line), number, line);
        let args = (params[1..].iter())
            .map(|p| self.local_expr(*p, line))
            .collect();
        let call = self.c_address_call(address, args, Vec::new(), ret, line, f.name.span)?;
        Ok(if ret == Type::Unit {
            Block {
                stmts: vec![Stmt::Expr(call)],
                value: None,
            }
        } else {
            Block {
                stmts: Vec::new(),
                value: Some(Box::new(call)),
            }
        })
    }

    /// `lib.f(args)`, `fid` a C function of a library loaded while
    /// running (spec 10.7) and `lib` the `receiver`: a call through the
    /// address `lib` keeps, given its arguments as a linked C function is
    /// (`c_values`): callbacks, UTF-16 text and `Shared`s.
    pub(crate) fn loaded_call(
        &mut self,
        fid: ir::FuncId,
        receiver: ir::Expr,
        args: &'a [ast::Arg],
        ty: Type,
        span: ast::Span,
    ) -> Lowered<ir::Expr> {
        let (decl, line) = (self.decl_of(fid), receiver.line);
        let Some(CLoaded::Function(number)) = decl.c_loaded else {
            return Err(self.unsupported("this call", span));
        };
        let address = self.loaded_address(receiver, number, line);
        let mut held = Vec::new();
        // `self`, the library, is its first parameter.
        let values = self.c_values(&decl.params[1..], args, line, &mut held)?;
        self.c_address_call(address, values, held, ty, line, span)
    }

    /// The address of C function `number` that `lib`, a loaded library,
    /// keeps in its record.
    fn loaded_address(&mut self, lib: ir::Expr, number: usize, line: u32) -> ir::Expr {
        let addresses = at(
            K::GetField(Box::new(lib), 0),
            self.list_type(Type::I64),
            line,
        );
        let index = at(K::Int(number as i128), Type::I64, line);
        at(
            K::Index(Box::new(addresses), Box::new(index)),
            Type::I64,
            line,
        )
    }

    /// `Name.open(path)`: loads the library, then finds each function of
    /// the block in it, failing with a `LibraryError` at the first that
    /// isn't there.
    fn open_body(
        &mut self,
        owner: kavach_resolver::DefId,
        path: ir::Local,
        ret: Type,
        line: u32,
    ) -> Lowered<Block> {
        let names = self.loaded_names(owner);
        let mut stmts = Vec::new();
        let error_ty = self.error_type();
        let tried = |l: &mut Self, call: ir::Expr, stmts: &mut Vec<Stmt>| {
            let (value, error) = (l.new_local(Type::I64), l.new_local(error_ty));
            stmts.push(Stmt::LetResult { value, error, call });
            let fail = at(
                K::Fail(Box::new(l.local_expr(error, line))),
                Type::Unit,
                line,
            );
            let check = K::If(
                Box::new(l.failed(error, line)),
                Block {
                    stmts: vec![Stmt::Expr(fail)],
                    value: None,
                },
                Block::default(),
            );
            stmts.push(Stmt::Expr(at(check, Type::Unit, line)));
            value
        };
        let text = self.str_type();
        let open = K::Rt(RtOp::CLibraryOpen, vec![self.local_expr(path, line)]);
        let handle = tried(self, at(open, Type::I64, line), &mut stmts);
        let mut found = Vec::new();
        for name in names {
            let name = at(K::Str(name), text, line);
            let find = K::Rt(
                RtOp::CLibraryFind,
                vec![self.local_expr(handle, line), name],
            );
            let address = tried(self, at(find, Type::I64, line), &mut stmts);
            found.push(self.local_expr(address, line));
        }
        let list = at(K::List(found), self.list_type(Type::I64), line);
        let record = K::Record {
            variant: 0,
            fields: vec![list],
        };
        Ok(Block {
            stmts,
            value: Some(Box::new(at(record, ret, line))),
        })
    }

    /// The C functions of library type `owner`, in the block's order.
    fn loaded_names(&self, owner: kavach_resolver::DefId) -> Vec<String> {
        let Some(span) = self.c.resolution.defs[owner].span else {
            return Vec::new();
        };
        let found = self.c.file.items.iter().find_map(|item| match &item.kind {
            ItemKind::Type(t) if t.name.span == span => match &t.body {
                TypeBody::Record(r) => Some(&r.methods),
                _ => None,
            },
            _ => None,
        });
        let mut names: Vec<(usize, String)> = found
            .into_iter()
            .flatten()
            .filter_map(|m| match &m.kind {
                ItemKind::Fn(f) => match f.c_loaded {
                    Some(CLoaded::Function(n)) => Some((n, f.name.name.clone())),
                    _ => None,
                },
                _ => None,
            })
            .collect();
        names.sort();
        names.into_iter().map(|(_, n)| n).collect()
    }
}
