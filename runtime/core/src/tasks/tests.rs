// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

use super::*;
use std::time::Duration;

/// Starts task `body` as a thread taking turns in `s`.
fn start(
    s: &Arc<Scheduler>,
    body: impl FnOnce(&Scheduler, TaskId) + Send + 'static,
) -> (TaskId, std::thread::JoinHandle<()>) {
    let id = s.add();
    let s2 = Arc::clone(s);
    let handle = std::thread::spawn(move || {
        if s2.begin(id).is_ok() {
            body(&s2, id);
        }
        s2.end(id);
    });
    (id, handle)
}

type Log = Arc<Mutex<Vec<String>>>;

fn note(log: &Log, s: &str) {
    log.lock().unwrap().push(s.to_string());
}

#[test]
fn a_spawned_task_runs_when_the_running_one_waits() {
    let s = Scheduler::new();
    let log: Log = Arc::default();
    let l = Arc::clone(&log);
    let (a, ha) = start(&s, move |_, _| note(&l, "a"));
    let l = Arc::clone(&log);
    let (b, hb) = start(&s, move |_, _| note(&l, "b"));
    note(&log, "main");
    s.wait_for(0, b).unwrap();
    note(&log, "main again");
    assert!(s.is_done(a));
    s.end(0);
    ha.join().unwrap();
    hb.join().unwrap();
    assert_eq!(*log.lock().unwrap(), ["main", "a", "b", "main again"]);
}

/// Each task notes its name in its own turn, so the log is the order the
/// scheduler handed out turns. A sleep counts from when its task became
/// ready (`sleep_until`), so each time is taken from `now`, as a program's
/// `time.sleep_ms` does: one taken from a shared start would have the
/// task's wait for its turn taken off twice.
#[test]
fn sleeping_tasks_overlap_and_wake_in_time_order() {
    let s = Scheduler::new();
    let log: Log = Arc::default();
    let started = Instant::now();
    let mut handles = Vec::new();
    let mut ids = Vec::new();
    for (name, ms) in [("slow", 300), ("fast", 100)] {
        let l = Arc::clone(&log);
        let (id, h) = start(&s, move |s, me| {
            s.sleep_until(me, Instant::now() + Duration::from_millis(ms))
                .unwrap();
            note(&l, name);
        });
        ids.push(id);
        handles.push(h);
    }
    for id in ids {
        s.wait_for(0, id).unwrap();
    }
    let took = started.elapsed();
    s.end(0);
    handles.into_iter().for_each(|h| h.join().unwrap());
    assert_eq!(*log.lock().unwrap(), ["fast", "slow"]);
    // One after the other, the sleeps would take 400 ms.
    assert!(took < Duration::from_millis(400), "took {took:?}");
}

#[test]
fn stopping_ends_every_waiting_task() {
    let s = Scheduler::new();
    let (t, h) = start(&s, |s, me| {
        let far = Instant::now() + Duration::from_secs(3600);
        assert_eq!(s.sleep_until(me, far), Err(Stop::Stopped));
    });
    // Let the task start sleeping, then end the program.
    s.sleep_until(0, Instant::now()).unwrap();
    s.stop();
    assert_eq!(s.wait_for(0, t), Err(Stop::Stopped));
    s.end(0);
    h.join().unwrap();
}

/// A task still in a file call, and one no one wakes, when the program
/// ends: both see it, though the call returns only after the main task
/// has ended.
#[test]
fn stopping_ends_tasks_that_wait_for_something_else() {
    let s = Scheduler::new();
    let (returns, call) = std::sync::mpsc::channel::<()>();
    let (ended, all) = std::sync::mpsc::channel();
    let (ended2, s2) = (ended.clone(), Arc::clone(&s));
    start(&s, move |_, me| {
        let got = s2.off_worker(me, move || call.recv().is_ok());
        ended.send(got.map(|_| ())).unwrap();
    });
    start(&s, move |s, me| ended2.send(s.park(me)).unwrap());
    // Both start waiting, then the program ends.
    s.sleep_until(0, Instant::now() + Duration::from_millis(20))
        .unwrap();
    s.stop();
    s.end(0);
    returns.send(()).unwrap();
    for _ in 0..2 {
        let got = all.recv_timeout(Duration::from_secs(20));
        assert_eq!(got, Ok(Err(Stop::Stopped)), "a task never ended");
    }
}

