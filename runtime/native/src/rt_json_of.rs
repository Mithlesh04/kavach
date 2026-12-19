// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `json.of` of a dict of `Json` values (spec 2.12), the way the
//! PostgreSQL package builds each row: the dict becomes the object's map
//! as it is, shared, instead of being written as text and read back as
//! other values are (`rt_json.rs`). Maps copy on write (`rc::unique`), so
//! the copies stay apart (spec 6.1), and a fresh dict that nothing else
//! holds is taken whole. A dict whose text would read back as something
//! else (below) takes the general path, so the result is the same.

use crate::heap::{Data, data, limit_of, obj, retain, slots, tag_of};
use crate::rt_json_tape::{ARRAY, Doc, OBJECT, kind, on_tape};
use crate::shapes::{shape, with_str};
use kavach_kir::{Shape, Type};
use kavach_runtime_core::json;

/// `json.of(map)` as a `Json` of type `ty`, for `map` (borrowed) of type
/// `item`: when it is a dict of text keys and `Json` values, the `Object`
/// holding it; `None` for any other value.
pub(crate) fn of_map(map: i64, item: Type, ty: Type) -> Option<i64> {
    let (_, Some(map_ty)) = crate::rt_json::variant(ty, "Object") else {
        return None;
    };
    // A dict made with a limit (spec 2.2) would bring it along.
    if item != map_ty || obj(map).ty() != map_ty || limit_of(map).is_some() {
        return None;
    }
    let fits = match &*data(map).borrow() {
        // The dict is one level, so its values have one fewer.
        Data::Map(t) => t
            .slots
            .chunks(2)
            .all(|e| reads_back(e[1] as i64, json::MAX_DEPTH - 1)),
        _ => false,
    };
    if !fits {
        return None;
    }
    retain(map);
    Some(crate::rt_json::new_variant(ty, "Object", &[map as u64]))
}

/// Whether `Json` value `p` (borrowed) is itself once written as text and
/// read back: its numbers are JSON numbers (other digits are written
/// `null`), its lists and dicts have no limit, and at most `room` arrays
/// and objects are open inside each other (`json::MAX_DEPTH`).
fn reads_back(p: i64, room: usize) -> bool {
    // The general path says so (`walks.rs`).
    if crate::walks::past_limit() {
        return false;
    }
    if let Some((doc, w)) = on_tape(p) {
        return tape_fits(&doc, w, room);
    }
    let Shape::Union { variants, .. } = shape(obj(p).ty()) else {
        return false;
    };
    let slot = slots(p).first().copied().unwrap_or(0) as i64;
    match variants[tag_of(p) as usize].name.as_str() {
        "Number" => with_str(slot, json::is_number),
        "Array" => {
            room > 0
                && limit_of(slot).is_none()
                && slots(slot).iter().all(|i| reads_back(*i as i64, room - 1))
        }
        "Object" => {
            room > 0
                && limit_of(slot).is_none()
                && match &*data(slot).borrow() {
                    Data::Map(t) => t.slots.chunks(2).all(|e| reads_back(e[1] as i64, room - 1)),
                    _ => false,
                }
        }
        _ => true,
    }
}

/// Whether value `w` of a parsed document has at most `room` arrays and
/// objects open inside each other. Its numbers were read as JSON.
fn tape_fits(doc: &Doc, w: u64, room: usize) -> bool {
    match kind(w) {
        ARRAY | OBJECT => room > 0 && doc.run(w).iter().all(|x| tape_fits(doc, *x, room - 1)),
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::{of_map, reads_back, tape_fits};
    use crate::heap::{alloc_slots, obj, release, slots};
    use crate::rt_json::new_variant;
    use crate::rt_json_write::text_of;
    use crate::rt_maps::{kv_map_insert, kv_map_new};
    use crate::send::tests::{JSON, JSON_LIST, JSON_MAP, STR, set_shapes};
    use crate::shapes::new_text;

    fn text(s: &str) -> i64 {
        new_variant(JSON, "Text", &[new_text(s, STR) as u64])
    }

    fn number(digits: &str) -> i64 {
        new_variant(JSON, "Number", &[new_text(digits, STR) as u64])
    }

    fn array(items: Vec<i64>) -> i64 {
        let list = alloc_slots(JSON_LIST, 0, items.into_iter().map(|i| i as u64).collect());
        new_variant(JSON, "Array", &[list as u64])
    }

    fn dict(fields: Vec<(&str, i64)>) -> i64 {
        let mut m = kv_map_new(crate::rt::type_code(JSON_MAP));
        for (k, v) in fields {
            m = kv_map_insert(m, new_text(k, STR), v, 0);
        }
        m
    }

    fn written(p: i64, ty: kavach_kir::Type) -> String {
        text_of(p, ty, 0, Default::default())
    }

    #[test]
    fn a_fresh_dict_is_taken_whole() {
        set_shapes();
        let m = dict(vec![("id", number("7")), ("name", text("Asha"))]);
        let j = of_map(m, JSON_MAP, JSON).expect("a dict of Json values");
        // The call's own hold on the dict, let go.
        release(m);
        assert_eq!(slots(j)[0] as i64, m);
        assert_eq!(obj(m).rc, 1);
        assert_eq!(written(j, JSON), r#"{"id":7,"name":"Asha"}"#);
        release(j);
    }

    #[test]
    fn a_dict_changed_after_is_copied() {
        set_shapes();
        let m = dict(vec![("a", text("x"))]);
        let j = of_map(m, JSON_MAP, JSON).expect("a dict of Json values");
        let m = kv_map_insert(m, new_text("b", STR), array(vec![text("y")]), 0);
        assert_eq!(written(j, JSON), r#"{"a":"x"}"#);
        assert_eq!(written(m, JSON_MAP), r#"{"a":"x","b":["y"]}"#);
        release(m);
        release(j);
    }

    #[test]
    fn digits_that_are_no_number_take_the_general_path() {
        set_shapes();
        let m = dict(vec![("n", array(vec![number("NaN")]))]);
        assert!(of_map(m, JSON_MAP, JSON).is_none());
        release(m);
    }

    #[test]
    fn nesting_is_counted_as_the_parser_counts_it() {
        set_shapes();
        let two = array(vec![array(vec![text("x")])]);
        assert!(reads_back(two, 2));
        assert!(!reads_back(two, 1));
        release(two);
        let s = "[[1]]";
        let mut b = crate::rt_json_build::Builder::new(Some(s));
        let root = kavach_runtime_core::json::parse_with(s, &Default::default(), &mut b)
            .expect("valid JSON");
        let (doc, root) = b.finish(s.into(), root);
        assert!(tape_fits(&doc, root, 2));
        assert!(!tape_fits(&doc, root, 1));
    }
}
