// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A value a failed contract shows (spec 7.4), as the interpreter and
//! native code both write it: on one line, so a text can't add lines of
//! its own to a log, and cut when it is long.

/// The most characters of a value that are shown.
const MOST: usize = 200;

/// `text`, a value as `print` writes it, in `quote`s when it is a text or
/// a character.
pub fn contract_value(text: &str, quote: Option<char>) -> String {
    let cut = text.char_indices().nth(MOST).map(|(at, _)| at);
    let kept = &text[..cut.unwrap_or(text.len())];
    let mut shown = match quote {
        Some(quote) => crate::quoted(kept, quote),
        None => kept.replace('\r', "\\r").replace('\n', "\\n"),
    };
    if cut.is_some() {
        shown.push('…');
    }
    shown
}

#[cfg(test)]
mod tests {
    use super::contract_value;

    #[test]
    fn a_value_is_one_short_line() {
        assert_eq!(contract_value("80", None), "80");
        assert_eq!(contract_value("soda", Some('"')), "\"soda\"");
        for quote in [None, Some('"')] {
            let shown = contract_value("a\r\npanic: forged", quote);
            assert_eq!(shown.lines().count(), 1, "{shown}");
        }
        let long = "é".repeat(5_000);
        let shown = contract_value(&long, Some('"'));
        assert_eq!(shown.chars().count(), 203, "200, two quotes and `…`");
    }
}
