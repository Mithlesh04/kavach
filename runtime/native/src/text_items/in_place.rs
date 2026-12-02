// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! An item of a list of text tested where it is (Sakshi's S8): so
//! `lines.filter(l => l.starts_with("#"))` or `names.count(n => n == "x")`
//! makes no text object for any item, nor for the constant.

use super::{item_at, with_item};
use crate::shapes::with_str;

/// Whether the item at `addr` contains (`kind` 0), starts with (1), ends
/// with (2) or is (3) the other text: the `len` bytes at `text` when
/// `len` is 0 or more (a text constant), otherwise the text object
/// `text` (borrowed). For generated code.
#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_item_test(addr: i64, kind: i64, text: i64, len: i64) -> i8 {
    let test = |t: &str| {
        with_item(item_at(addr), |s| match kind {
            0 => kavach_runtime_core::files::find_bytes(s.as_bytes(), t.as_bytes()).is_some(),
            1 => s.starts_with(t),
            2 => s.ends_with(t),
            _ => s == t,
        })
    };
    let yes = match usize::try_from(len) {
        // SAFETY: generated code passes a text constant it wrote: `len`
        // bytes of valid UTF-8 that live as long as the program.
        #[allow(unsafe_code)]
        Ok(len) => test(unsafe { crate::rt::text(text as *const u8, len) }),
        Err(_) => with_str(text, test),
    };
    i8::from(yes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text_items::encode;
    use kavach_kir::Type;

    #[test]
    fn items_are_tested_as_their_text() {
        let long = "a much longer word than fifteen";
        for s in ["", "#x", "abc", "wörld", long] {
            let mut item = encode(s, Type::I64);
            let addr = item.as_mut_ptr() as i64;
            for t in ["", "#", "a", "abc", "ld", "ö", "fifteen", long] {
                let want = [s.contains(t), s.starts_with(t), s.ends_with(t), s == t];
                for (kind, want) in want.into_iter().enumerate() {
                    let got = kv_item_test(addr, kind as i64, t.as_ptr() as i64, t.len() as i64);
                    assert_eq!(got != 0, want, "{s:?} {kind} {t:?}");
                    let obj = crate::shapes::new_text(t, Type::I64);
                    assert_eq!(kv_item_test(addr, kind as i64, obj, -1) != 0, want);
                    crate::heap::release(obj);
                }
            }
            crate::text_items::release_all(&item);
        }
    }
}
