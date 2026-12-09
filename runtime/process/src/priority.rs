// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A thread's priority (`tasks.set_priority`, spec 9.9): a request to the
//! system for the calling thread, which it may refuse.

/// Asks the system to run the calling thread at `level`: 0 low, 1 normal,
/// 2 high. Whether it did; where it refuses, nothing changes.
pub fn set_this_thread(level: i64) -> bool {
    imp::set(level)
}

#[cfg(target_os = "linux")]
mod imp {
    #![allow(unsafe_code)]

    /// The thread's nice value for each level.
    pub(super) fn nice(level: i64) -> i32 {
        match level {
            0 => 10,
            2 => -10,
            _ => 0,
        }
    }

    pub(super) fn set(level: i64) -> bool {
        // SAFETY: `gettid` takes nothing and gives this thread's id;
        // `setpriority` takes only numbers and, on Linux, changes only the
        // nice value of the thread named, this one.
        unsafe {
            let tid = libc::syscall(libc::SYS_gettid) as libc::id_t;
            libc::setpriority(libc::PRIO_PROCESS, tid, nice(level)) == 0
        }
    }

    /// The calling thread's nice value, for the tests.
    #[cfg(test)]
    pub(super) fn get() -> i32 {
        // SAFETY: as in `set`; `getpriority` only reads.
        unsafe {
            let tid = libc::syscall(libc::SYS_gettid) as libc::id_t;
            libc::getpriority(libc::PRIO_PROCESS, tid)
        }
    }
}

#[cfg(windows)]
mod imp {
    #![allow(unsafe_code)]

    use windows_sys::Win32::System::Threading::{
        GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_HIGHEST, THREAD_PRIORITY_LOWEST,
        THREAD_PRIORITY_NORMAL,
    };

    pub(super) fn set(level: i64) -> bool {
        let p = match level {
            0 => THREAD_PRIORITY_LOWEST,
            2 => THREAD_PRIORITY_HIGHEST,
            _ => THREAD_PRIORITY_NORMAL,
        };
        // SAFETY: `GetCurrentThread` gives a pseudo-handle for this thread,
        // which needs no closing; `SetThreadPriority` only uses it.
        unsafe { SetThreadPriority(GetCurrentThread(), p) != 0 }
    }
}

#[cfg(not(any(target_os = "linux", windows)))]
mod imp {
    pub(super) fn set(_level: i64) -> bool {
        false
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::imp;

    /// Lowering is always allowed; raising only with the permission
    /// (root in the build container has it), and then it takes.
    #[test]
    fn levels_are_nice_values_of_this_thread() {
        std::thread::spawn(|| {
            if super::set_this_thread(2) {
                assert_eq!(imp::get(), -10);
                assert!(super::set_this_thread(1));
                assert_eq!(imp::get(), 0);
            }
            assert!(super::set_this_thread(0));
            assert_eq!(imp::get(), 10);
            // A refused raise keeps the value.
            if !super::set_this_thread(2) {
                assert_eq!(imp::get(), 10);
            }
        })
        .join()
        .unwrap();
    }

    #[test]
    fn other_threads_keep_theirs() {
        let before = imp::get();
        std::thread::spawn(|| assert!(super::set_this_thread(0)))
            .join()
            .unwrap();
        assert_eq!(imp::get(), before);
        assert_eq!(imp::nice(1), 0);
    }
}
