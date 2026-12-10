// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `select { … }` (spec 9.10): each arm's wait is read where the `select`
//! is; the names its pattern binds are seen only by that arm's body, and
//! can't change, as a `match` arm's can't (spec 4.4).

use crate::resolver::Resolver;
use kavach_ast::{SelectArm, SelectWait};

impl Resolver {
    pub(crate) fn select(&mut self, arms: &[SelectArm]) {
        for arm in arms {
            match &arm.wait {
                SelectWait::Call { call, .. } => self.expr(call),
                SelectWait::After(d) => self.expr(d),
                SelectWait::Else => {}
            }
        }
        for arm in arms {
            self.push();
            if let SelectWait::Call {
                pattern: Some(p), ..
            } = &arm.wait
            {
                let first = self.res.defs.len();
                self.pattern(p, false);
                self.taken.extend(first..self.res.defs.len());
            }
            self.expr(&arm.body);
            self.pop();
        }
    }
}
