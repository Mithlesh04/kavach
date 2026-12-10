// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The check that a run asking for the GPU reached it: with
//! `KAVACH_GPU=on` or `check`, the first GPU work no GPU takes says so on
//! standard error (spec 15.2), and a test meant for the GPU fails on it.
//! A software GPU will do (Mesa's lavapipe on Linux).

/// `stderr` of a run of `what`, once it doesn't say its GPU work went to
/// the CPU.
pub fn checked(what: &str, stderr: String) -> String {
    assert!(
        !stderr.contains("no GPU could take the GPU work"),
        "{what}: GPU work ran on the CPU; this test needs a GPU, a software one will do:\n{stderr}"
    );
    stderr
}
