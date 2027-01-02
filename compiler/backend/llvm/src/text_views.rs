// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A `for` variable over a list of text kept as a view of each item, its
//! address, instead of a text object made for every item (`stmt.rs`).
//! The body may ask the item's length or whether it is empty, whether it
//! contains, starts or ends with other text or is equal to it, and push
//! it onto another list of text, which copies its two words: so
//! `words.filter(w => not w.is_empty())`, a loop of exactly that, makes
//! no object for any word (Sakshi's S8: about 60 ns a word), and neither
//! does `lines.filter(l => l.starts_with("#"))` (`kv_item_test`).

use crate::func::FnEmit;
use kavach_kir::{BinOp, Block, Expr, ExprKind, Local, RtOp, walk};

impl FnEmit<'_> {
    /// Whether `for` variable `var` over a list of text can be a view: it
    /// never changes, and each mention of it is the text whose length is
    /// asked, or whether it is empty, the text tested by `contains`,
    /// `starts_with` or `ends_with`, an operand of `==` or `!=`, or what a
    /// local list of text is given by `push`.
    pub(crate) fn text_view_ok(&self, body: &Block, var: Local) -> bool {
        let is_var =
            |e: &Expr| matches!(e.kind, ExprKind::Local(l) | ExprKind::Move(l) if l == var);
        let (mut all, mut fine, mut set) = (0, 0, false);
        walk::any_in_block(body, &mut |e| {
            match &e.kind {
                ExprKind::Local(l) | ExprKind::Move(l) if *l == var => all += 1,
                ExprKind::Assign(l, _) if *l == var => set = true,
                ExprKind::Rt(RtOp::StrLen | RtOp::StrIsEmpty, args) if is_var(&args[0]) => {
                    fine += 1
                }
                ExprKind::Rt(op, args) if test_kind(*op).is_some() && is_var(&args[0]) => fine += 1,
                ExprKind::Binary(BinOp::Eq | BinOp::Ne, a, b) if is_var(a) || is_var(b) => {
                    fine += 1
                }
                // `acc = acc.push(var)`, as `expr.rs` stores a push.
                ExprKind::Assign(l, v) => {
                    if let ExprKind::Rt(RtOp::ListPush, args) = &v.kind
                        && args.len() == 2
                        && matches!(args[0].kind, ExprKind::Local(x) | ExprKind::Move(x) if x == *l)
                        && is_var(&args[1])
                        && self.text_list(v.ty)
                    {
                        fine += 1;
                    }
                }
                _ => {}
            }
            false
        });
        !set && all == fine
    }

    /// Whether `e` is a `for` variable that is a view (`text_view_ok`).
    pub(crate) fn is_text_view(&self, e: &Expr) -> bool {
        matches!(e.kind, ExprKind::Local(l) | ExprKind::Move(l) if self.text_views[l as usize])
    }

    /// `e` worked out on a text view, when it is one of the tests above
    /// (`text_view_ok`): its value, as `expr` gives it.
    pub(crate) fn view_expr(&mut self, e: &Expr) -> Option<Option<String>> {
        match &e.kind {
            ExprKind::Rt(RtOp::StrIsEmpty, args) if self.is_text_view(&args[0]) => {
                let addr = self.text_view(&args[0])?;
                let n = self.text_len(&addr);
                Some(Some(self.val(format!("icmp eq i64 {n}, 0"))))
            }
            ExprKind::Rt(op, args) if args.first().is_some_and(|a| self.is_text_view(a)) => {
                let kind = test_kind(*op)?;
                Some(self.view_test(&args[0], kind, &args[1], true))
            }
            ExprKind::Binary(op @ (BinOp::Eq | BinOp::Ne), a, b) => {
                let yes = *op == BinOp::Eq;
                if self.is_text_view(a) {
                    Some(self.view_test(a, 3, b, yes))
                } else if self.is_text_view(b) {
                    Some(self.view_test(b, 3, a, yes))
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    /// `text == "constant"`, or `!=` when not `yes`: the constant is read
    /// where it is, and no text object is made for it.
    pub(crate) fn same_as_text(
        &mut self,
        text: &Expr,
        constant: &str,
        yes: bool,
    ) -> Option<String> {
        let (text, owned) = self.borrow(text, true)?;
        let (ptr, len) = self.m.text(constant);
        let args = [
            ("i64", text.clone()),
            ("i64", ptr),
            ("i64", len.to_string()),
        ];
        let same = self.call_rt("kv_str_same", "i8", &args, false);
        if owned {
            self.release(&text);
        }
        let cc = if yes { "ne" } else { "eq" };
        Some(self.val(format!("icmp {cc} i8 {same}, 0")))
    }

    /// Whether the item `view` holds passes test `kind` (`kv_item_test`)
    /// with text `other`, or fails it when not `yes`. A constant is read
    /// where it is; another view is boxed.
    fn view_test(&mut self, view: &Expr, kind: i64, other: &Expr, yes: bool) -> Option<String> {
        let addr = self.text_view(view)?;
        let (text, len, owned) = if let ExprKind::Str(s) = &other.kind {
            let (ptr, len) = self.m.text(s);
            (ptr, len as i64, false)
        } else if let Some(at) = self.text_view(other) {
            let args = [("i64", at), ("i64", Self::code(other.ty))];
            (self.call_rt("kv_text_box", "i64", &args, false), -1, true)
        } else {
            let (v, owned) = self.borrow(other, true)?;
            (v, -1, owned)
        };
        let args = [
            ("i64", addr),
            ("i64", kind.to_string()),
            ("i64", text.clone()),
            ("i64", len.to_string()),
        ];
        let r = self.call_rt("kv_item_test", "i8", &args, false);
        if owned {
            self.release(&text);
        }
        let cc = if yes { "ne" } else { "eq" };
        Some(self.val(format!("icmp {cc} i8 {r}, 0")))
    }
}

/// The test `kv_item_test` makes for `op`, if it is one.
fn test_kind(op: RtOp) -> Option<i64> {
    match op {
        RtOp::StrContains => Some(0),
        RtOp::StrStartsWith => Some(1),
        RtOp::StrEndsWith => Some(2),
        _ => None,
    }
}
