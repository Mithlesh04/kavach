// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Dict patterns are written with braces, as dicts are (spec 1.12):
//! `{host: h, port = 8080}` takes a dict apart by its text keys, the way
//! the same braces take a record apart by its fields. Which one it is
//! comes from the value's type, so the parser makes a record pattern, and
//! one found to be on a dict becomes the dict pattern it means once the
//! program is checked (`by_key`), for the stages after.

use crate::checker::Checker;
use crate::ty::Ty;
use kavach_ast::visit::{VisitMut, walk_file, walk_pattern};
use kavach_ast::*;
use std::collections::HashSet;

impl Checker<'_> {
    /// Record pattern `p` with `fields` on a dict from `k` to `v`: each
    /// field's name is a text key.
    pub(crate) fn record_as_dict(
        &mut self,
        p: &Pattern,
        fields: &[RecordFieldPattern],
        k: &Ty,
        v: &Ty,
    ) {
        self.dict_records.insert((p.span.start, p.span.end));
        let items: Vec<ListItem> = fields.iter().map(keyed).collect();
        self.map_pattern(&items, None, k, v, true);
    }

    /// `[port = 8080] = settings` on a dict: its pattern is written with
    /// braces.
    pub(crate) fn dict_in_brackets(&mut self, p: &Pattern) {
        self.error(
            p.span,
            Code::Syntax,
            "a dict pattern is written with braces, as a dict is: `{port = 8080}` (spec 1.12)",
        );
    }
}

/// A record pattern's field as the dict pattern's item it means.
fn keyed(f: &RecordFieldPattern) -> ListItem {
    ListItem {
        key: Some(MapKey::Name(f.field.clone())),
        pattern: f.pattern.clone(),
        default: f.default.clone(),
    }
}

/// Each record pattern of `file` at a span of `dicts` made the dict
/// pattern it means.
pub(crate) fn by_key(file: &mut File, dicts: &HashSet<(u32, u32)>) {
    if !dicts.is_empty() {
        walk_file(&mut ByKey { dicts }, file);
    }
}

struct ByKey<'d> {
    dicts: &'d HashSet<(u32, u32)>,
}

impl VisitMut for ByKey<'_> {
    fn pattern(&mut self, p: &mut Pattern) {
        walk_pattern(self, p);
        if !self.dicts.contains(&(p.span.start, p.span.end)) {
            return;
        }
        if let PatternKind::Record(fields) = &p.kind {
            let items = fields.iter().map(keyed).collect();
            p.kind = PatternKind::List { items, rest: None };
        }
    }
}
