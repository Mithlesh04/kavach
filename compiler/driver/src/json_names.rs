// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The fields' names in JSON (spec 2.12, *JSON names*, decision 0290),
//! settled before anything reads them: `json camel` on a record gives
//! each field with no name written the camelCase one.

use kavach_ast::{Field, File, Ident, ItemKind, TypeBody};
use kavach_runtime_core::json::names::camel;

pub(crate) fn settle(file: &mut File) {
    for item in &mut file.items {
        let ItemKind::Type(t) = &mut item.kind else {
            continue;
        };
        match &mut t.body {
            TypeBody::Record(r) => settle_fields(&mut r.fields, r.json_camel),
            TypeBody::Union(vs) => {
                for v in vs {
                    settle_fields(&mut v.fields, false);
                }
            }
            TypeBody::Alias(_) => {}
        }
    }
}

fn settle_fields(fields: &mut [Field], in_camel: bool) {
    for f in fields {
        if in_camel && f.json.is_empty() {
            f.json.push(Ident {
                name: camel(&f.name.name),
                span: f.name.span,
            });
        }
        // Its own name alone is no other name.
        if let [j] = &f.json[..]
            && j.name == f.name.name
        {
            f.json.clear();
        }
    }
}
