// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A tag's content (spec 1.16): each `Content` pushes the items the
//! checker planned for it (`kavach_checker::ContentPlan`) onto the
//! `children` list, as an item `if` or `for` does (`lower_list_items.rs`).

use crate::lower::{Lowered, Lowerer};
use kavach_ast::{self as ast, StrPart};
use kavach_checker::ContentItem;
use kavach_kir::ir::{self, Block, ExprKind as K, Local, Shape, Stmt, Type};

impl<'a> Lowerer<'a> {
    /// Pushes the items of `Content` `e`, of parts `parts`, onto local
    /// `to.0`, of item type `to.1`.
    pub(crate) fn content_into(
        &mut self,
        e: &'a ast::Expr,
        parts: &'a [StrPart],
        to: (Local, Type),
        out: &mut Vec<Stmt>,
    ) -> Lowered<()> {
        let Some(plan) = self.c.content.get(&(e.span.start, e.span.end)).cloned() else {
            return Err(self.unsupported("this tag's content", e.span));
        };
        let made = plan.from_text.is_some();
        let line = self.line(e.span);
        for item in plan.items {
            match item {
                ContentItem::Text(a, b) => {
                    let kind = self.string(&parts[a..b])?;
                    let ty = self.str_type();
                    let text = self.at(kind, ty, line);
                    let v = self.text_item(made, text, to.1, e.span)?;
                    out.extend(self.push_to(to.0, v).stmts);
                }
                ContentItem::Item(i) => {
                    let v = self.expr(hole(parts, i))?;
                    let v = self.coerce(v, to.1)?;
                    out.extend(self.push_to(to.0, v).stmts);
                }
                ContentItem::Items(i) => {
                    let list = self.expr(hole(parts, i))?;
                    let Some(Shape::List(item)) = self.shapes.shape(list.ty).cloned() else {
                        return Err(self.unsupported("this list in a tag", e.span));
                    };
                    let (src, var) = (self.new_local(list.ty), self.new_local(item));
                    let index = self.new_local(Type::I64);
                    out.push(Stmt::Let(src, list));
                    let v = self.local_expr(var, line);
                    let v = self.coerce(v, to.1)?;
                    let body = self.push_to(to.0, v);
                    out.push(Stmt::ForEach {
                        var,
                        index,
                        list: src,
                        body,
                    });
                }
                ContentItem::Maybe(i) | ContentItem::MaybeText(i) => {
                    let value = self.expr(hole(parts, i))?;
                    let Some(Shape::Optional(inner)) = self.shapes.shape(value.ty).cloned() else {
                        return Err(self.unsupported("this optional in a tag", e.span));
                    };
                    let held = self.new_local(value.ty);
                    out.push(Stmt::Let(held, value));
                    let unwrapped = K::Unwrap(Box::new(self.local_expr(held, line)));
                    let unwrapped = self.at(unwrapped, inner, line);
                    let v = match item {
                        ContentItem::MaybeText(_) => {
                            let ty = self.str_type();
                            let text = self.at(K::Format(vec![unwrapped]), ty, line);
                            self.text_item(made, text, to.1, e.span)?
                        }
                        _ => self.coerce(unwrapped, to.1)?,
                    };
                    let present = K::IsSome(Box::new(self.local_expr(held, line)));
                    let present = self.at(present, Type::Bool, line);
                    let pushed = self.push_to(to.0, v);
                    let choice = K::If(Box::new(present), pushed, Block::default());
                    out.push(Stmt::Expr(self.at(choice, Type::Unit, line)));
                }
            }
        }
        Ok(())
    }

    /// `text` as an item of type `item`: itself, or made by the type's
    /// `from_text` when `made`.
    fn text_item(
        &mut self,
        made: bool,
        text: ir::Expr,
        item: Type,
        span: ast::Span,
    ) -> Lowered<ir::Expr> {
        if !made {
            return Ok(text);
        }
        let line = text.line;
        let Some(f) = self.own_method(item, "from_text", line)? else {
            return Err(self.unsupported("`from_text` of this type", span));
        };
        Ok(self.at(K::Call(f, vec![text]), item, line))
    }
}

fn hole(parts: &[StrPart], i: usize) -> &ast::Expr {
    match &parts[i] {
        StrPart::Expr(x) => x,
        StrPart::Text(_) => unreachable!("the checker plans holes only"),
    }
}
