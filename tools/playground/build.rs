// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The engine's memory in WebAssembly (decision 0170): at most 512 MB,
//! so a program that grows forever ends with an out-of-memory message,
//! not a crashed tab; and a 16 MB stack, as the program runs on the
//! engine's own thread; and no symbol names, a megabyte of the
//! download. Only for this binary, only for WebAssembly.

fn main() {
    let family = std::env::var("CARGO_CFG_TARGET_FAMILY").unwrap_or_default();
    if family.split(',').any(|f| f == "wasm") {
        println!(
            "cargo:rustc-link-arg-bins=--max-memory={}",
            512 * 1024 * 1024
        );
        println!(
            "cargo:rustc-link-arg-bins=-zstack-size={}",
            16 * 1024 * 1024
        );
        // No function names and no debug sections: a smaller download.
        println!("cargo:rustc-link-arg-bins=--strip-all");
    }
}
