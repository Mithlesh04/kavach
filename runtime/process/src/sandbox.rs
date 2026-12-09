// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The sandbox a plugin's host program locks itself into (spec 8.10,
//! decision 0219), in two steps: `process` on the program's first thread,
//! before it starts the thread that serves the plugin, and `thread` on
//! that thread, before it reads anything the game sent. After both, the
//! process can't open a file, a socket or another program. Each system's
//! calls are its own file; on a system without them, both refuse, and the
//! plugin isn't loaded.

#[cfg(target_os = "linux")]
#[path = "sandbox_linux.rs"]
mod system;

/// Memory the interpreter may hold beyond the plugin's own budget: its
/// code, its stacks and the program it checked.
pub const MARGIN: u64 = 512 << 20;

/// The first step, on the first thread: limits on memory, files and
/// core dumps, no new privileges, and no file access where the kernel
/// can say so. `memory` is the plugin's budget in bytes.
pub fn process(memory: u64) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    return system::process(memory.saturating_add(MARGIN));
    #[cfg(not(target_os = "linux"))]
    {
        let _ = memory;
        Err(unsupported())
    }
}

/// The last step, on the thread that serves the plugin: no more
/// processes or threads, and only the system calls the interpreter needs,
/// for every thread of the process.
pub fn thread() -> Result<(), String> {
    #[cfg(target_os = "linux")]
    return system::thread();
    #[cfg(not(target_os = "linux"))]
    Err(unsupported())
}

#[cfg(not(target_os = "linux"))]
fn unsupported() -> String {
    "this system can't sandbox a plugin yet (spec 8.10)".to_string()
}
