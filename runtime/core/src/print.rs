// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! How values print (spec 1.11), alike in the interpreter and native
//! code: floats in their shortest exact form, and text between quotes.

/// Shortest form that reads back exactly, always with a `.` or an exponent
/// (spec 1.11): `7.0`, `0.1`, `1e21`.
pub fn format_float(f: f64) -> String {
    let mut out = String::new();
    push_float(&mut out, f);
    out
}

/// Appends `format_float(f)` to `out`.
pub fn push_float(out: &mut String, f: f64) {
    use std::fmt::Write;
    let a = f.abs();
    let start = out.len();
    let written = if f.is_finite() && a != 0.0 && !(1e-5..1e16).contains(&a) {
        write!(out, "{f:e}")
    } else {
        write!(out, "{f}")
    };
    written.expect("writing to a String never fails");
    if f.is_finite() && (a == 0.0 || (1e-5..1e16).contains(&a)) && !out[start..].contains('.') {
        out.push_str(".0");
    }
}

/// A `Float32` as Kavach prints it: the shortest text that reads back as
/// the same `Float32`, in the style of [`format_float`].
pub fn format_float32(f: f32) -> String {
    if !f.is_finite() {
        return f.to_string();
    }
    let a = f.abs();
    if a != 0.0 && !(1e-5..1e16).contains(&a) {
        return format!("{f:e}");
    }
    let s = f.to_string();
    if s.contains('.') { s } else { format!("{s}.0") }
}

/// `text` between `quote`s, as a string or character inside a collection
/// prints (spec 1.11): as written, combining marks too, with only the
/// quote, `\`, line breaks, tabs and characters that are invisible or
/// control the terminal escaped.
pub fn quoted(text: &str, quote: char) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push(quote);
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c == quote => {
                out.push('\\');
                out.push(c);
            }
            c if c.is_control() || invisible(c) => {
                out.push_str(&format!("\\u{{{:x}}}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push(quote);
    out
}

/// Whether `c` is a format character that shows nothing: zero-width
/// spaces and joiners, direction marks, the byte order mark, soft hyphen.
fn invisible(c: char) -> bool {
    matches!(
        c as u32,
        0xAD | 0x61C | 0x180E | 0x200B..=0x200F | 0x202A..=0x202E | 0x2060..=0x2064
            | 0x2066..=0x206F | 0xFEFF | 0xFFF9..=0xFFFB | 0xE0001 | 0xE0020..=0xE007F
    )
}
