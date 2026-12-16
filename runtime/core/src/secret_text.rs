// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A panic's message without its values, for a panic about a secret
//! (spec 8.7): `77317731 doesn't fit in Int8` becomes `<secret> doesn't
//! fit in Int8`. The interpreter and native code show the same messages,
//! so both hide them here; the board's runtime includes this file too, so
//! it uses `core` alone.

use core::fmt::{Result, Write};

/// What a secret shows as (spec 2.11).
const SECRET: &str = "<secret>";

/// Messages whose changing part is the program's own text, or a place in
/// a run's journal, which holds no secrets (spec 10.18).
const OWN_TEXT: [&str; 5] = [
    "contract failed: ",
    "assertion failed: ",
    "invariant of ",
    "the replay can't go on ",
    "the replay differs from the journal ",
];

const OPERATORS: [&str; 8] = [" + ", " - ", " * ", " / ", " % ", " ** ", " << ", " >> "];

/// Writes `message` to `out` with every value in it as `<secret>`.
pub fn hide_values(message: &str, out: &mut dyn Write) -> Result {
    if OWN_TEXT.iter().any(|t| message.starts_with(t)) {
        return out.write_str(message);
    }
    if let Some(at) = message.rfind(" doesn't fit in ") {
        let (values, rest) = message.split_at(at);
        let kind = values.find(": ").map_or(0, |i| i + 2);
        let overflow = values[..kind].ends_with("overflow: ");
        let (kind, values) = values.split_at(if overflow { kind } else { 0 });
        out.write_str(kind)?;
        operands(values, out)?;
        return out.write_str(rest);
    }
    let key = "the dict has no key `";
    if message.starts_with(key) {
        return write!(out, "{key}{SECRET}`");
    }
    other(message, out)
}

/// `5 * 7`, `-(5)` or one value, each number hidden.
fn operands(values: &str, out: &mut dyn Write) -> Result {
    if values.starts_with("-(") {
        return write!(out, "-({SECRET})");
    }
    let total = "the total of ";
    if values.starts_with(total) {
        return write!(out, "{total}{SECRET}");
    }
    match OPERATORS.iter().find(|op| values.contains(**op)) {
        Some(op) => write!(out, "{SECRET}{op}{SECRET}"),
        None => out.write_str(SECRET),
    }
}

/// Any other message: its numbers and its quoted texts are values. Its
/// words, types (`String<max: 5>`), code in backticks and `(spec 4.9)`
/// are the compiler's.
fn other(message: &str, out: &mut dyn Write) -> Result {
    let mut rest = message;
    let mut before = ' ';
    while let Some(c) = rest.chars().next() {
        let word = before.is_alphanumeric() || before == '_';
        let number = rest.strip_prefix('-').unwrap_or(rest);
        let (kept, len) = if !word && number.starts_with(|c: char| c.is_ascii_digit()) {
            (false, number_len(rest))
        } else if !word && rest.starts_with("inf") {
            (false, 3)
        } else if !word && (c == '"' || c == '\'') {
            // To the last quote: the text itself may hold some.
            let end = rest.rfind(c).filter(|end| *end > 0);
            (false, end.map_or(rest.len(), |end| end + 1))
        } else if c == '`' {
            (true, rest[1..].find('`').map_or(rest.len(), |end| end + 2))
        } else if word && c == '<' {
            (true, rest.find('>').map_or(rest.len(), |end| end + 1))
        } else if rest.starts_with("(spec ") {
            (true, rest.find(')').map_or(rest.len(), |end| end + 1))
        } else {
            (true, c.len_utf8())
        };
        let (part, after) = rest.split_at(len);
        out.write_str(if kept { part } else { SECRET })?;
        before = part.chars().next_back().unwrap_or(' ');
        rest = after;
        // `1 item` and `2 items` alike: the word gives no count away.
        let one = [" item", " byte", " character"];
        if let Some(word) = one.iter().find(|w| !kept && rest.ends_with(*w))
            && rest.len() == word.len()
        {
            return write!(out, "{word}s");
        }
    }
    Ok(())
}

