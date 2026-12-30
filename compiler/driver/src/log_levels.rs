// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The keys of `[log.levels]` in `kavach.toml` that name nothing in the
//! program (spec 14.12): a misspelled one would set no level, silently.

use crate::{Message, Severity};
use kavach_ast::{Code, Span};
use kavach_resolver::{DefKind, Resolution};

/// A warning, at the start of the program's main file, for each of `keys`
/// that is no module and no type of the program. Its files are all here,
/// whichever one was asked for.
pub(crate) fn check(keys: &[String], res: &Resolution) -> Vec<Message> {
    let named = |key: &String| {
        res.modules.iter().any(|m| m.name == *key)
            || crate::std_module_names().contains(key)
            || (res.defs.iter()).any(|d| d.kind == DefKind::Type && d.name == *key)
    };
    (keys.iter())
        .filter(|key| !named(key))
        .map(|key| Message {
            severity: Severity::Warning,
            code: Code::Settings.as_str(),
            text: format!(
                "`{key}` in `[log.levels]` of `kavach.toml` names no module and no event type of this program, so it sets no level: write a module as `use` does, `shop.billing`, or an event type's name (spec 14.12)"
            ),
            span: Span::new(0, 0),
        })
        .collect()
}
