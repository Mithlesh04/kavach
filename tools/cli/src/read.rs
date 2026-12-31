// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach read` and `kavach count` (spec 13.13): parts of a program,
//! named by place.

use std::process::ExitCode;

pub(crate) fn read(asked: &[&str]) -> ExitCode {
    crate::context::answer(kavach_ai::files(None).and_then(|f| kavach_ai::read(&f, asked)))
}

pub(crate) fn count(asked: &[&str]) -> ExitCode {
    crate::context::answer(kavach_ai::files(None).and_then(|f| kavach_ai::count(&f, asked)))
}
