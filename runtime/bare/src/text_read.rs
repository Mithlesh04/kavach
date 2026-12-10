// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Reading text kept by value (spec 10.19), on its UTF-8 bytes in place,
//! with no heap: the same answers every other system gives
//! (`kavach_runtime_core`). Positions count characters, as `len` does.

/// Whether `b` starts a character (isn't a continuation byte).
fn starts(b: u8) -> bool {
    b & 0xC0 != 0x80
}

/// How many characters the text has (`s.len()`).
pub fn chars(text: &[u8]) -> usize {
    text.iter().filter(|b| starts(**b)).count()
}

/// The byte where character `k` starts, `k` clamped to the text: 0
/// before it, the text's length past it (`s[a:b]`).
pub fn offset(text: &[u8], k: i64) -> usize {
    let mut seen = 0;
    for (i, b) in text.iter().enumerate() {
        if starts(*b) {
            if seen >= k {
                return i;
            }
            seen += 1;
        }
    }
    text.len()
}

/// How many bytes the character starting at byte `at` takes.
pub fn width(text: &[u8], at: usize) -> usize {
    let n = match text.get(at) {
        None => return 1,
        Some(b) if *b < 0x80 => 1,
        Some(b) if *b >> 5 == 6 => 2,
        Some(b) if *b >> 4 == 14 => 3,
        Some(_) => 4,
    };
    n.min(text.len() - at)
}

/// The character starting at byte `at`.
pub fn char_at(text: &[u8], at: usize) -> char {
    let bytes = text.get(at..at + width(text, at)).unwrap_or(&[]);
    let s = core::str::from_utf8(bytes).unwrap_or("\u{fffd}");
    s.chars().next().unwrap_or('\u{fffd}')
}

/// Whether `part` is at the start of `text` (`kind` 0), at its end (1),
/// or anywhere in it (2). An empty `part` is everywhere.
pub fn has(kind: i64, text: &[u8], part: &[u8]) -> bool {
    match kind {
        0 => text.starts_with(part),
        1 => text.ends_with(part),
        _ => part.is_empty() || text.windows(part.len()).any(|w| w == part),
    }
}

/// `text` between `"`s, as text inside a record or a collection prints
/// (spec 1.11, `kavach_runtime_core::print::quoted`), given to `out` a
/// piece at a time.
pub fn quoted(text: &str, out: &mut dyn FnMut(&[u8])) {
    use core::fmt::Write;
    out(b"\"");
    let mut plain = 0;
    for (i, c) in text.char_indices() {
        let escape: &[u8] = match c {
            '\\' => b"\\\\",
            '\n' => b"\\n",
            '\r' => b"\\r",
            '\t' => b"\\t",
            '"' => b"\\\"",
            c if c.is_control() || invisible(c) => b"",
            _ => continue,
        };
        out(&text.as_bytes()[plain..i]);
        plain = i + c.len_utf8();
        if escape.is_empty() {
            let mut line = crate::show::Line::default();
            let _ = write!(line, "\\u{{{:x}}}", c as u32);
            out(line.as_bytes());
        } else {
            out(escape);
        }
    }
    out(&text.as_bytes()[plain..]);
    out(b"\"");
}

/// Whether `c` is a format character that shows nothing, as
/// `kavach_runtime_core::print` has them.
fn invisible(c: char) -> bool {
    matches!(
        c as u32,
        0xAD | 0x61C | 0x180E | 0x200B..=0x200F | 0x202A..=0x202E | 0x2060..=0x2064
            | 0x2066..=0x206F | 0xFEFF | 0xFFF9..=0xFFFB | 0xE0001 | 0xE0020..=0xE007F
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXTS: &[&str] = &[
        "",
        "a",
        "pump",
        "naïve café",
        "क्ष",
        "a\tb\"c\\\n",
        "x\u{200b}y\u{1}",
    ];

    #[test]
    fn counts_and_cuts_as_every_other_system() {
        for t in TEXTS {
            let b = t.as_bytes();
            assert_eq!(chars(b), t.chars().count(), "{t:?}");
            for start in -2..8 {
                for end in -2..8 {
                    let want = kavach_runtime_core::slices::text_range(t, start, end);
                    let (a, z) = (offset(b, start), offset(b, end));
                    assert_eq!(&b[a..z.max(a)], want.as_bytes(), "{t:?}[{start}:{end}]");
                }
            }
            let mut at = 0;
            let mut seen = Vec::new();
            while at < b.len() {
                seen.push(char_at(b, at));
                at += width(b, at);
            }
            assert_eq!(seen, t.chars().collect::<Vec<_>>(), "{t:?}");
        }
    }

    #[test]
    fn finds_and_quotes_as_every_other_system() {
        for t in TEXTS {
            for p in ["", "a", "é", "pu", "mp", "z"] {
                let (b, q) = (t.as_bytes(), p.as_bytes());
                assert_eq!(has(0, b, q), t.starts_with(p));
                assert_eq!(has(1, b, q), t.ends_with(p));
                assert_eq!(has(2, b, q), t.contains(p));
            }
            let mut got = Vec::new();
            quoted(t, &mut |bytes| got.extend_from_slice(bytes));
            let want = kavach_runtime_core::quoted(t, '"');
            assert_eq!(String::from_utf8(got).unwrap(), want);
        }
    }
}
