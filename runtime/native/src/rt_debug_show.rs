// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The text of a variable a debugger reads, in a build for a debugger
//! (spec 10.5, decision 0325, `variables.rs` in the LLVM backend): text
//! as it is, any other value as `print` writes it inside a list (text in
//! it quoted, so an optional's `"none"` isn't its `none`), ended by a zero
//! byte, as C text.

use kavach_kir::Shape;
use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::CString;

thread_local! {
    /// The text each variable's slot points to, by the slot's address. A
    /// slot's next text frees its last one; a frame that returned leaves
    /// its texts until a later frame uses the same places on the stack.
    static SHOWN: RefCell<HashMap<usize, CString>> = RefCell::new(HashMap::new());
}

/// Points `slot` at the text of value `p`, of heap type number `ty`:
/// `none` for an optional's 0, and `""` for any other type's (a value not
/// given yet). The type's own `Display` isn't run: the program's code
/// doesn't run inside a store. Text with a zero byte shows up to it.
#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_debug_show(p: i64, ty: i64, slot: *mut *const u8) {
    if slot.is_null() {
        return;
    }
    let ty = kavach_kir::Type::Ref(ty as u32);
    let shape = crate::heap::shape(ty);
    let text = match p {
        0 if !matches!(shape, Shape::Optional(_)) => String::new(),
        _ => {
            let top = *shape == Shape::Str;
            crate::rt_display::without_own_forms(|| crate::display::display(p, ty, top))
        }
    };
    // A value too big or too deep to show stops the walk: it shows as
    // `""`, and nothing panics later for it.
    crate::walks::forget();
    let text = CString::new(text).unwrap_or_else(|e| {
        let at = e.nul_position();
        let mut bytes = e.into_vec();
        bytes.truncate(at);
        CString::new(bytes).unwrap_or_default()
    });
    SHOWN.with_borrow_mut(|shown| {
        let text = shown.entry(slot as usize).insert_entry(text);
        // SAFETY: the generated code passes its variable's slot, a stack
        // slot of one pointer. The text it points to stays in `SHOWN`
        // until the slot is given another.
        unsafe {
            *slot = text.get().as_ptr().cast();
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::heap::{Data, alloc_fixed, new_obj, new_text, release, slots_mut};
    use crate::send::tests::{INTS, PAIR, STR, set_shapes};
    use std::ffi::CStr;

    fn shown(p: i64, ty: kavach_kir::Type) -> String {
        let kavach_kir::Type::Ref(id) = ty else {
            unreachable!()
        };
        let mut slot: *const u8 = std::ptr::null();
        kv_debug_show(p, i64::from(id), &mut slot);
        // SAFETY: `kv_debug_show` pointed the slot at a C text.
        let text = unsafe { CStr::from_ptr(slot.cast()) };
        text.to_string_lossy().into_owned()
    }

    /// Text in full, a list, a record by its fields, and 0.
    #[test]
    fn shows_values_as_print_writes_them_in_a_list() {
        set_shapes();
        let long = "bonjour ".repeat(40);
        let p = new_text(&long, STR);
        assert_eq!(shown(p, STR), long);
        release(p);
        let p = new_text("日本語", STR);
        assert_eq!(shown(p, STR), "日本語");
        release(p);
        let list = new_obj(INTS, 0, vec![3, 4, 5], Data::Slots);
        assert_eq!(shown(list, INTS), "[3, 4, 5]");
        release(list);
        let pair = alloc_fixed(PAIR, 0, 2);
        slots_mut(pair).copy_from_slice(&[1, 2]);
        assert_eq!(shown(pair, PAIR), "Pair(a: 1, b: 2)");
        release(pair);
        assert_eq!(shown(0, STR), "");
    }
}
