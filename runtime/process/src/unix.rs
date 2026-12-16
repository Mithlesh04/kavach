// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A program's tree on Linux and macOS (decision 0105): a process group
//! of its own, which `killpg` ends whole while its first program is
//! unreaped (`reaped.rs`). On Linux the first program stays unreaped
//! until its tree is dropped, after `close`, so the group's id stays the
//! tree's and `close` ends what outlives the first program (spec 14.23);
//! the raw `waitid` system call gives its end with its processor time and
//! largest resident set without reaping it. macOS reaps it at its end
//! with `wait4`, so there `close` ends only a group whose first program
//! still runs.
#![allow(unsafe_code)]

use super::Exit;
use crate::reaped::Leader;
use std::os::unix::process::CommandExt;
use std::process::{Child, Command};

/// The process group holding a program's tree: its first program's id.
pub struct Tree {
    group: libc::pid_t,
    leader: Leader,
}

impl Tree {
    /// Ends every program in the group, unless its first program was
    /// reaped: then the group's id may be a stranger's.
    pub fn kill(&self) {
        self.leader.signal(|| {
            // SAFETY: sending a signal touches no memory of ours. The
            // group's first program isn't reaped (`signal` runs this only
            // then, under the lock `wait` reaps it under), so the id is
            // still this group's and no other group's.
            unsafe {
                libc::killpg(self.group, libc::SIGKILL);
            }
        });
    }
}

/// Starts `command` in a process group of its own.
pub fn spawn(command: &mut Command) -> std::io::Result<(Child, Tree)> {
    let child = unblocked(command.process_group(0)).spawn()?;
    let group = child.id() as libc::pid_t;
    let leader = Leader::default();
    Ok((child, Tree { group, leader }))
}

/// `command` with no signal blocked in the program it starts. A Kavach
/// program blocks the stop signals in its threads, to wait for them on
/// one (spec 5.6), and a started program would keep that mask: `SIGTERM`
/// and Ctrl+C couldn't end it (14.23).
pub fn unblocked(command: &mut Command) -> &mut Command {
    // SAFETY: runs in the new process between `fork` and `exec`, where
    // only async-signal-safe calls are allowed; `sigemptyset` and
    // `sigprocmask` are, and touch only the local `set`.
    unsafe {
        command.pre_exec(|| {
            let mut set: libc::sigset_t = std::mem::zeroed();
            libc::sigemptyset(&mut set);
            libc::sigprocmask(libc::SIG_SETMASK, &set, std::ptr::null_mut());
            Ok(())
        })
    }
}

/// `call`, again while a signal interrupts it; what it gave at last.
fn retried(mut call: impl FnMut() -> libc::c_int) -> libc::c_int {
    loop {
        let r = call();
        if r >= 0 || std::io::Error::last_os_error().kind() != std::io::ErrorKind::Interrupted {
            return r;
        }
    }
}

/// What a failed wait gives: never a success.
const FAILED: Exit = Exit {
    code: -1,
    cpu_ms: 0,
    peak_bytes: 0,
};

