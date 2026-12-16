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
