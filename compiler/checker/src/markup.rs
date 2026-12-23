// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A tag's content (spec 1.16, decision 0323). Its items are those of
//! the function's `children: [T]`. Each hole gives items by its type:
//! a `T`, the items of a `[T]`, a `T?`'s item or none, or text. Text and
//! the holes that are always shown as text join into one text item,
//! which is a `T` made with `std.markup`'s `FromText`, or the text
//! itself when `T` is `String`. Both engines read the plan made here.

use crate::checker::Checker;
use crate::fits::Flow;
use crate::ty::{Prim, Ty};
use kavach_ast::{Code, Expr, ExprKind, StrPart};
use kavach_resolver::{DefId, DefKind};

/// What one `Content` gives, in order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ContentPlan {
    pub items: Vec<ContentItem>,
    /// The item type, when text becomes an item through its `from_text`.
    pub from_text: Option<DefId>,
}

/// One item, or several, of a `Content`: by the index of its parts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContentItem {
    /// Parts `a..b`, text and values shown as text: one text item.
    Text(usize, usize),
    /// A hole whose value is an item.
    Item(usize),
    /// A hole whose list gives its items, in order.
    Items(usize),
    /// A hole whose optional gives its item, or none.
    Maybe(usize),
    /// A hole whose optional gives a text item, or none.
    MaybeText(usize),
}

