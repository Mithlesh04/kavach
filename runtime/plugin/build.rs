// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The host leaves out every function it never calls, in every build:
//! on Windows it runs with `win32k` calls off, so it must not load
//! `user32.dll` or `gdi32.dll`, which only unused code names.

fn main() {
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        println!("cargo:rustc-link-arg-bins=/OPT:REF");
    }
}
