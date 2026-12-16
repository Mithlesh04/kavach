// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What a name may be (spec 1.5, 1.6).

use crate::Keyword;
use crate::lexer::{is_ident_continue, is_ident_start};

/// Whether `text` can be a name: letters, digits and `_`, not a digit
/// first, and no keyword.
pub fn is_name(text: &str) -> bool {
    text.starts_with(is_ident_start)
        && text.chars().all(is_ident_continue)
        && Keyword::lookup(text).is_none()
}

/// `word`, which starts with a digit, as a name that doesn't: `place_2nd`
/// for `2nd_place`, and `n2nd` for `2nd`.
pub fn letter_first(word: &str) -> String {
    let parts: Vec<&str> = word.split('_').filter(|p| !p.is_empty()).collect();
    match parts.as_slice() {
        [first, rest @ ..] if rest.iter().any(|r| !r.starts_with(char::is_numeric)) => {
            format!("{}_{first}", rest.join("_"))
        }
        _ => format!("n{word}"),
    }
}