impl Checker<'_> {
    /// A tag's `children` list: `[T]` with a `T` known here, neither
    /// frozen nor limited in length.
    pub(crate) fn list_of(&mut self, e: &Expr, items: &[Expr], expected: Option<&Ty>) -> Ty {
        let content = items.iter().any(is_content);
        if content && let Some(t) = expected {
            let raw = self.inf.resolve(t);
            if matches!(raw, Ty::Sized(..) | Ty::Frozen(..)) {
                let shown = self.show(&raw);
                let message = format!(
                    "a tag's content is a list `[T]`, and this `children` is a `{shown}`: pass the list as `children={{…}}` (spec 1.16)"
                );
                self.error(e.span, Code::TypeMismatch, message);
                return raw;
            }
        }
        self.list_literal(items, expected)
    }

    /// Text and holes side by side in a tag's content, as items of type
    /// `expected`.
    pub(crate) fn content(&mut self, e: &Expr, parts: &[StrPart], expected: Option<&Ty>) -> Ty {
        let item = expected.map(|t| self.inf.resolve(t));
        let Some(item) = item.filter(|t| !matches!(t, Ty::Var(_) | Ty::Param(_))) else {
            self.error(e.span, Code::TypeMismatch, "a tag's content needs its function's `children` to be a list, `[T]`, whose `T` is known here (spec 1.16)");
            for part in parts {
                if let StrPart::Expr(x) = part {
                    self.value(x, None);
                }
            }
            return Ty::Error;
        };
        let mut plan = ContentPlan::default();
        let mut text: Option<usize> = None;
        let mut needs_text = false;
        for (i, part) in parts.iter().enumerate() {
            let StrPart::Expr(x) = part else {
                text.get_or_insert(i);
                continue;
            };
            let t = self.value(x, None);
            let t = self.some_value(x, t, "use");
            let t = self.inf.resolve(&t);
            let form = self.hole_form(x, &t, &item).map(|f| match f {
                ContentItem::Item(_) => ContentItem::Item(i),
                ContentItem::Items(_) => ContentItem::Items(i),
                ContentItem::Maybe(_) => ContentItem::Maybe(i),
                ContentItem::MaybeText(_) => ContentItem::MaybeText(i),
                text => text,
            });
            if matches!(form, Some(ContentItem::Text(..))) {
                text.get_or_insert(i);
                self.check_secret(x, "text");
                continue;
            }
            if let Some(from) = text.take() {
                plan.items.push(ContentItem::Text(from, i));
                needs_text = true;
            }
            if let Some(form) = form {
                needs_text |= matches!(form, ContentItem::MaybeText(_));
                if matches!(form, ContentItem::MaybeText(_)) {
                    self.check_secret(x, "text");
                }
                plan.items.push(form);
            }
        }
        if let Some(from) = text {
            plan.items.push(ContentItem::Text(from, parts.len()));
            needs_text = true;
        }
        if needs_text && item != Ty::Prim(Prim::String) && item != Ty::Error {
            plan.from_text = self.text_maker(e, &item);
        }
        self.content.insert((e.span.start, e.span.end), plan);
        item
    }

    /// What a hole of type `t` gives where items of type `item` go;
    /// `None` after an error.
    fn hole_form(&mut self, x: &Expr, t: &Ty, item: &Ty) -> Option<ContentItem> {
        let text = *item == Ty::Prim(Prim::String);
        if *t == Ty::Prim(Prim::Bool) {
            self.error(
                x.span,
                Code::TypeMismatch,
                "a `Bool` in a tag's content shows nothing: write `{if ok { … }}` (spec 1.16)",
            );
            return None;
        }
        // A number literal nothing gives a type is shown as text, unless
        // the items are numbers.
        let number = matches!(t, Ty::Var(v) if self.inf.kind(*v).own().is_some());
        if number && (text || !matches!(item, Ty::Prim(_))) {
            return Some(ContentItem::Text(0, 0));
        }
        if matches!(t, Ty::Error | Ty::Never) || !text && self.fits(t, item, Flow::Typed) {
            return Some(ContentItem::Item(0));
        }
        match t {
            Ty::List(x) if self.fits(x, item, Flow::Typed) => return Some(ContentItem::Items(0)),
            Ty::Optional(x) if self.fits(x, item, Flow::Typed) => {
                return Some(ContentItem::Maybe(0));
            }
            _ => {}
        }
        if self.shown_as_text(t) {
            return Some(ContentItem::Text(0, 0));
        }
        if let Ty::Optional(inner) = t
            && self.shown_as_text(inner)
        {
            return Some(ContentItem::MaybeText(0));
        }
        self.mismatch(x, item, t);
        None
    }

    /// Text, a `Char`, a number, or a type with `Display` (spec 1.11).
    fn shown_as_text(&self, t: &Ty) -> bool {
        match t {
            Ty::Prim(p) => !matches!(p, Prim::Bool | Prim::Bytes),
            Ty::Adt(d, _) => self.display_types.contains(d),
            _ => false,
        }
    }

    /// The item type `item`'s definition, when it implements `FromText`;
    /// an error when it doesn't.
    fn text_maker(&mut self, e: &Expr, item: &Ty) -> Option<DefId> {
        let module = self.res.modules.iter().find(|m| m.name == "std.markup");
        let iface = module.and_then(|m| {
            (self.res.defs.iter()).position(|d| {
                d.name == "FromText"
                    && d.kind == DefKind::Interface
                    && d.span
                        .is_some_and(|s| m.start <= s.start && s.start < m.end)
            })
        });
        if let (Ty::Adt(def, _), Some(iface)) = (item, iface)
            && self.implements.get(def).is_some_and(|s| s.contains(&iface))
        {
            return Some(*def);
        }
        let shown = self.show(item);
        let message = format!(
            "text in a tag's content becomes a `{shown}` through `std.markup`'s `FromText`, which `{shown}` doesn't implement: give it a value in a hole instead (spec 1.16)"
        );
        self.error(e.span, Code::TypeMismatch, message);
        None
    }
}

/// Whether `e` is a tag's content item, or an `if` or `for` holding one.
fn is_content(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Content(_) => true,
        ExprKind::ItemsFor { body, .. } | ExprKind::If { then: body, .. } => body
            .stmts
            .last()
            .is_some_and(|s| matches!(&s.kind, kavach_ast::StmtKind::Expr(x) if is_content(x))),
        ExprKind::IfLet { then, .. } => then
            .stmts
            .last()
            .is_some_and(|s| matches!(&s.kind, kavach_ast::StmtKind::Expr(x) if is_content(x))),
        _ => false,
    }
}
