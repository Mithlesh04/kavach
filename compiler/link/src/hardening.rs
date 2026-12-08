// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The cheap exploit mitigations every program and library is linked
//! with, with no setting (spec 10.17, decision 0194): ASLR, DEP and, on
//! Linux, full RELRO. The objects both backends make can load at any
//! address already: position-independent on Linux (Cranelift's `is_pic`,
//! LLVM's `-relocation-model=pic`), moved through the base relocations
//! `/DYNAMICBASE` keeps on Windows.

/// The linker options for an executable.
pub(crate) const PROGRAM: &[&str] = if cfg!(windows) {
    WINDOWS
} else if cfg!(target_os = "linux") {
    &["-pie", "-Wl,-z,relro,-z,now", "-Wl,-z,noexecstack"]
} else {
    // macOS's linker makes a position-independent program with a stack
    // that can't run as code by default, and has no RELRO.
    &[]
};

/// The linker options for a shared library: an executable's, but not
/// `-pie`, as a shared library is position-independent already.
pub(crate) const LIBRARY: &[&str] = if cfg!(windows) {
    WINDOWS
} else if cfg!(target_os = "linux") {
    &["-Wl,-z,relro,-z,now", "-Wl,-z,noexecstack"]
} else {
    &[]
};

/// ASLR, with 64-bit addresses, and DEP. The MSVC linker sets them by
/// default; naming them keeps them on whatever its defaults become.
const WINDOWS: &[&str] = &["/DYNAMICBASE", "/HIGHENTROPYVA", "/NXCOMPAT"];

#[cfg(test)]
mod tests {
    use super::{LIBRARY, PROGRAM};

    /// A library gets every mitigation a program gets but `-pie`.
    #[test]
    fn a_library_gets_a_programs_mitigations_but_pie() {
        let program: Vec<_> = PROGRAM.iter().filter(|f| **f != "-pie").collect();
        assert_eq!(program, LIBRARY.iter().collect::<Vec<_>>());
    }

    /// Each system names ASLR, DEP and, on Linux, full RELRO.
    #[test]
    fn each_system_names_its_mitigations() {
        let wanted: &[&str] = if cfg!(windows) {
            &["/DYNAMICBASE", "/HIGHENTROPYVA", "/NXCOMPAT"]
        } else if cfg!(target_os = "linux") {
            &["-pie", "relro", "now", "noexecstack"]
        } else {
            &[]
        };
        for w in wanted {
            assert!(PROGRAM.iter().any(|f| f.contains(w)), "{w}: {PROGRAM:?}");
        }
    }
}
