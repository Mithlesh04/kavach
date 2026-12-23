// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A tag's content (spec 1.16): the items each `Content` gives, as the
//! checker planned them (`kavach_checker::ContentPlan`).

use crate::interp::Interp;
use crate::value::{Flow, Value};
use kavach_ast::{Expr, Span, StrPart};
use kavach_checker::ContentItem;
use std::rc::Rc;

impl<'a> Interp<'a> {
    /// Adds the items `Content` `e`, of parts `parts`, gives to `out`.
    pub(crate) fn content_items(
        &mut self,
        e: &'a Expr,
        parts: &'a [StrPart],
        out: &mut Vec<Value<'a>>,
    ) -> Result<(), Flow<'a>> {
        let Some(plan) = self.c.content.get(&(e.span.start, e.span.end)) else {
            return Err(self.panic("this tag's content wasn't checked", e.span));
        };
        let from_text = plan.from_text;
        for &item in &plan.items {
            match item {
                ContentItem::Text(a, b) => {
                    let text = self.content_text(&parts[a..b], e.span)?;
                    out.push(self.text_item(from_text, text, e.span)?);
                }
                ContentItem::Item(i) => out.push(self.eval(hole(parts, i))?),
                ContentItem::Items(i) => {
                    if let Value::List(items) = self.eval(hole(parts, i))? {
                        out.extend(items.iter().cloned());
                    }
                }
                ContentItem::Maybe(i) => match self.eval(hole(parts, i))? {
                    Value::None => {}
                    v => out.push(v),
                },
                ContentItem::MaybeText(i) => match self.eval(hole(parts, i))? {
                    Value::None => {}
                    v => {
                        let text = self.shown(&v, true, e.span)?;
                        out.push(self.text_item(from_text, text, e.span)?);
                    }
                },
            }
        }
        Ok(())
    }

    /// Text and values shown as text, as one text.
    fn content_text(&mut self, parts: &'a [StrPart], span: Span) -> Result<String, Flow<'a>> {
        let mut s = String::new();
        for part in parts {
            match part {
                StrPart::Text(t) => s.push_str(t),
                StrPart::Expr(x) => {
                    let v = self.eval_shown(x)?;
                    s.push_str(&self.shown(&v, true, span)?);
                }
            }
        }
        Ok(s)
    }

    /// `text` as an item: itself, or made by the item type's `from_text`.
    fn text_item(
        &mut self,
        from_text: Option<kavach_resolver::DefId>,
        text: String,
        span: Span,
    ) -> Result<Value<'a>, Flow<'a>> {
        let text = Value::Str(Rc::from(text));
        let Some(def) = from_text else {
            return Ok(text);
        };
        let Some(f) = self
            .methods
            .get(&def)
            .and_then(|m| m.get("from_text"))
            .copied()
        else {
            return Err(self.panic("this type has no `from_text`", span));
        };
        self.call_fn(f, None, vec![(None, text)], span)
    }
}

fn hole(parts: &[StrPart], i: usize) -> &Expr {
    match &parts[i] {
        StrPart::Expr(x) => x,
        StrPart::Text(_) => unreachable!("the checker plans holes only"),
    }
}
