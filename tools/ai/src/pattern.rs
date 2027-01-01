// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What `find` and `output --find` look for: a text, or a pattern (spec
//! 13.2).

use regex::{Regex, RegexBuilder};

/// What is looked for, whatever its case.
pub struct Wanted {
    text: String,
    /// When the text has a sign that only patterns use, as `^total|sum$`.
    pattern: Option<Regex>,
}

impl Wanted {
    /// A text that is no right pattern, as `f(x) + [`, is only a text.
    pub fn new(text: &str) -> Wanted {
        let signs = ['^', '$', '|', '\\', '[', '*', '+'];
        let pattern =
            (text.contains(signs)).then(|| RegexBuilder::new(text).case_insensitive(true).build());
        Wanted {
            text: text.to_lowercase(),
            pattern: pattern.and_then(Result::ok),
        }
    }

    pub fn is_pattern(&self) -> bool {
        self.pattern.is_some()
    }

    /// Whether `line` has the text, or a part the pattern fits.
    pub fn is_in(&self, line: &str) -> bool {
        line.to_lowercase().contains(&self.text)
            || self.pattern.as_ref().is_some_and(|p| p.is_match(line))
    }
}