/// Waits for the program's end, with the processor time and largest
/// resident set of it and the programs it waited for, which the standard
/// library can't give. It leaves the program unreaped, so the group's id
/// stays the tree's until the tree is dropped (`Drop for Tree`). The C
/// library's `waitid` has no place for the resource usage; the system
/// call has. If the wait fails, the program was reaped elsewhere: nothing
/// is signalled after that.
#[cfg(target_os = "linux")]
pub fn wait(child: Child, tree: &Tree) -> Exit {
    let pid = child.id() as libc::pid_t;
    drop(child);
    // SAFETY: plain C values, for which all zeros is a valid value.
    let (mut info, mut usage): (libc::siginfo_t, libc::rusage) =
        unsafe { (std::mem::zeroed(), std::mem::zeroed()) };
    // SAFETY: `info` and `usage` are plain C values the call fills; the
    // five arguments are those of the kernel's `waitid`. `WNOWAIT` leaves
    // the program unreaped, so its id stays its own.
    let r = retried(|| unsafe {
        libc::syscall(
            libc::SYS_waitid,
            libc::P_PID,
            pid,
            &mut info as *mut libc::siginfo_t,
            libc::WEXITED | libc::WNOWAIT,
            &mut usage as *mut libc::rusage,
        ) as libc::c_int
    });
    if r < 0 {
        tree.leader.reap(|| ());
        return FAILED;
    }
    // SAFETY: the call filled `info` with a child's end, which sets its
    // status: the exit code, or the signal that ended it.
    let status = unsafe { info.si_status() };
    let code = match info.si_code {
        libc::CLD_EXITED => status,
        libc::CLD_KILLED | libc::CLD_DUMPED => 128 + status,
        _ => -1,
    };
    Exit {
        code: i64::from(code),
        cpu_ms: millis(usage.ru_utime) + millis(usage.ru_stime),
        peak_bytes: max_rss(usage.ru_maxrss),
    }
}

/// On Linux the tree holds its first program unreaped (`wait`). Dropped,
/// after `close`, it ends what is left of the group, then reaps it.
#[cfg(target_os = "linux")]
impl Drop for Tree {
    fn drop(&mut self) {
        self.kill();
        let pid = self.group;
        self.leader.reap(|| {
            let mut status: libc::c_int = 0;
            // SAFETY: `status` is a plain C value the call fills. `reap`
            // runs this only while the program, this tree's own child, is
            // unreaped; it was just sent `SIGKILL`, so the wait ends.
            retried(|| unsafe { libc::waitpid(pid, &mut status, 0) });
        });
    }
}

/// Waits for the program's end with `wait4`, which the standard library
/// can't give: it reaps the program, so `child` is never waited for again.
/// It first waits without reaping, so `kill` can end the group until the
/// reap, which takes the lock `kill` takes. If the wait fails, the code
/// is -1, never a success.
#[cfg(not(target_os = "linux"))]
pub fn wait(child: Child, tree: &Tree) -> Exit {
    let pid = child.id() as libc::pid_t;
    // SAFETY: `info` is a plain C value the call fills. `WNOWAIT` leaves
    // the program unreaped, so its id stays its own.
    let ended = retried(|| unsafe {
        let mut info: libc::siginfo_t = std::mem::zeroed();
        libc::waitid(
            libc::P_PID,
            pid as libc::id_t,
            &mut info,
            libc::WEXITED | libc::WNOWAIT,
        )
    }) == 0;
    // SAFETY: `status` and `usage` are plain C values the call fills. The
    // program has ended, so `wait4` returns at once, with the lock held.
    let reaped = tree.leader.reap(|| unsafe {
        let mut status: libc::c_int = 0;
        let mut usage: libc::rusage = std::mem::zeroed();
        let r = if ended {
            retried(|| libc::wait4(pid, &mut status, 0, &mut usage))
        } else {
            -1
        };
        (r, status, usage)
    });
    drop(child);
    let Some((r, status, usage)) = reaped else {
        return FAILED;
    };
    let code = if r < 0 {
        -1
    } else if libc::WIFEXITED(status) {
        libc::WEXITSTATUS(status)
    } else if libc::WIFSIGNALED(status) {
        128 + libc::WTERMSIG(status)
    } else {
        -1
    };
    Exit {
        code: i64::from(code),
        cpu_ms: millis(usage.ru_utime) + millis(usage.ru_stime),
        peak_bytes: max_rss(usage.ru_maxrss),
    }
}

/// `ru_maxrss` in bytes: Linux counts kilobytes, macOS bytes.
// `c_long` is `i64` on 64-bit Linux, so the conversion is a no-op there.
#[allow(clippy::useless_conversion)]
fn max_rss(n: libc::c_long) -> i64 {
    if cfg!(target_os = "macos") {
        i64::from(n)
    } else {
        i64::from(n) * 1024
    }
}

