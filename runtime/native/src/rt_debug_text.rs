// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The copy of a text variable a debugger reads, in a build for a
//! debugger (spec 10.5, decision 0322, `variables.rs` in the LLVM
//! backend): its first bytes, ended by a zero byte, as C text.

use crate::heap::with_str;

/// Copies text `p`'s first bytes into `buf`, which holds `cap` bytes,
/// and ends them with a zero byte: `""` for no text (0). A character cut
/// at the end is left out.
#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_debug_text(p: i64, buf: *mut u8, cap: i64) {
    let cap = usize::try_from(cap).unwrap_or(0);
    if buf.is_null() || cap == 0 {
        return;
    }
    let shown = |s: &str| {
        let mut n = s.len().min(cap - 1);
        while !s.is_char_boundary(n) {
            n -= 1;
        }
        // SAFETY: the generated code passes a stack buffer of `cap`
        // bytes, and `n < cap`, so the copy and the zero byte fit.
        unsafe {
            std::ptr::copy_nonoverlapping(s.as_ptr(), buf, n);
            *buf.add(n) = 0;
        }
    };
    match p {
        0 => shown(""),
        _ => with_str(p, shown),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The bytes and a zero byte; text longer than the buffer is cut at a
    /// character's start.
    #[test]
    fn copies_text_ended_by_a_zero_byte() {
        let cases: [(&str, usize, &[u8]); 4] = [
            ("Anna", 8, b"Anna\0"),
            ("", 8, b"\0"),
            ("bonjour", 4, b"bon\0"),
            ("日本語", 6, b"\xe6\x97\xa5\0"),
        ];
        for (text, cap, want) in cases {
            let p = crate::heap::new_text(text, kavach_kir::Type::I64);
            let mut buf = vec![0xffu8; cap];
            kv_debug_text(p, buf.as_mut_ptr(), cap as i64);
            assert_eq!(&buf[..want.len()], want, "{text}");
            crate::heap::release(p);
        }
        let mut buf = [0xffu8; 4];
        kv_debug_text(0, buf.as_mut_ptr(), 4);
        assert_eq!(buf[0], 0);
    }
}
