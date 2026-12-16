// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Random events, stopped at random points and run again with their tasks
//! in another order (decision 0312), against a service that drops repeated
//! keys: in the end each request was made exactly as often as the event
//! asks for it, each call got an outcome of its own request, and no key
//! ever stood for two.

use super::*;
use std::collections::BTreeMap;

struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        (self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 33) as usize % n
    }
}

#[derive(Clone, Debug)]
enum Step {
    /// A request: one of a few, so that many are equal.
    Call(i64),
    Spawn(Vec<Step>),
    /// Two workers that share these requests, as through a channel.
    Share(Vec<i64>),
    Clock,
}

fn script(rng: &mut Rng, depth: usize) -> Vec<Step> {
    (0..1 + rng.below(4))
        .map(|_| match rng.below(7) {
            0 => Step::Clock,
            6 => Step::Share((0..rng.below(6)).map(|_| rng.below(4) as i64).collect()),
            1 | 2 if depth < 3 => Step::Spawn(script(rng, depth + 1)),
            _ => Step::Call(rng.below(4) as i64),
        })
        .collect()
}

fn asked(steps: &[Step], out: &mut BTreeMap<i64, usize>) {
    for s in steps {
        match s {
            Step::Call(n) => *out.entry(*n).or_default() += 1,
            Step::Spawn(steps) => asked(steps, out),
            Step::Share(all) => all.iter().for_each(|n| *out.entry(*n).or_default() += 1),
            Step::Clock => {}
        }
    }
}

/// The service: by key, what was asked and its receipt.
type Service = BTreeMap<String, (i64, i64)>;

struct Task {
    steps: Vec<Step>,
    at: usize,
    place: Place,
    /// What it takes its requests from, if it is a worker.
    share: Option<usize>,
    /// The call under way, what it asks for, and its receipt once the
    /// service has answered.
    call: Option<(Call, i64, Option<i64>)>,
}

impl Task {
    fn new(steps: Vec<Step>, place: Place, share: Option<usize>) -> Task {
        Task {
            steps,
            at: 0,
            place,
            share,
            call: None,
        }
    }
}

/// Whether workers share requests somewhere in `steps`.
fn has_workers(steps: &[Step]) -> bool {
    steps.iter().any(|s| match s {
        Step::Share(_) => true,
        Step::Spawn(steps) => has_workers(steps),
        _ => false,
    })
}

/// How a run of an event ended.
#[derive(PartialEq)]
enum Ran {
    ToItsEnd,
    /// The program stopped.
    Cut,
    /// The journal refused a call: the event stopped.
    Refused,
}

/// Runs the event until it ends, or stops it after `left` steps.
fn run(
    j: &mut Journal,
    event: i64,
    steps: &[Step],
    s: &mut Service,
    r: &mut Rng,
    left: &mut usize,
) -> Ran {
    let mut tasks = vec![Task::new(steps.to_vec(), Place::handler(), None)];
    let mut shares: Vec<Vec<i64>> = Vec::new();
    while !tasks.is_empty() {
        if *left == 0 {
            return Ran::Cut;
        }
        *left -= 1;
        let i = r.below(tasks.len());
        let t = &mut tasks[i];
        match t.call.take() {
            // The service gets the request, or sees that it has it.
            Some((call, n, None)) => {
                let receipt = s.len() as i64;
                let kept = s.entry(Journal::key(&call, "Bot")).or_insert((n, receipt));
                assert_eq!(kept.0, n, "one key for two requests");
                t.call = Some((call, n, Some(kept.1)));
                continue;
            }
            Some((call, _, Some(receipt))) => {
                j.record(&call, Outcome::Ok(Tree::Int(receipt))).unwrap();
                continue;
            }
            None => {}
        }
        let next = t.steps.get(t.at).cloned();
        t.at += 1;
        let n = match (next, t.share) {
            // A worker asks for what it took at once, as in one turn.
            (None, Some(share)) if !shares[share].is_empty() => shares[share].remove(0),
            (None, _) => {
                tasks.swap_remove(i);
                continue;
            }
            (Some(Step::Call(n)), _) => n,
            (Some(Step::Spawn(steps)), _) => {
                let place = t.place.spawn();
                tasks.push(Task::new(steps, place, None));
                continue;
            }
            (Some(Step::Share(all)), _) => {
                shares.push(all);
                let places = [t.place.spawn(), t.place.spawn()];
                let share = Some(shares.len() - 1);
                tasks.extend(places.map(|p| Task::new(Vec::new(), p, share)));
                continue;
            }
            (Some(Step::Clock), _) => {
                let now = 1000 + r.below(1000) as i64;
                j.time(event, &mut t.place, "time.now_ms", now).unwrap();
                continue;
            }
        };
        let args = Tree::Array(vec![Tree::Int(n)]);
        let (call, found) = match j.call(event, &mut t.place, None, "Pay.refund", &args) {
            Ok(made) => made,
            Err(why) => {
                // Workers may get other requests in the second run.
                assert!(has_workers(steps), "{why}");
                assert!(j.end(event).is_err());
                return Ran::Refused;
            }
        };
        match found {
            None => t.call = Some((call, n, None)),
            Some(Outcome::Ok(Tree::Int(receipt))) => {
                let of = s.values().find(|(_, r)| *r == receipt).unwrap().0;
                assert_eq!(of, n, "the outcome of another request");
            }
            Some(other) => panic!("{other:?}"),
        }
    }
    assert_eq!(j.end(event).unwrap(), None);
    Ran::ToItsEnd
}

