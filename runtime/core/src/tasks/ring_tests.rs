// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

use super::*;

/// One token goes round tasks on workers of their own: who has it, how
/// often it still moves, and each task's id and wait.
struct Ring {
    holder: usize,
    left: u32,
    waits: Vec<Option<(TaskId, u64)>>,
}

/// Task `me`, at `place`: passes the token on when it has it, and waits
/// for it otherwise.
fn pass_on(s: &Scheduler, ring: &Mutex<Ring>, place: usize, me: TaskId) -> Result<(), Stop> {
    loop {
        let mut r = ring.lock().unwrap();
        if r.left == 0 || r.holder == place {
            let next = place.checked_sub(1).unwrap_or(r.waits.len() - 1);
            r.left = r.left.saturating_sub(1);
            r.holder = next;
            let woken = r.waits[next].take();
            let over = r.left == 0;
            drop(r);
            if let Some((t, wait)) = woken {
                s.wake_wait(t, wait);
            }
            if over {
                return Ok(());
            }
            continue;
        }
        r.waits[place] = Some((me, s.next_wait(me)));
        drop(r);
        s.park(me)?;
    }
}

/// Some task can always go on here, though nearly every worker is idle at
/// any moment: a worker looking for a deadlock sees them one by one, and
/// the token goes from ones it hasn't seen to ones it has.
#[test]
fn a_token_going_round_the_workers_is_no_deadlock() {
    const WORKERS: usize = 6;
    let s = Scheduler::with_workers(WORKERS);
    let ring = Arc::new(Mutex::new(Ring {
        holder: 0,
        left: 400_000,
        waits: vec![None; WORKERS],
    }));
    let tasks: Vec<_> = (0..WORKERS)
        .map(|place| {
            let (s, ring) = (Arc::clone(&s), Arc::clone(&ring));
            std::thread::spawn(move || {
                let me = if place == 0 { 0 } else { s.add_on(place) };
                if place > 0 {
                    s.begin(me)?;
                }
                let went = pass_on(&s, &ring, place, me);
                s.end(me);
                went
            })
        })
        .collect();
    for t in tasks {
        assert_eq!(t.join().unwrap(), Ok(()));
    }
}
