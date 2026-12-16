// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A case a `match` misses (`coverage.rs`), named as an arm for it is
//! written: `Box.Full(s: Shape.Square(..))`, `(true, false)`.

/// What a `match` misses when no list of cases can name it.
pub(crate) const OTHER: &str = "every other value";

/// The values a `match` misses, of one part of what it matches.
#[derive(Clone, Debug)]
pub(crate) enum Missed {
    /// Every value.
    Any,
    /// Values no pattern in the `match` names, such as the other numbers.
    Other,
    /// One value or member: `none`, `true`, `String`.
    Word(String),
    /// A present value of an optional.
    Present(Box<Missed>),
    /// An error of a call that can fail.
    Err(Box<Missed>),
    Tuple(Vec<Missed>),
    /// A variant, or a `record`, by name, and what is missed of each field.
    Fields {
        name: String,
        parts: Vec<(String, Missed)>,
        record: bool,
    },
}

/// Each of `missed` as a message names it, once.
pub(crate) fn texts(missed: &[Missed]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for m in missed {
        let text = match text(m, true) {
            Some(t) if t != "_" => t,
            _ => OTHER.to_string(),
        };
        if !out.contains(&text) {
            out.push(text);
        }
    }
    out
}

/// `m` as a pattern, `_` for every value; `None` when no pattern names it.
/// `top` for the value matched itself, not a part of it.
fn text(m: &Missed, top: bool) -> Option<String> {
    Some(match m {
        Missed::Any => "_".to_string(),
        Missed::Other => return None,
        Missed::Word(w) => w.clone(),
        Missed::Present(inner) => match text(inner, top).filter(|t| t != "_") {
            Some(t) => t,
            None if top => "a present value (`value => …`)".to_string(),
            None => return None,
        },
        Missed::Err(inner) => {
            let inner = text(inner, true).filter(|t| t != "_");
            format!("err({})", inner.as_deref().unwrap_or("…"))
        }
        Missed::Tuple(parts) => {
            let parts: Vec<String> = (parts.iter())
                .map(|p| text(p, false))
                .collect::<Option<_>>()?;
            match parts.iter().all(|p| p == "_") {
                true => "_".to_string(),
                false => format!("({})", parts.join(", ")),
            }
        }
        Missed::Fields {
            name,
            parts,
            record,
        } => {
            let shown: Vec<String> = (parts.iter())
                .filter_map(|(field, p)| {
                    let p = text(p, false).filter(|t| t != "_")?;
                    Some(format!("{field}: {p}"))
                })
                .collect();
            match (shown.is_empty(), record) {
                (false, _) => format!("{name}({})", shown.join(", ")),
                (true, true) if parts.iter().any(|(_, p)| text(p, false).is_none()) => return None,
                (true, true) => "_".to_string(),
                (true, false) if top || parts.is_empty() => name.clone(),
                (true, false) => format!("{name}(..)"),
            }
        }
    })
}
