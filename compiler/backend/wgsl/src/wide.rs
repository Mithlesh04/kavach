// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A kernel's 64-bit values (spec 15.8): items of `Int`s or `UInt64`s
//! that its atomics change, as `atomic<i64>` or `atomic<u64>`, and the
//! values it makes for them. A kernel that has any says so in its header,
//! `// needs atomics64`, so the runtime runs it only on a GPU with all
//! four 64-bit atomics. Sums and shifts are checked as the CPU checks
//! them; the GPU's panic says what overflowed, not its values.

use crate::expr::Writer;

thread_local! {
    /// Whether a `gpu.run`'s kernel is being written, the only kernel
    /// with 64-bit values: a `map`'s has none (spec 15.1).
    static ALLOWED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Whether 64-bit values may be written now (`prelude::wgsl_type`).
pub(crate) fn allowed() -> bool {
    ALLOWED.with(std::cell::Cell::get)
}

/// Runs `f`, writing a `gpu.run`'s kernel, where 64-bit values may be.
pub(crate) fn in_run<R>(f: impl FnOnce() -> R) -> R {
    let before = ALLOWED.with(|a| a.replace(true));
    let r = f();
    ALLOWED.with(|a| a.set(before));
    r
}

/// The header line of a kernel with 64-bit values.
pub(crate) const NEEDS: &str = "// needs atomics64";

/// Whether the kernel `w` wrote has 64-bit values: a list of them, or
/// one made in its code.
pub(crate) fn used(w: &Writer<'_>) -> bool {
    w.lists.iter().any(|l| crate::kernel::wide(l.item))
        || w.out.contains("i64")
        || w.out.contains("u64")
}

/// The checked sums and shifts of `Int`s (`_l`) and `UInt64`s (`_lu`),
/// each stopping the item with a panic of its own, coded as `Writer`'s.
pub(crate) fn helpers(w: &mut Writer<'_>) -> String {
    let mut code = |message: &str| {
        w.panics.push(format!("integer overflow: {message}"));
        99 + w.panics.len()
    };
    let (shift_i, shift_u) = (
        code("a shift doesn't fit in Int"),
        code("a shift doesn't fit in UInt64"),
    );
    let (add_i, add_u) = (
        code("an atomic add doesn't fit in Int"),
        code("an atomic add doesn't fit in UInt64"),
    );
    format!(
        "fn add_l(a: i64, b: i64, line: u32) -> i64 {{ let r = a + b; if (((a ^ r) & (b ^ r)) < 0li) {{ halt({add_i}u, 0u, 0u, line); }} return r; }}
fn add_lu(a: u64, b: u64, line: u32) -> u64 {{ let r = a + b; if (r < a) {{ halt({add_u}u, 0u, 0u, line); }} return r; }}
fn shl_l(a: i64, n: i64, line: u32) -> i64 {{
    if (n < 0li || n > 63li) {{ halt({shift_i}u, 0u, 0u, line); return 0li; }}
    let r = a << u32(n);
    if ((r >> u32(n)) != a) {{ halt({shift_i}u, 0u, 0u, line); return 0li; }}
    return r;
}}
fn shr_l(a: i64, n: i64, line: u32) -> i64 {{
    if (n < 0li || n > 63li) {{ halt({shift_i}u, 0u, 0u, line); return 0li; }}
    return a >> u32(n);
}}
fn shl_lu(a: u64, n: u64, line: u32) -> u64 {{
    if (n > 63lu) {{ halt({shift_u}u, 0u, 0u, line); return 0lu; }}
    let r = a << u32(n);
    if ((r >> u32(n)) != a) {{ halt({shift_u}u, 0u, 0u, line); return 0lu; }}
    return r;
}}
fn shr_lu(a: u64, n: u64, line: u32) -> u64 {{
    if (n > 63lu) {{ halt({shift_u}u, 0u, 0u, line); return 0lu; }}
    return a >> u32(n);
}}
"
    )
}
