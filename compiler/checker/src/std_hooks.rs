// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The functions the standard library's Kavach code is built on (spec
//! 14.1): `process.start_id`, `window.open_id`, `log.metric_id` and the
//! others ending in `_id`, and `log.trace_id_text` and
//! `log.traceparent_text`. Only the standard library may call them.

use crate::checker::Checker;
use kavach_ast::{Code, Span};

impl Checker<'_> {
    /// Refuses `module.name`, a hook of the standard library, outside it.
    pub(crate) fn std_hook_place(&mut self, module: &str, name: &str, span: Span) {
        let hook = name.ends_with("_id")
            || (module == "log" && matches!(name, "trace_id_text" | "traceparent_text"));
        let file = &self.res.modules[self.res.module_at(span.start)].name;
        if hook && !file.starts_with("std.") {
            self.error(
                span,
                Code::WrongPlace,
                format!("`{module}.{name}` is for the standard library only: call the `std.{module}` functions built on it (spec 14.1)"),
            );
        }
    }
}