/// A `timeval` in milliseconds. `i64::from`, not `as`: the field types
/// differ by system (`tv_usec` is 32 bits on macOS, 64 on Linux), so the
/// conversion is a no-op on Linux only.
#[allow(clippy::useless_conversion)]
fn millis(t: libc::timeval) -> i64 {
    i64::from(t.tv_sec) * 1000 + i64::from(t.tv_usec) / 1000
}

/// The processor time this program has spent, in milliseconds.
pub fn cpu_self() -> i64 {
    // SAFETY: `usage` is a plain C value the call fills.
    let usage = unsafe {
        let mut usage: libc::rusage = std::mem::zeroed();
        libc::getrusage(libc::RUSAGE_SELF, &mut usage);
        usage
    };
    millis(usage.ru_utime) + millis(usage.ru_stime)
}

/// This program's largest resident set so far.
pub fn peak_self() -> i64 {
    // SAFETY: `usage` is a plain C value the call fills.
    let usage = unsafe {
        let mut usage: libc::rusage = std::mem::zeroed();
        libc::getrusage(libc::RUSAGE_SELF, &mut usage);
        usage
    };
    max_rss(usage.ru_maxrss)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::process::ExitStatusExt;

    #[test]
    fn a_started_program_can_be_stopped_though_this_one_blocks_stops() {
        // SAFETY: blocks `SIGTERM` in this test's thread only, through a
        // set filled in here.
        unsafe {
            let mut set: libc::sigset_t = std::mem::zeroed();
            libc::sigemptyset(&mut set);
            libc::sigaddset(&mut set, libc::SIGTERM);
            libc::pthread_sigmask(libc::SIG_BLOCK, &set, std::ptr::null_mut());
        }
        // The shell stops itself: `$$` is its own id.
        let mut command = Command::new("sh");
        command.args(["-c", "kill -TERM $$; exit 3"]);
        let status = unblocked(&mut command).status().unwrap();
        assert_eq!(status.signal(), Some(libc::SIGTERM));
    }

    #[test]
    fn a_group_is_ended_while_it_runs_and_signalled_only_while_held() {
        let (child, tree) = spawn(Command::new("sleep").arg("60")).unwrap();
        tree.kill();
        let exit = wait(child, &tree);
        assert_eq!(exit.code, 128 + i64::from(libc::SIGKILL));
        // On Linux the first program is held unreaped, so the id is still
        // the group's; on macOS it is reaped, and may be a stranger's now.
        let signalled = tree.leader.signal(|| ());
        assert_eq!(signalled, cfg!(target_os = "linux"));
    }

    #[test]
    fn a_wait_that_fails_is_not_a_success() {
        let (mut child, tree) = spawn(&mut Command::new("true")).unwrap();
        // Reaped here first, so `wait` finds no program to wait for.
        assert!(child.wait().unwrap().success());
        assert_eq!(wait(child, &tree).code, -1);
        assert!(!tree.leader.signal(|| panic!("signalled after the reap")));
    }

    /// The first program held until its tree goes (Linux only). Every
    /// program here is one this test started.
    #[cfg(target_os = "linux")]
    mod held {
        use super::*;
        use std::io::{BufRead, BufReader};
        use std::process::Stdio;
        use std::time::{Duration, Instant};

        /// Whether `pid` is a child of this program not yet reaped, ended
        /// or not: looked at without waiting or reaping.
        fn unreaped(pid: libc::pid_t) -> bool {
            // SAFETY: `info` is a plain C value the call fills.
            // `WNOHANG | WNOWAIT` neither waits nor reaps.
            unsafe {
                let mut info: libc::siginfo_t = std::mem::zeroed();
                let flags = libc::WEXITED | libc::WNOHANG | libc::WNOWAIT;
                libc::waitid(libc::P_PID, pid as libc::id_t, &mut info, flags) == 0
            }
        }

        /// Whether `pid` runs, not ended, in process group `group`: read
        /// from `/proc`, so nothing is signalled to look.
        fn runs_in(pid: libc::pid_t, group: libc::pid_t) -> bool {
            let path = format!("/proc/{pid}/stat");
            let Ok(stat) = std::fs::read_to_string(path) else {
                return false;
            };
            // After the name in brackets: the state, the parent, the group.
            let rest = stat.rsplit_once(')').map_or("", |(_, r)| r);
            let fields: Vec<&str> = rest.split_whitespace().collect();
            let ended = matches!(fields.first(), Some(&("Z" | "X")));
            let theirs: Option<libc::pid_t> = fields.get(2).and_then(|g| g.parse().ok());
            !ended && theirs == Some(group)
        }

        #[test]
        fn close_ends_what_outlives_the_first_program() {
            // The first program starts a second, says its id, and ends.
            let mut command = Command::new("sh");
            command
                .args(["-c", "sleep 60 & echo $!; exit 7"])
                .stdout(Stdio::piped());
            let (mut child, tree) = spawn(&mut command).unwrap();
            let first = child.id() as libc::pid_t;
            let mut line = String::new();
            let out = child.stdout.take().unwrap();
            BufReader::new(out).read_line(&mut line).unwrap();
            let second: libc::pid_t = line.trim().parse().unwrap();
            let exit = wait(child, &tree);
            assert_eq!(exit.code, 7);
            assert!(exit.peak_bytes > 0, "its usage, though not reaped");
            assert!(unreaped(first), "held, so the group's id stays ours");
            assert!(runs_in(second, first), "the second outlives it");
            tree.kill();
            let until = Instant::now() + Duration::from_secs(10);
            while runs_in(second, first) {
                assert!(Instant::now() < until, "the second kept running");
                std::thread::sleep(Duration::from_millis(10));
            }
            drop(tree);
            assert!(!unreaped(first), "reaped when the tree goes");
        }

        /// The same as a Kavach program sees it: `start`, its end taken,
        /// then `close` (a `Child` whose last holder ends, spec 14.23).
        #[test]
        fn closing_a_child_that_ended_ends_what_it_started() {
            let script = "sleep 60 >/dev/null 2>&1 & echo $$ $!; exit 7";
            let args = ["-c".to_string(), script.to_string()];
            let id = crate::start("sh", &args, &[]).unwrap();
            let until = Instant::now() + Duration::from_secs(10);
            let mut ids = Vec::new();
            let exit = loop {
                assert!(Instant::now() < until, "it never ended");
                match crate::next(id) {
                    Some(crate::Event::Ended(exit)) => break exit,
                    Some(crate::Event::Out(line)) => {
                        ids.extend((line.split(' ')).map(|n| n.parse::<libc::pid_t>().unwrap()))
                    }
                    _ => std::thread::sleep(Duration::from_millis(5)),
                }
            };
            assert_eq!(exit.code, 7);
            let (first, second) = (ids[0], ids[1]);
            assert!(runs_in(second, first), "the second outlives it");
            crate::close(id);
            while runs_in(second, first) {
                assert!(Instant::now() < until, "the second kept running");
                std::thread::sleep(Duration::from_millis(10));
            }
        }

        #[test]
        fn a_tree_dropped_while_it_runs_is_ended_and_reaped() {
            let (child, tree) = spawn(Command::new("sleep").arg("60")).unwrap();
            let pid = child.id() as libc::pid_t;
            drop(child);
            assert!(unreaped(pid));
            let began = Instant::now();
            drop(tree);
            assert!(!unreaped(pid), "nothing is left behind");
            assert!(
                began.elapsed() < Duration::from_secs(10),
                "ended, not waited out"
            );
        }
    }
}