#[test]
fn a_parked_task_runs_again_when_unparked() {
    let s = Scheduler::new();
    let log: Log = Arc::default();
    let l = Arc::clone(&log);
    let (t, h) = start(&s, move |s, me| {
        note(&l, "parks");
        s.park(me).unwrap();
        note(&l, "unparked");
    });
    s.sleep_until(0, Instant::now()).unwrap();
    note(&log, "main unparks");
    s.unpark(t);
    s.wait_for(0, t).unwrap();
    s.end(0);
    h.join().unwrap();
    assert_eq!(*log.lock().unwrap(), ["parks", "main unparks", "unparked"]);
}

#[test]
fn parking_with_no_one_to_unpark_is_a_deadlock() {
    let s = Scheduler::new();
    assert_eq!(s.park(0), Err(Stop::Deadlock));
}

#[test]
fn a_cancelled_task_stops_waiting() {
    let s = Scheduler::new();
    let log: Log = Arc::default();
    let l = Arc::clone(&log);
    let (t, h) = start(&s, move |s, me| {
        let far = Instant::now() + Duration::from_secs(3600);
        note(&l, &format!("{:?}", s.sleep_until(me, far)));
        note(&l, &format!("{:?}", s.park(me)));
    });
    s.sleep_until(0, Instant::now()).unwrap();
    s.cancel(t);
    s.join(0, t).unwrap();
    s.end(0);
    h.join().unwrap();
    assert_eq!(*log.lock().unwrap(), ["Err(Cancelled)", "Err(Cancelled)"]);
}

#[test]
fn a_join_waits_even_when_cancelled() {
    let s = Scheduler::new();
    let (t, h) = start(&s, |s, me| {
        s.sleep_until(me, Instant::now() + Duration::from_millis(30))
            .unwrap();
    });
    let (u, hu) = start(&s, move |s, me| {
        s.sleep_until(me, Instant::now()).unwrap();
        s.cancel(me);
        assert_eq!(s.join(me, t), Ok(()));
        assert!(s.is_done(t));
    });
    s.join(0, u).unwrap();
    s.end(0);
    h.join().unwrap();
    hu.join().unwrap();
}

#[test]
fn waits_with_a_time_limit_time_out() {
    let s = Scheduler::new();
    let (t, h) = start(&s, |s, me| {
        s.sleep_until(me, Instant::now() + Duration::from_millis(200))
            .unwrap();
    });
    let soon = Instant::now() + Duration::from_millis(20);
    assert_eq!(s.wait_for_until(0, t, soon), Err(Stop::TimedOut));
    assert_eq!(
        s.park_until(0, Instant::now() + Duration::from_millis(5)),
        Err(Stop::TimedOut)
    );
    // The first wait's timer is over; it must not end this one early.
    assert_eq!(s.wait_for(0, t), Ok(()));
    s.end(0);
    h.join().unwrap();
}

#[test]
fn ended_tasks_give_their_slots_to_new_ones() {
    let s = Scheduler::new();
    let mut first = Vec::new();
    for _ in 0..3 {
        let (id, h) = start(&s, |_, _| {});
        s.join(0, id).unwrap();
        h.join().unwrap();
        first.push(id);
    }
    // Each task ended before the next began, so they all took slot 1.
    assert!(first.iter().all(|id| id & SLOT_MASK == 1));
    assert_eq!(s.lock(0).tasks.len(), 2);
    // An old id still reads as ended, and waiting for it ends at once.
    let (live, h) = start(&s, |s, me| s.park(me).unwrap_or(()));
    assert!(s.is_done(first[0]));
    s.join(0, first[1]).unwrap();
    s.unpark(first[2]);
    s.cancel(first[0]);
    assert!(!s.is_done(live));
    s.unpark(live);
    s.join(0, live).unwrap();
    h.join().unwrap();
    s.end(0);
}