#[test]
fn a_stop_anywhere_loses_and_repeats_nothing() {
    let dir = std::env::temp_dir().join(format!("kavach-journal-stops-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mut refused = 0;
    for seed in 1..=1500_u64 {
        let mut r = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let steps = script(&mut r, 0);
        let mut want = BTreeMap::new();
        asked(&steps, &mut want);
        let path = dir.join(format!("journal-{seed}"));
        let mut service = Service::new();
        let (mut j, _) = Journal::open("Bot", path.clone(), &Default::default());
        let mut event = j.begin("go", Vec::new()).unwrap();
        // Two stops at most: a third start is the last (decision 0073).
        let mut how = Ran::Cut;
        for start in 0..3 {
            let mut left = if start == 2 { usize::MAX } else { r.below(60) };
            how = run(&mut j, event, &steps, &mut service, &mut r, &mut left);
            if how == Ran::ToItsEnd || start == 2 {
                break;
            }
            let (next, unfinished) = Journal::open("Bot", path.clone(), &Default::default());
            j = next;
            assert_eq!(j.set_aside, [], "seed {seed}");
            event = j.again(unfinished.into_iter().next().unwrap()).unwrap();
        }
        assert!(how != Ran::Cut, "seed {seed}");
        let mut made = BTreeMap::new();
        for (n, _) in service.values() {
            *made.entry(*n).or_default() += 1;
        }
        if how == Ran::Refused {
            refused += 1;
            let asked = |(n, made)| want.get(n).is_some_and(|asks| made <= asks);
            assert!(made.iter().all(asked), "seed {seed}: {steps:?}");
            continue;
        }
        assert_eq!(made, want, "seed {seed}: {steps:?}");
    }
    println!("{refused} of 1500 events stopped without need");
    assert!(
        refused <= 30,
        "{refused} of 1500 events stopped without need"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// A handler whose tasks' calls have other arguments after the stop (the
/// clock, a random value) doesn't make them again: the event stops, though
/// the task's error is caught, and says what to do.
#[test]
fn other_arguments_stop_the_event() {
    other_arguments(true);
    other_arguments(false);
}

fn other_arguments(ended: bool) {
    let dir = std::env::temp_dir().join(format!("kavach-journal-other-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("journal");
    let args = |n| Tree::Array(vec![Tree::Int(n)]);
    let (mut j, _) = Journal::open("Bot", path.clone(), &Default::default());
    let event = j.begin("go", Vec::new()).unwrap();
    let mut task = Place::handler().spawn();
    let (call, _) = j
        .call(event, &mut task, None, "Pay.refund", &args(1))
        .unwrap();
    // Also when the call never ended: the service may have it.
    if ended {
        j.record(&call, Outcome::Ok(Tree::Null)).unwrap();
    }
    let (mut j, mut unfinished) = Journal::open("Bot", path.clone(), &Default::default());
    let event = j.again(unfinished.remove(0)).unwrap();
    let mut handler = Place::handler();
    let mut task = handler.spawn();
    let why = j
        .call(event, &mut task, None, "Pay.refund", &args(2))
        .unwrap_err();
    assert!(
        why.contains("with other arguments") && why.contains("before the first task"),
        "{why}"
    );
    assert!(
        j.call(event, &mut handler, None, "Mail.send", &args(1))
            .is_err()
    );
    assert_eq!(j.end(event).unwrap_err(), why);
    // It isn't done: the next start tries again.
    assert_eq!(Journal::open("Bot", path, &Default::default()).1.len(), 1);
    let _ = std::fs::remove_dir_all(&dir);
}

/// A task that stopped at its time limit isn't run again, and the number
/// of the call it was in stays that call's.
#[test]
fn a_task_stopped_at_its_limit_stays_stopped() {
    let dir = std::env::temp_dir().join(format!("kavach-journal-limit-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("journal");
    let pay = |j: &mut Journal, event, place: &mut Place| {
        j.call(event, place, None, "Pay.refund", &Tree::Int(5))
            .unwrap()
    };
    let (mut j, _) = Journal::open("Bot", path.clone(), &Default::default());
    let event = j.begin("go", Vec::new()).unwrap();
    let mut handler = Place::handler();
    let mut task = handler.spawn();
    assert_eq!(j.stopped_at(event, &task), None);
    let (slow, _) = pay(&mut j, event, &mut task);
    j.stops_at(event, &task, 50).unwrap();
    let (again, _) = pay(&mut j, event, &mut handler);
    assert_ne!(Journal::key(&slow, "Bot"), Journal::key(&again, "Bot"));
    j.record(&again, Outcome::Ok(Tree::Int(7))).unwrap();
    let (mut j, mut unfinished) = Journal::open("Bot", path, &Default::default());
    let event = j.again(unfinished.remove(0)).unwrap();
    let mut handler = Place::handler();
    let task = handler.spawn();
    assert_eq!(j.stopped_at(event, &task), Some(50));
    let (call, found) = pay(&mut j, event, &mut handler);
    assert_eq!(Journal::key(&call, "Bot"), Journal::key(&again, "Bot"));
    assert!(
        matches!(found, Some(Outcome::Ok(Tree::Int(7)))),
        "{found:?}"
    );
    assert_eq!(j.end(event).unwrap(), None);
    let _ = std::fs::remove_dir_all(&dir);
}
