// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Numbers and messages as text, in a buffer on the stack: what a board
//! prints, the same as every other system prints it (spec 1.11).

use core::fmt::Write;

/// Text of at most 96 bytes, kept on the stack. What doesn't fit is
/// left out: no number or message here is that long.
pub struct Line {
    bytes: [u8; 96],
    len: usize,
}

impl Default for Line {
    fn default() -> Self {
        Line {
            bytes: [0; 96],
            len: 0,
        }
    }
}

impl Line {
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes[..self.len]
    }

    pub fn as_str(&self) -> &str {
        core::str::from_utf8(self.as_bytes()).unwrap_or("?")
    }

    pub fn push(&mut self, text: &str) {
        let room = self.bytes.len() - self.len;
        let n = text.len().min(room);
        self.bytes[self.len..self.len + n].copy_from_slice(&text.as_bytes()[..n]);
        self.len += n;
    }
}

impl Write for Line {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        self.push(s);
        Ok(())
    }
}

/// A `Float` as Kavach prints it (`kavach_runtime_core::print`): the
/// shortest text that reads back as the same number, with `.0` on a
/// whole one, and `e` notation outside 1e-5 to 1e16.
pub fn float(out: &mut Line, f: f64) {
    let a = f.abs();
    let start = out.len;
    let finite = f.is_finite();
    if finite && a != 0.0 && !(1e-5..1e16).contains(&a) {
        let _ = write!(out, "{f:e}");
    } else {
        let _ = write!(out, "{f}");
    }
    let plain = finite && (a == 0.0 || (1e-5..1e16).contains(&a));
    if plain && !out.bytes[start..out.len].contains(&b'.') {
        out.push(".0");
    }
}

/// A `Float32` as Kavach prints it (`format_float32`): the shortest text
/// that reads back as the same `Float32`, in the style of [`float`].
pub fn float32(out: &mut Line, f: f32) {
    let a = f.abs();
    let start = out.len;
    if f.is_finite() && a != 0.0 && !(1e-5..1e16).contains(&a) {
        let _ = write!(out, "{f:e}");
        return;
    }
    let _ = write!(out, "{f}");
    if f.is_finite() && !out.bytes[start..out.len].contains(&b'.') {
        out.push(".0");
    }
}

/// The type of a type code (`kavach_kir::TYPE_CODES`): its name, whether
/// it is signed, and its bits; `None` for a code that isn't a number.
pub fn int_type(code: i32) -> (&'static str, bool, u32) {
    match code {
        0 => ("Int8", true, 8),
        1 => ("Int16", true, 16),
        2 => ("Int32", true, 32),
        4 => ("UInt8", false, 8),
        5 => ("UInt16", false, 16),
        6 => ("UInt32", false, 32),
        7 => ("UInt64", false, 64),
        11 => ("Char", false, 32),
        _ => ("Int", true, 64),
    }
}

/// `bits` as a number of type `code`: a `Char` shows as itself.
pub fn int(out: &mut Line, bits: i64, code: i32) {
    let (_, signed, _) = int_type(code);
    if code == 11 {
        let _ = match char::from_u32(bits as u32) {
            Some(c) => write!(out, "{c}"),
            None => write!(out, "{bits}"),
        };
    } else if signed {
        let _ = write!(out, "{bits}");
    } else {
        let _ = write!(out, "{}", bits as u64);
    }
}

/// The smallest and largest number of type `code`.
pub fn range(code: i32) -> (i128, i128) {
    let (_, signed, bits) = int_type(code);
    match signed {
        true => (-(1i128 << (bits - 1)), (1i128 << (bits - 1)) - 1),
        false => (0, (1i128 << bits) - 1),
    }
}

/// `integer overflow: 2147483647 + 1 doesn't fit in Int32`; a shift comes
/// as its first character.
pub fn overflow(op: i32, a: i64, b: i64, code: i32) -> Line {
    let mut out = Line::default();
    out.push("integer overflow: ");
    int(&mut out, a, code);
    match char::from_u32(op as u32).unwrap_or('?') {
        '<' => out.push(" << "),
        '>' => out.push(" >> "),
        c => {
            let _ = write!(out, " {c} ");
        }
    }
    int(&mut out, b, code);
    out.push(" doesn't fit in ");
    out.push(int_type(code).0);
    out
}

/// `integer overflow: -(-128) doesn't fit in Int8`.
pub fn neg_overflow(a: i64, code: i32) -> Line {
    let mut out = Line::default();
    out.push("integer overflow: -(");
    int(&mut out, a, code);
    out.push(") doesn't fit in ");
    out.push(int_type(code).0);
    out
}

/// `300 doesn't fit in UInt8`, of a number of type `from`.
pub fn doesnt_fit(bits: i64, from: i32, to: i32) -> Line {
    let mut out = Line::default();
    int(&mut out, bits, from);
    out.push(" doesn't fit in ");
    out.push(int_type(to).0);
    out
}

/// `index 5 is out of range: the list has 3 items`.
pub fn bad_index(i: i64, n: i64) -> Line {
    let mut out = Line::default();
    let items = if n == 1 { "item" } else { "items" };
    let _ = write!(out, "index {i} is out of range: the list has {n} {items}");
    out
}

/// Set in the line of a panic about a secret (spec 8.7): the compiler's
/// `kavach_kir::SECRET_LINE`.
pub const SECRET_LINE: i32 = 1 << 30;

/// The file and its line of the program's line `line`, from the file
/// table KIR's `Program::path` holds: `first line<TAB>path` per file,
/// or a plain path for a single file.
pub fn location(table: &str, line: i32) -> (&str, i32) {
    let line = line & !SECRET_LINE;
    let mut found = ("?", line);
    for l in table.lines() {
        let mut parts = l.split('\t');
        let (first, path) = match (parts.next(), parts.next()) {
            (Some(n), Some(p)) => (n.parse().unwrap_or(1), p),
            _ => (1, l),
        };
        if first <= line {
            found = (path, line - first + 1);
        }
    }
    found
}

#[cfg(test)]
mod tests;
