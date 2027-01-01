// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach` starts faster on Windows when the system's libraries for
//! windows, sound, video and the like are loaded when a program first uses
//! them: most commands use none (spec 13.13).

const LATER: [&str; 28] = [
    "advapi32",
    "cfgmgr32",
    "combase",
    "comctl32",
    "crypt32",
    "dwmapi",
    "dxgi",
    "gdi32",
    "imm32",
    "iphlpapi",
    "mfplat",
    "mmdevapi",
    "netapi32",
    "ole32",
    "oleaut32",
    "opengl32",
    "pdh",
    "psapi",
    "secur32",
    "setupapi",
    "shell32",
    "uiautomationcore",
    "user32",
    "userenv",
    "uxtheme",
    "winmm",
    "ws2_32",
    "mswsock",
];

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let target = |key: &str| std::env::var(key).unwrap_or_default();
    if target("CARGO_CFG_TARGET_ENV") != "msvc" {
        return;
    }
    for name in LATER {
        println!("cargo:rustc-link-arg-bins=/DELAYLOAD:{name}.dll");
    }
    println!("cargo:rustc-link-arg-bins=delayimp.lib");
}
