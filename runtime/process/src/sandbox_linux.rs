// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The plugin host's sandbox on Linux (decision 0219): resource limits,
//! `no_new_privs`, Landlock where the kernel has it, and a seccomp-bpf
//! filter, written here as a table, that lets through only what the
//! interpreter needs on its pipes. Every `unsafe` call has its reason.
#![allow(unsafe_code)]

use libc::{c_long, c_ulong};

/// The first step: limits, no new privileges, Landlock.
pub(super) fn process(address_space: u64) -> Result<(), String> {
    limit(libc::RLIMIT_AS, address_space)?;
    limit(libc::RLIMIT_FSIZE, 0)?;
    limit(libc::RLIMIT_CORE, 0)?;
    limit(libc::RLIMIT_NOFILE, 16)?;
    // SAFETY: `prctl(PR_SET_NO_NEW_PRIVS, 1)` takes only numbers and
    // changes only this thread and the threads it starts.
    let set = unsafe { libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1 as c_ulong, 0, 0, 0) };
    if set != 0 {
        return Err(format!("no_new_privs: {}", std::io::Error::last_os_error()));
    }
    landlock()
}

/// The last step: no new processes, then the filter, on every thread.
pub(super) fn thread() -> Result<(), String> {
    limit(libc::RLIMIT_NPROC, 0)?;
    let program = filter();
    let prog = SockFprog {
        len: program.len() as u16,
        filter: program.as_ptr(),
    };
    // SAFETY: `prog` points at `program`, which lives until the call
    // returns; the kernel copies the filter. `TSYNC` puts it on every
    // thread of the process, which all have `no_new_privs` (above).
    let done = unsafe {
        libc::syscall(
            libc::SYS_seccomp,
            SECCOMP_SET_MODE_FILTER,
            SECCOMP_FILTER_FLAG_TSYNC,
            &prog as *const SockFprog,
        )
    };
    if done != 0 {
        return Err(format!("seccomp: {}", std::io::Error::last_os_error()));
    }
    Ok(())
}

fn limit(which: libc::__rlimit_resource_t, most: u64) -> Result<(), String> {
    let value = libc::rlimit {
        rlim_cur: most as libc::rlim_t,
        rlim_max: most as libc::rlim_t,
    };
    // SAFETY: `value` is a valid `rlimit` that lives through the call.
    if unsafe { libc::setrlimit(which, &value) } != 0 {
        return Err(format!("setrlimit: {}", std::io::Error::last_os_error()));
    }
    Ok(())
}

/// Landlock's rule set, as the kernel reads it.
#[repr(C)]
struct RulesetAttr {
    handled_access_fs: u64,
    handled_access_net: u64,
}

/// Handles every kind of file access the kernel knows, and on kernels
/// that have it TCP binding and connecting, with no rule allowing any:
/// no file can be opened. A kernel without Landlock skips it; seccomp
/// (below) still holds.
fn landlock() -> Result<(), String> {
    const CREATE_RULESET_VERSION: c_ulong = 1;
    // SAFETY: asking for the version passes no pointer.
    let abi = unsafe {
        libc::syscall(
            libc::SYS_landlock_create_ruleset,
            std::ptr::null::<RulesetAttr>(),
            0 as c_ulong,
            CREATE_RULESET_VERSION,
        )
    };
    if abi < 1 {
        return Ok(());
    }
    // Bits 0 to 12 since the first version; `REFER` (13) since 2,
    // `TRUNCATE` (14) since 3, `IOCTL_DEV` (15) since 5.
    let fs_bits = match abi {
        1 => 13,
        2 => 14,
        3 | 4 => 15,
        _ => 16,
    };
    let attr = RulesetAttr {
        handled_access_fs: (1u64 << fs_bits) - 1,
        handled_access_net: if abi >= 4 { 0b11 } else { 0 },
    };
    // SAFETY: `attr` is a valid rule set that lives through the call; its
    // size is given, and an older kernel accepts the zero `net` field.
    let fd = unsafe {
        libc::syscall(
            libc::SYS_landlock_create_ruleset,
            &attr as *const RulesetAttr,
            std::mem::size_of::<RulesetAttr>(),
            0 as c_ulong,
        )
    };
    if fd < 0 {
        return Err(format!("landlock: {}", std::io::Error::last_os_error()));
    }
    // SAFETY: `fd` is the rule set just made; no flags.
    let restricted = unsafe { libc::syscall(libc::SYS_landlock_restrict_self, fd, 0 as c_ulong) };
    // SAFETY: `fd` is ours and closed once.
    unsafe { libc::close(fd as i32) };
    if restricted != 0 {
        return Err(format!("landlock: {}", std::io::Error::last_os_error()));
    }
    Ok(())
}

#[repr(C)]
struct SockFilter {
    code: u16,
    jt: u8,
    jf: u8,
    k: u32,
}

#[repr(C)]
struct SockFprog {
    len: u16,
    filter: *const SockFilter,
}

