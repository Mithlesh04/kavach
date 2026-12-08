// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `json_schema` of `Json` and of types that hold themselves (spec 2.12).

use super::json_schema;
use crate::{Options, compile};
use kavach_checker::{Prim, Ty};
use kavach_resolver::DefKind;
use kavach_runtime_core::json::write;

const TYPES: &str = "use std.json

type Row {
    id: Int
    data: Json
}

type Node {
    value: Int
    children: [Node]
}

type Tree = Leaf | Branch(left: Tree, right: Tree)

type Page<T> {
    items: [T]
}

type Grow<T> {
    next: Grow<[T]>?
}

fn main() {
}
";

#[test]
fn json_is_any_value_and_types_that_hold_themselves_have_no_schema() {
    let c = compile(TYPES, "main.kav", Options::default());
    let named = |name: &str, args: Vec<Ty>| {
        let defs = &c.resolution.defs;
        let def = (defs.iter())
            .position(|d| d.name == name && d.kind == DefKind::Type)
            .unwrap_or_else(|| panic!("no type `{name}`"));
        Ty::Adt(def, args)
    };
    let int = || Ty::Prim(Prim::Int);
    let row = r#"{"type":"object","properties":{"id":{"type":"integer"},"data":{}},"required":["id","data"],"additionalProperties":false}"#;
    let pages = r#"{"type":"object","properties":{"items":{"type":"array","items":{"type":"object","properties":{"items":{"type":"array","items":{"type":"integer"}}},"required":["items"],"additionalProperties":false}}},"required":["items"],"additionalProperties":false}"#;
    for (t, want) in [
        (named("Json", vec![]), Some("{}")),
        (named("Row", vec![]), Some(row)),
        // A list or variant of itself: no schema, and no endless recursion.
        (named("Node", vec![]), None),
        (named("Tree", vec![]), None),
        // The same generic record inside itself, with other arguments, is
        // no loop.
        (named("Page", vec![named("Page", vec![int()])]), Some(pages)),
        // An instance that grows each time stops at the depth limit.
        (named("Grow", vec![int()]), None),
    ] {
        let got = json_schema(&c, &t).map(|s| write(&s, 0));
        assert_eq!(got.as_deref(), want, "the schema of {t:?}");
    }
}
