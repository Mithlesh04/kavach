// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `{price:.2f}`, Python's and Rust's format after a value in a template:
//! a habit from another language (spec 13.6), refused with the method that
//! writes the same text (spec 14.2).

use crate::Code;
use crate::lexer::{Delim, Lexer};

/// What to write for value `x` with format `spec`, the text after the `:`.
fn kavach_format(x: &str, spec: &str) -> String {
    let digits = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit());
    let (thousands, rest) = match spec.strip_prefix(',') {
        Some(rest) => (true, rest),
        None => (false, spec),
    };
    let places = (rest.strip_prefix('.')).map(|p| p.trim_end_matches('f'));
    match places {
        Some(p) if digits(p) => {
            let mark = if thousands { ", thousands: \",\"" } else { "" };
            return format!("{x}.text(places: {p}{mark})");
        }
        None if thousands && rest.is_empty() => return format!("{x}.text(thousands: \",\")"),
        _ => {}
    }
    match spec.strip_prefix('>').or(spec.strip_prefix('<')) {
        Some(width) if digits(width) => {
            let side = if spec.starts_with('>') {
                "left"
            } else {
                "right"
            };
            format!("String({x}).pad_{side}({width})")
        }
        _ => format!("{x}.text(places: 2)"),
    }
}

impl Lexer<'_> {
    /// At a `:` right after a template's value: refuses the format there,
    /// and reads on at the `}`. Whether it was one.
    pub(crate) fn format_habit(&mut self, start: usize) -> bool {
        let Some((Delim::Interp(_), open)) = self.delims.last() else {
            return false;
        };
        let value = self.src[open + 1..start].trim();
        let spec = self.src[start + 1..].split('}').next().unwrap_or_default();
        let format = |c: char| c.is_ascii_alphanumeric() || "<>^+-,.#%?_".contains(c);
        if value.is_empty() || value.ends_with('"') || spec.is_empty() || !spec.chars().all(format)
        {
            return false;
        }
        let message = format!(
            "a template has no format after a `:`: call a method for it, as in `{{{}}}` (spec 14.2)",
            kavach_format(value, spec)
        );
        self.pos = start + 1 + spec.len();
        self.error(start, self.pos, Code::NotKavach, message);
        true
    }
}