/// With several workers, the last one to go idle lets go of its lock to
/// look for a deadlock. A task made ready meanwhile must still run: its
/// waker found the worker awake, so sent no signal.
#[test]
fn a_task_made_ready_while_the_last_worker_looks_for_a_deadlock_runs() {
    let s = Scheduler::with_workers(2);
    // Worker 1 sleeps with a time to wake at, so it is no deadlock.
    let s1 = Arc::clone(&s);
    let worker = std::thread::spawn(move || {
        let me = s1.add_on(1);
        if s1.begin(me).is_ok() {
            let far = Instant::now() + Duration::from_secs(3600);
            while s1.sleep_until(me, far).is_ok() {}
        }
        s1.end(me);
    });
    // From outside the scheduler: as soon as main's wait has begun (the
    // shard's lock is let go of first in that gap), wake it.
    let target = Arc::new(std::sync::atomic::AtomicU64::new(0));
    let (s2, t2) = (Arc::clone(&s), Arc::clone(&target));
    let waker = std::thread::spawn(move || {
        loop {
            let wait = t2.load(Ordering::Acquire);
            if wait == u64::MAX {
                return;
            }
            if wait > 0 && s2.next_wait(0) > wait {
                s2.wake_wait(0, wait);
                let _ = t2.compare_exchange(wait, 0, Ordering::AcqRel, Ordering::Relaxed);
            }
        }
    });
    let (done, finished) = std::sync::mpsc::channel();
    let (s3, t3) = (Arc::clone(&s), Arc::clone(&target));
    std::thread::spawn(move || {
        for _ in 0..2_000 {
            t3.store(s3.next_wait(0), Ordering::Release);
            s3.park(0).unwrap();
        }
        let _ = done.send(());
    });
    let ran = finished.recv_timeout(Duration::from_secs(20));
    assert!(ran.is_ok(), "the main task was made ready but never ran");
    target.store(u64::MAX, Ordering::Release);
    waker.join().unwrap();
    s.stop();
    s.end(0);
    worker.join().unwrap();
}

/// `cancel()` stops a task that only computes (decision 0075): it checks
/// `must_stop` in its loop.
#[test]
fn cancel_now_stops_a_task_that_never_waits() {
    let s = Scheduler::new();
    let rounds: Arc<std::sync::atomic::AtomicUsize> = Arc::default();
    let r = Arc::clone(&rounds);
    let (busy, handle) = start(&s, move |s, me| {
        while !s.must_stop(me) {
            r.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
    });
    assert!(!s.must_stop(busy), "not cancelled yet");
    s.cancel_now(busy);
    s.join(0, busy).unwrap();
    assert!(s.is_done(busy));
    s.end(0);
    handle.join().unwrap();
}

/// Spec 9.6: a task has the time limit of the task that spawned it, or
/// its own when that is sooner.
#[test]
fn a_task_has_its_spawners_time_limit() {
    let s = Scheduler::new();
    let (parent, child) = (s.add(), s.add());
    s.share_limit(parent, child);
    assert!(s.stoppable(child).1.is_none());
    s.set_within(parent, 1_000);
    s.share_limit(parent, child);
    assert_eq!(s.stoppable(child).1, s.stoppable(parent).1);
    s.set_within(child, 60_000);
    assert_eq!(
        s.stoppable(child).1,
        s.stoppable(parent).1,
        "sooner than its own"
    );
    s.set_within(child, 10);
    assert!(s.stoppable(child).1 < s.stoppable(parent).1);
}

/// Spec 9.7: a sleep counts from when its task became ready, so a task
/// whose thread was slow to get its turn still wakes in program order.
#[test]
fn a_late_turn_does_not_reorder_sleepers() {
    let s = Scheduler::new();
    let log: Log = Arc::default();
    let l = Arc::clone(&log);
    let (a, ha) = start(&s, move |s, me| {
        s.sleep_until(me, Instant::now() + Duration::from_millis(200))
            .unwrap();
        note(&l, "slow");
    });
    // `fast` is ready now, but its thread only starts 150 ms later: the
    // stall a busy machine makes.
    let fast = s.add();
    let s2 = Arc::clone(&s);
    let l = Arc::clone(&log);
    let hb = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(150));
        if s2.begin(fast).is_ok() {
            s2.sleep_until(fast, Instant::now() + Duration::from_millis(100))
                .unwrap();
            note(&l, "fast");
        }
        s2.end(fast);
    });
    s.wait_for(0, a).unwrap();
    s.wait_for(0, fast).unwrap();
    s.end(0);
    ha.join().unwrap();
    hb.join().unwrap();
    assert_eq!(*log.lock().unwrap(), ["fast", "slow"]);
}

/// Spec 9.7: a sleep already over when its task first runs makes the
/// task ready at the sleep's end, so it runs before a task whose sleep
/// ended later, even one that was queued first.
#[test]
fn a_sleep_over_before_its_first_turn_keeps_time_order() {
    let s = Scheduler::new();
    let log: Log = Arc::default();
    let mut tasks = Vec::new();
    for (name, ms) in [("slow", 300), ("fast", 100)] {
        let l = Arc::clone(&log);
        tasks.push(start(&s, move |s, me| {
            s.sleep_until(me, Instant::now() + Duration::from_millis(ms))
                .unwrap();
            note(&l, name);
        }));
    }
    // The main task keeps the turn past both sleeps.
    std::thread::sleep(Duration::from_millis(400));
    for &(id, _) in &tasks {
        s.wait_for(0, id).unwrap();
    }
    s.end(0);
    tasks.into_iter().for_each(|(_, h)| h.join().unwrap());
    assert_eq!(*log.lock().unwrap(), ["fast", "slow"]);
}