/// The length of the number `text` starts with: `12`, `-0.5`, `1e-7`.
fn number_len(text: &str) -> usize {
    let mut end = 1;
    let bytes = text.as_bytes();
    while let Some(b) = bytes.get(end) {
        let next = bytes.get(end + 1).is_some_and(u8::is_ascii_digit);
        let more = match b {
            b'0'..=b'9' => true,
            b'.' => next,
            b'e' => next || bytes.get(end + 1) == Some(&b'-'),
            b'-' => bytes[end - 1] == b'e' && next,
            _ => false,
        };
        if !more {
            break;
        }
        end += 1;
    }
    end
}

#[cfg(test)]
mod tests {
    use super::hide_values;

    fn hidden(message: &str) -> String {
        let mut out = String::new();
        hide_values(message, &mut out).expect("text takes any text");
        out
    }

    #[test]
    fn a_message_keeps_its_kind_and_loses_its_values() {
        let cases = [
            (
                "77317731 doesn't fit in Int8",
                "<secret> doesn't fit in Int8",
            ),
            ("é doesn't fit in UInt8", "<secret> doesn't fit in UInt8"),
            (
                "-1.5e-7 doesn't fit in Decimal",
                "<secret> doesn't fit in Decimal",
            ),
            (
                "integer overflow: 7731 * -2 doesn't fit in Int<bits: 128>",
                "integer overflow: <secret> * <secret> doesn't fit in Int<bits: 128>",
            ),
            (
                "integer overflow: -(-128) doesn't fit in Int8",
                "integer overflow: -(<secret>) doesn't fit in Int8",
            ),
            (
                "decimal overflow: 1.5 ** 99 doesn't fit in Decimal<places: 2>",
                "decimal overflow: <secret> ** <secret> doesn't fit in Decimal<places: 2>",
            ),
            (
                "index -5 is out of range: the list has 3 items",
                "index <secret> is out of range: the list has <secret> items",
            ),
            (
                "index 5 is out of range: the list has 1 item",
                "index <secret> is out of range: the list has <secret> items",
            ),
            (
                "2 ** -1: a whole number to a negative power isn't whole; use floats",
                "<secret> ** <secret>: a whole number to a negative power isn't whole; use floats",
            ),
            (
                "text of 12 bytes doesn't fit String<max: 5>",
                "text of <secret> bytes doesn't fit String<max: 5>",
            ),
            (
                "the dict has no key `a ` b`",
                "the dict has no key `<secret>`",
            ),
            (
                "a loop runs on at least one core, but the count is -3 (spec 4.9)",
                "a loop runs on at least one core, but the count is <secret> (spec 4.9)",
            ),
            (
                "no month \"MARK-7731 \"x\"\" here",
                "no month <secret> here",
            ),
            ("no month \"é", "no month <secret>"),
            (
                "NaN watch: inf - inf gives NaN",
                "NaN watch: <secret> - <secret> gives NaN",
            ),
        ];
        for (shown, want) in cases {
            assert_eq!(hidden(shown), want);
        }
    }

    #[test]
    fn a_message_with_no_value_stays() {
        for message in [
            "division by zero",
            "`put` into a closed channel",
            "contract failed: require amount > 100",
            "assertion failed: pin == 5 (left: <secret>, right: 5)",
            "invariant of `Percent` failed: value <= 100",
            "the replay can't go on at answer 5 of the journal run.journal",
            "the replay differs from the journal run.journal at answer 1: \
             the journal has `time.now_ms()` there, but the program asks `env(\"HOME\")`",
            "stack overflow: calls are nested too deeply (spec 3.8)",
        ] {
            assert_eq!(hidden(message), message);
        }
    }
}
