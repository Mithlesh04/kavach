// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! An answer turned back from its wire shape into JSON as `json.decode`
//! reads it (spec 8.4): a dict sent as a list of `{"key", "value"}`
//! records becomes an object, and a tuple sent as a record whose fields
//! are named by position becomes an array. The shape is the compiler's
//! (`kavach_driver::ask_schema`): `{"dict": [key, value]}`, `{"tuple":
//! [item, …]}`, `{"list": item}`, `{"fields": {name: shape}}`, or `null`
//! where nothing differs.

use kavach_runtime_core::json::{self, Tree};
use std::collections::HashSet;

/// `answer` as JSON, by `shape`; `None` when a dict names a key twice,
/// or an entry has no key: such an answer doesn't fit `T`. A part that
/// isn't in its wire shape is left as it is, for decoding to refuse.
pub(super) fn unwire(answer: &Tree, shape: &Tree) -> Option<Tree> {
    let Tree::Object(kinds) = shape else {
        return Some(answer.clone());
    };
    let Some((kind, part)) = kinds.first() else {
        return Some(answer.clone());
    };
    let parts = |t: &Tree| match t {
        Tree::Array(xs) => xs.clone(),
        _ => Vec::new(),
    };
    let at = |shapes: &[Tree], i: usize| shapes.get(i).cloned().unwrap_or(Tree::Null);
    Some(match (kind.as_str(), answer) {
        ("dict", Tree::Array(entries)) => {
            let shapes = parts(part);
            let mut seen = HashSet::new();
            let mut fields = Vec::new();
            for entry in entries {
                let key = unwire(get(entry, "key")?, &at(&shapes, 0))?;
                // A key is text in JSON (spec 2.12): a number, `true`, or
                // a record, as its compact JSON.
                let key = match key {
                    Tree::Text(s) => s,
                    other => json::write(&other, 0),
                };
                if !seen.insert(key.clone()) {
                    return None;
                }
                let value = get(entry, "value").unwrap_or(&Tree::Null);
                fields.push((key, unwire(value, &at(&shapes, 1))?));
            }
            Tree::Object(fields)
        }
        ("tuple", Tree::Object(_)) => {
            let shapes = parts(part);
            let mut items = Vec::new();
            for (i, s) in shapes.iter().enumerate() {
                let item = get(answer, &i.to_string()).unwrap_or(&Tree::Null);
                items.push(unwire(item, s)?);
            }
            Tree::Array(items)
        }
        ("list", Tree::Array(xs)) => {
            Tree::Array(xs.iter().map(|x| unwire(x, part)).collect::<Option<_>>()?)
        }
        ("fields", Tree::Object(fs)) => {
            let mut out = Vec::new();
            for (name, v) in fs {
                out.push((
                    name.clone(),
                    unwire(v, get(part, name).unwrap_or(&Tree::Null))?,
                ));
            }
            Tree::Object(out)
        }
        _ => answer.clone(),
    })
}

/// Field `name` of `t`, if `t` is an object with it.
fn get<'t>(t: &'t Tree, name: &str) -> Option<&'t Tree> {
    match t {
        Tree::Object(fs) => fs.iter().find(|(k, _)| k == name).map(|(_, v)| v),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::unwire;
    use kavach_runtime_core::json::{self, Tree};

    fn tree(s: &str) -> Tree {
        json::parse(s, &json::Limits::default()).unwrap()
    }

    #[test]
    fn answers_are_turned_back_by_their_shape() {
        let cases = [
            // A dict with text keys, and one with numbers.
            (
                r#"[{"key":"a","value":1},{"key":"b","value":2}]"#,
                r#"{"dict":[null,null]}"#,
                Some(r#"{"a":1,"b":2}"#),
            ),
            (
                r#"[{"key":7,"value":true}]"#,
                r#"{"dict":[null,null]}"#,
                Some(r#"{"7":true}"#),
            ),
            // A key given twice, and an entry without one.
            (
                r#"[{"key":"a","value":1},{"key":"a","value":2}]"#,
                r#"{"dict":[null,null]}"#,
                None,
            ),
            (r#"[{"value":1}]"#, r#"{"dict":[null,null]}"#, None),
            // A dict whose value left out is null.
            (
                r#"[{"key":"a"}]"#,
                r#"{"dict":[null,null]}"#,
                Some(r#"{"a":null}"#),
            ),
            // A tuple, and a tuple in a record's dict in a list.
            (
                r#"{"0":"x","1":2}"#,
                r#"{"tuple":[null,null]}"#,
                Some(r#"["x",2]"#),
            ),
            (
                r#"[{"by":[{"key":"k","value":{"0":1,"1":"y"}}],"n":3}]"#,
                r#"{"list":{"fields":{"by":{"dict":[null,{"tuple":[null,null]}]}}}}"#,
                Some(r#"[{"by":{"k":[1,"y"]},"n":3}]"#),
            ),
            // Not in its wire shape: left for decoding to refuse.
            (r#"{"a":1}"#, r#"{"dict":[null,null]}"#, Some(r#"{"a":1}"#)),
            (r#"[1,2]"#, "null", Some("[1,2]")),
        ];
        for (answer, shape, want) in cases {
            let got = unwire(&tree(answer), &tree(shape)).map(|t| json::write(&t, 0));
            assert_eq!(got.as_deref(), want, "{answer} by {shape}");
        }
    }
}