/// Spec 9.7: a call on the pool (`off_worker`) lets the other tasks take
/// their turns: here the call waits for what only another task does, so
/// it would never end if it held up the task's worker.
#[test]
fn a_call_on_the_pool_lets_other_tasks_run() {
    let s = Scheduler::new();
    let log: Log = Arc::default();
    let (send, receive) = std::sync::mpsc::channel::<i32>();
    let l = Arc::clone(&log);
    let (b, hb) = start(&s, move |_, _| {
        note(&l, "b sends");
        send.send(7).unwrap();
    });
    let got = s
        .off_worker(0, move || {
            receive.recv_timeout(Duration::from_secs(10)).ok()
        })
        .unwrap();
    note(&log, &format!("main got {got:?}"));
    s.wait_for(0, b).unwrap();
    s.end(0);
    hb.join().unwrap();
    assert_eq!(*log.lock().unwrap(), ["b sends", "main got Some(7)"]);
}

/// Spec 9.7: the tasks ready when a call on the pool starts go first,
/// however quick the call, so the order doesn't hang on the disk.
#[test]
fn ready_tasks_go_before_a_quick_call_returns() {
    let s = Scheduler::new();
    let log: Log = Arc::default();
    let l = Arc::clone(&log);
    let (b, hb) = start(&s, move |_, _| note(&l, "b"));
    let got = s.off_worker(0, || 1).unwrap();
    note(&log, &format!("main got {got}"));
    s.wait_for(0, b).unwrap();
    s.end(0);
    hb.join().unwrap();
    assert_eq!(*log.lock().unwrap(), ["b", "main got 1"]);
}

/// A stopped task's `drop`s run whole (spec 9.6): while it cleans up its
/// waits last, and afterwards it is stopped as before, so the tasks it
/// spawned are stopped at once too.
#[test]
fn a_stopped_task_waits_while_it_cleans_up_and_is_stopped_after() {
    let s = Scheduler::new();
    let (child, c) = start(&s, |s, me| {
        let long = Instant::now() + Duration::from_secs(60);
        assert!(matches!(s.sleep_until(me, long), Err(Stop::Cancelled)));
    });
    let (t, h) = start(&s, move |s, me| {
        let long = Instant::now() + Duration::from_secs(60);
        assert!(matches!(s.sleep_until(me, long), Err(Stop::Cancelled)));
        s.cleaning_up(me, true);
        assert!(!s.must_stop(me) && !s.is_cancelled(me));
        let soon = Instant::now() + Duration::from_millis(5);
        assert!(s.sleep_until(me, soon).is_ok());
        assert!(Instant::now() >= soon);
        s.cleaning_up(me, false);
        assert!(s.must_stop(me));
        s.cancel_with(me, child);
        assert!(s.must_stop(child));
    });
    s.sleep_until(0, Instant::now() + Duration::from_millis(5))
        .unwrap();
    s.cancel_now(t);
    s.wait_for(0, t).unwrap();
    s.wait_for(0, child).unwrap();
    s.end(0);
    h.join().unwrap();
    c.join().unwrap();
}

/// Spec 9.7: what a task runs before its sleep, up to 1 ms, doesn't change
/// the order, nor makes a sleep end early.
#[test]
fn equal_sleeps_end_in_the_order_they_began() {
    let s = Scheduler::new();
    let log: Log = Arc::default();
    let mut tasks = Vec::new();
    for (name, runs) in [("a", 700), ("b", 300), ("c", 0)] {
        let l = Arc::clone(&log);
        tasks.push(start(&s, move |s, me| {
            let turn = Instant::now();
            while turn.elapsed() < Duration::from_micros(runs) {}
            let from = Instant::now();
            s.sleep_from(me, Some(from), from + Duration::from_millis(20))
                .unwrap();
            note(&l, name);
        }));
    }
    for (id, _) in &tasks {
        s.wait_for(0, *id).unwrap();
    }
    s.end(0);
    tasks.into_iter().for_each(|(_, h)| h.join().unwrap());
    assert_eq!(*log.lock().unwrap(), ["a", "b", "c"]);
}
