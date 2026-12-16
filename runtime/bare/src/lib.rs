// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The run-time library of programs built for a board (spec 10.19,
//! decision 0222): printing, panics and tasks, with no heap and no
//! operating system. Built for each board's target as a static library
//! with no `std`; on the development machine only its tests run.
//!
//! `unsafe` code is allowed in this crate (decision 0222): calling the
//! board's C functions, the exported symbols (unsafe to export in Rust
//! 2024), reading the program's text by address, and switching task
//! stacks. Each use has a `SAFETY:` comment.

#![cfg_attr(target_os = "none", no_std)]
#![allow(unsafe_code)]

/// A panic's message without its values: the file every other system uses.
#[path = "../../core/src/secret_text.rs"]
pub mod secret_text;
pub mod show;
#[cfg(target_os = "none")]
mod text;
pub mod text_read;

#[cfg(target_os = "none")]
mod exports;
#[cfg(all(target_os = "none", target_arch = "arm"))]
mod tasks;

/// A panic inside this library itself: a bug in Kavach.
#[cfg(target_os = "none")]
#[panic_handler]
fn on_panic(_: &core::panic::PanicInfo) -> ! {
    exports::write(b"panic: inside Kavach's board runtime: please report it\n");
    exports::halt(101)
}
