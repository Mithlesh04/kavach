// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Making the AppContainer plugin hosts run in, by several programs and
//! threads at once, and after one was killed while it had the turn. Each
//! container is the test's own, and removed again.

use super::{Sid, TURN, start_in, turn, wide};
use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};
use windows_sys::Win32::Security::Isolation::DeleteAppContainerProfile;

/// What `in_another_program` is to do: `start NAME` or `hold NAME`.
const CHILD: &str = "KAVACH_TEST_PLUGIN_CHILD";

/// An AppContainer of the test's own, removed when dropped.
struct Own(String);

impl Own {
    fn new(what: &str) -> Own {
        Own(format!("kavach.test.{what}.{}", std::process::id()))
    }
}

impl Drop for Own {
    fn drop(&mut self) {
        // SAFETY: the name ends in 0 and lives through the call.
        unsafe { DeleteAppContainerProfile(wide(&self.0).as_ptr()) };
        if let Some(home) = std::env::var_os("LOCALAPPDATA") {
            let lock = format!("Kavach/{}.lock", self.0);
            let _ = std::fs::remove_file(std::path::Path::new(&home).join(lock));
        }
    }
}

/// Starts a host in the container `name`: why it couldn't, if so. The
/// host is this test program, which ends at once, as it knows no
/// `--memory`.
fn start(name: &str) -> Option<String> {
    let host = std::env::current_exe().unwrap();
    start_in(name, &host, 64 << 20, 64 << 20, &[]).err()
}

/// Not a test of its own: what the tests below run in another program.
#[test]
fn in_another_program() {
    let Ok(what) = std::env::var(CHILD) else {
        return;
    };
    match what.split_once(' ') {
        Some(("start", name)) => assert_eq!(start(name), None),
        Some(("hold", name)) => {
            let _turn = turn(name, TURN).unwrap();
            println!("\nheld");
            std::thread::sleep(Duration::from_secs(60));
        }
        _ => panic!("{what}"),
    }
}

fn other_program(what: &str, name: &str) -> Child {
    Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "--nocapture"])
        .arg("plugins_windows::tests::in_another_program")
        .env(CHILD, format!("{what} {name}"))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap()
}

/// For a user who never ran a plugin, hosts started at once, by threads
/// and by other programs, all start, though each makes the container.
#[test]
fn the_first_hosts_start_at_once() {
    for round in 0..5 {
        let own = Own::new(&format!("first{round}"));
        let others: Vec<Child> = (0..4).map(|_| other_program("start", &own.0)).collect();
        let mut failed: Vec<String> = std::thread::scope(|s| {
            let all: Vec<_> = (0..8).map(|_| s.spawn(|| start(&own.0))).collect();
            all.into_iter().filter_map(|t| t.join().unwrap()).collect()
        });
        for other in others {
            let out = other.wait_with_output().unwrap();
            if !out.status.success() {
                failed.push(String::from_utf8_lossy(&out.stderr).into());
            }
        }
        assert!(failed.is_empty(), "round {round}: {failed:?}");
    }
}

/// A start waits for its turn only so long, then says why it can't go on;
/// a program killed in its turn doesn't hold up the next.
#[test]
fn a_killed_host_gives_its_turn_back() {
    let own = Own::new("killed");
    let mut holder = other_program("hold", &own.0);
    let said = BufReader::new(holder.stdout.take().unwrap());
    let held = said.lines().map_while(Result::ok).any(|l| l == "held");
    let late = turn(&own.0, Duration::from_millis(50)).err();
    holder.kill().unwrap();
    holder.wait().unwrap();
    assert!(held, "the other program never had the turn");
    let late = late.expect("two programs had the turn at once");
    assert!(late.contains("has held") && late.contains("50ms"), "{late}");
    let since = Instant::now();
    assert!(Sid::container(&own.0).is_ok());
    assert!(since.elapsed() < Duration::from_secs(5), "{since:?}");
}