const SECCOMP_SET_MODE_FILTER: c_ulong = 1;
const SECCOMP_FILTER_FLAG_TSYNC: c_ulong = 1;
const RET_KILL_PROCESS: u32 = 0x8000_0000;
const RET_ERRNO: u32 = 0x0005_0000;
const RET_ALLOW: u32 = 0x7fff_0000;
const LD_ABS: u16 = 0x20;
const JEQ: u16 = 0x15;
const JSET: u16 = 0x45;
const RET: u16 = 0x06;
/// Where `seccomp_data` keeps the call's number, its architecture and the
/// low half of its third argument.
const NR: u32 = 0;
const ARCH: u32 = 4;
const ARG0: u32 = 16;
const ARG2: u32 = 32;

#[cfg(target_arch = "x86_64")]
const AUDIT_ARCH: u32 = 0xC000_003E;
#[cfg(target_arch = "aarch64")]
const AUDIT_ARCH: u32 = 0xC000_00B7;

/// The calls the interpreter makes while it serves a plugin: its pipes,
/// memory, futexes, signals for its own stack, the clock and randomness.
fn allowed() -> Vec<c_long> {
    use libc::*;
    vec![
        SYS_read,
        SYS_write,
        SYS_readv,
        SYS_writev,
        SYS_close,
        SYS_munmap,
        SYS_mremap,
        SYS_madvise,
        SYS_brk,
        SYS_futex,
        SYS_sched_yield,
        SYS_rt_sigreturn,
        SYS_rt_sigprocmask,
        SYS_rt_sigaction,
        SYS_sigaltstack,
        SYS_clock_gettime,
        SYS_clock_getres,
        SYS_gettimeofday,
        SYS_getrandom,
        SYS_restart_syscall,
        SYS_getpid,
        SYS_gettid,
        SYS_exit,
        SYS_exit_group,
    ]
}

/// Calls that only look, which code on the way may make: refused with
/// `EPERM`, so it carries on, rather than ending the process. Opening a
/// file is one, and Landlock refuses it too.
fn refused() -> Vec<c_long> {
    use libc::*;
    let mut calls = vec![
        SYS_openat,
        SYS_newfstatat,
        SYS_fstat,
        SYS_statx,
        SYS_faccessat,
        SYS_faccessat2,
        SYS_readlinkat,
        SYS_getcwd,
        SYS_getdents64,
        SYS_ioctl,
        SYS_fcntl,
        SYS_sched_getaffinity,
        SYS_prlimit64,
        SYS_uname,
        SYS_sysinfo,
        SYS_ppoll,
        SYS_getuid,
        SYS_geteuid,
        SYS_lseek,
    ];
    #[cfg(target_arch = "x86_64")]
    calls.extend([
        SYS_open,
        SYS_stat,
        SYS_lstat,
        SYS_access,
        SYS_readlink,
        SYS_poll,
    ]);
    calls
}

/// The filter: the right architecture; `mmap` and `mprotect` only without
/// `PROT_EXEC` (no code made while running); signals only to this process,
/// as a panic's abort sends; the allowed calls; the refused ones; anything
/// else ends the process.
fn filter() -> Vec<SockFilter> {
    // SAFETY: `getpid` takes nothing and can't fail.
    let me = unsafe { libc::getpid() } as u32;
    let op = |code, jt, jf, k| SockFilter { code, jt, jf, k };
    let mut f = vec![
        op(LD_ABS, 0, 0, ARCH),
        op(JEQ, 1, 0, AUDIT_ARCH),
        op(RET, 0, 0, RET_KILL_PROCESS),
    ];
    for call in [libc::SYS_mmap, libc::SYS_mprotect] {
        f.extend([
            op(LD_ABS, 0, 0, NR),
            op(JEQ, 0, 4, call as u32),
            op(LD_ABS, 0, 0, ARG2),
            op(JSET, 0, 1, libc::PROT_EXEC as u32),
            op(RET, 0, 0, RET_KILL_PROCESS),
            op(RET, 0, 0, RET_ALLOW),
        ]);
    }
    for call in [libc::SYS_tgkill, libc::SYS_kill] {
        f.extend([
            op(LD_ABS, 0, 0, NR),
            op(JEQ, 0, 4, call as u32),
            op(LD_ABS, 0, 0, ARG0),
            op(JEQ, 1, 0, me),
            op(RET, 0, 0, RET_KILL_PROCESS),
            op(RET, 0, 0, RET_ALLOW),
        ]);
    }
    f.push(op(LD_ABS, 0, 0, NR));
    for call in allowed() {
        f.extend([op(JEQ, 0, 1, call as u32), op(RET, 0, 0, RET_ALLOW)]);
    }
    for call in refused() {
        let eperm = RET_ERRNO | libc::EPERM as u32;
        f.extend([op(JEQ, 0, 1, call as u32), op(RET, 0, 0, eperm)]);
    }
    f.push(op(RET, 0, 0, RET_KILL_PROCESS));
    f
}
