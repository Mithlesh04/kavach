// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The journal of a durable agent: what is read back after a crash, and
//! which events are set aside.

use super::*;

mod controls;
mod sends;
mod stops;

/// A call of `name` that a handler makes while it runs alone, ended.
fn pays(j: &mut Journal, event: i64, place: &mut Place, name: &str, value: Tree) {
    let (call, found) = j.call(event, place, None, name, &Tree::Null).unwrap();
    assert!(found.is_none(), "{found:?}");
    j.record(&call, Outcome::Ok(value)).unwrap();
}

/// An event that keeps stopping the program is set aside after its
/// third start (decision 0073): its lines move to `set-aside`, and the
/// agent starts with the other events.
#[test]
fn an_event_that_never_finishes_is_set_aside() {
    let dir = std::env::temp_dir().join(format!("kavach-journal-aside-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("journal");
    let (mut j, _) = Journal::open("Bot", path.clone(), &Default::default());
    j.begin("stuck", vec![Tree::Int(1)]).unwrap();
    j.begin("fine", vec![Tree::Int(2)]).unwrap();
    // Two more starts of each: the program stopped in both every time.
    for _ in 0..2 {
        let (mut j, unfinished) = Journal::open("Bot", path.clone(), &Default::default());
        assert_eq!(unfinished.len(), 2);
        assert!(j.set_aside.is_empty());
        for u in unfinished {
            j.again(u).unwrap();
        }
    }
    // The fourth start: both started 3 times, so both are set aside.
    let (j, unfinished) = Journal::open("Bot", path.clone(), &Default::default());
    assert!(unfinished.is_empty());
    assert_eq!(
        (j.set_aside.iter().map(|s| s.handler.as_str())).collect::<Vec<_>>(),
        ["stuck", "fine"]
    );
    let aside = std::fs::read_to_string(dir.join("set-aside")).unwrap();
    assert_eq!(aside.lines().count(), 6, "{aside}");
    // They are gone from the journal, and the numbers go on.
    let (mut j, unfinished) = Journal::open("Bot", path.clone(), &Default::default());
    assert!(unfinished.is_empty() && j.set_aside.is_empty());
    j.begin("next", Vec::new()).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("\"event\":3"), "{text}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A crash cut the last line off: what is written next still reads
/// back, so after a second crash the call's outcome is still there
/// and the call doesn't run a second time.
#[test]
fn a_line_cut_off_by_a_crash_does_not_swallow_the_next() {
    let dir = std::env::temp_dir().join(format!("kavach-journal-cut-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("journal");
    let text = "{\"event\":1,\"handler\":\"on_order\",\"args\":[7]}\n{\"of\":1,\"call\":\"pa";
    std::fs::write(&path, text).unwrap();
    let (mut journal, unfinished) = Journal::open("Bot", path.clone(), &Default::default());
    assert_eq!(unfinished.len(), 1);
    for u in unfinished {
        let event = journal.again(u).unwrap();
        let mut place = Place::handler();
        pays(&mut journal, event, &mut place, "pay", Tree::Bool(true));
    }
    let (_, unfinished) = Journal::open("Bot", path, &Default::default());
    assert_eq!(unfinished.len(), 1);
    assert_eq!(unfinished[0].calls.len(), 1, "the call's outcome was lost");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Events that ended are dropped when the journal opens, so it never
/// grows without end; the next event still gets a new number.
#[test]
fn a_journal_keeps_only_its_unfinished_events() {
    let dir = std::env::temp_dir().join(format!("kavach-journal-keep-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("journal");
    let (mut j, _) = Journal::open("Bot", path.clone(), &Default::default());
    let done = j.begin("done_one", Vec::new()).unwrap();
    j.end(done).unwrap();
    let cut = j.begin("cut_off", Vec::new()).unwrap();
    pays(&mut j, cut, &mut Place::handler(), "pay", Tree::Int(1));
    let (mut j, unfinished) = Journal::open("Bot", path.clone(), &Default::default());
    assert_eq!(unfinished.len(), 1);
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(!text.contains("done_one"), "{text}");
    assert!(text.starts_with("{\"next\":3}"), "{text}");
    for u in unfinished {
        let event = j.again(u).unwrap();
        j.end(event).unwrap();
    }
    let (mut j, unfinished) = Journal::open("Bot", path.clone(), &Default::default());
    assert!(unfinished.is_empty());
    let later = j.begin("later", Vec::new()).unwrap();
    let mut place = Place::handler();
    let (call, _) = j.call(later, &mut place, None, "pay", &Tree::Null).unwrap();
    assert_eq!(Journal::key(&call, "Bot"), "Bot-3-1");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Two events under way at once, as two tasks make them: each call
/// and each end goes to its own event, and a restart gives each its
/// own outcomes.
#[test]
fn events_under_way_at_once_keep_their_own_calls() {
    let dir = std::env::temp_dir().join(format!("kavach-journal-both-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("journal");
    let (mut j, _) = Journal::open("Bot", path.clone(), &Default::default());
    let first = j.begin("request", vec![Tree::Int(1)]).unwrap();
    let second = j.begin("request", vec![Tree::Int(2)]).unwrap();
    let mut place = Place::handler();
    pays(&mut j, first, &mut place, "pay", Tree::Int(10));
    pays(&mut j, second, &mut Place::handler(), "pay", Tree::Int(20));
    let (next, _) = j.call(first, &mut place, None, "pay", &Tree::Null).unwrap();
    assert_eq!(Journal::key(&next, "Bot"), "Bot-1-2");
    j.end(first).unwrap();
    let (mut j, unfinished) = Journal::open("Bot", path.clone(), &Default::default());
    assert_eq!(unfinished.len(), 1);
    let event = j.again(unfinished.into_iter().next().unwrap()).unwrap();
    assert_eq!(event, second);
    let mut place = Place::handler();
    let (_, found) = j.call(event, &mut place, None, "pay", &Tree::Null).unwrap();
    assert!(
        matches!(found, Some(Outcome::Ok(Tree::Int(20)))),
        "{found:?}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// A journal that can't be written says so: the caller stops.
#[test]
fn a_journal_that_cant_be_written_says_so() {
    let dir = std::env::temp_dir().join(format!("kavach-journal-ro-{}", std::process::id()));
    // A folder where the journal file should be.
    std::fs::create_dir_all(dir.join("journal")).unwrap();
    let (mut j, _) = Journal::open("Bot", dir.join("journal"), &Default::default());
    let why = j.begin("x", Vec::new()).unwrap_err();
    assert!(why.contains("can't be written"), "{why}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A corrupted journal never panics: broken lines are skipped, cut
/// lines ignored (to-do item 4). Deterministic xorshift.
#[test]
fn a_corrupted_journal_opens_without_panicking() {
    let valid = concat!(
        "{\"event\":1,\"handler\":\"on_order\",\"args\":[{\"id\":7}]}\n",
        "{\"of\":1,\"call\":\"pay\",\"ok\":true}\n",
        "{\"of\":1,\"call\":\"send\",\"error\":\"down\"}\n",
        "{\"ended\":1}\n",
    );
    let mut seed = 0x0005_EED5_u64;
    let mut next = move || {
        seed ^= seed >> 12;
        seed ^= seed << 25;
        seed ^= seed >> 27;
        seed.wrapping_mul(0x2545_F491_4F6C_DD1D)
    };
    let dir = std::env::temp_dir().join(format!("kavach-journal-fuzz-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for case in 0..200 {
        let text: String = match next() % 3 {
            // Truncated mid-line.
            0 => {
                let cut = (next() as usize % (valid.len() + 1)..=valid.len())
                    .find(|i| valid.is_char_boundary(*i))
                    .unwrap();
                valid[..cut].to_string()
            }
            // A byte changed.
            1 => {
                let mut bytes = valid.as_bytes().to_vec();
                let at = next() as usize % bytes.len();
                bytes[at] = (next() % 256) as u8;
                String::from_utf8_lossy(&bytes).into_owned()
            }
            // Byte soup.
            _ => (0..next() % 120)
                .map(|_| (next() % 256) as u8 as char)
                .collect(),
        };
        let path = dir.join(format!("j{case}.jsonl"));
        std::fs::write(&path, &text).unwrap();
        let (_, unfinished) = Journal::open("Bot", path, &Default::default());
        // Opening also decided which events to replay; both survived.
        let _ = unfinished.len();
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// An event of Kavach 1.0.0 whose tasks made calls isn't run again, as
/// nothing says which call an outcome is for; nor is one whose salt is lost
/// or changed. Its lines move to `set-aside` at the first start, and the
/// others go on. When that file can't be written, they stay, and the event
/// still doesn't run.
#[test]
fn an_event_with_uncertain_outcomes_is_set_aside_at_once() {
    let dir = std::env::temp_dir().join(format!("kavach-journal-tasks-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("journal");
    let (mut j, _) = Journal::open("Bot", path.clone(), &Default::default());
    let both = j.begin("both", Vec::new()).unwrap();
    let mut task = Place::handler().spawn();
    pays(&mut j, both, &mut task, "pay", Tree::Int(1));
    let new = std::fs::read_to_string(&path).unwrap();
    assert_eq!(
        Journal::open("Bot", path.clone(), &Default::default())
            .1
            .len(),
        1,
        "{new}"
    );
    let salt = new.split("\"salt\":\"").nth(1).unwrap();
    let digit = if salt.starts_with('0') { "1" } else { "0" };
    let changed = new.replacen(&salt[..40], &format!("{digit}{}", &salt[1..40]), 1);
    let lost = new.replacen("\"salt\"", "\"sald\"", 1);
    let old = "{\"event\":1,\"handler\":\"both\",\"args\":[]}\n{\"of\":1,\"call\":\"pay\",\"ok\":1,\"task\":true}\n";
    let alone =
        "{\"event\":2,\"handler\":\"alone\",\"args\":[]}\n{\"of\":2,\"call\":\"pay\",\"ok\":1}\n";
    for (text, why) in [(changed, "salt"), (lost, "salt"), (old.into(), "1.0.0")] {
        std::fs::write(&path, text + alone).unwrap();
        // A folder stands where the file goes.
        std::fs::create_dir_all(dir.join("set-aside").join("x")).unwrap();
        for _ in 0..2 {
            let (j, unfinished) = Journal::open("Bot", path.clone(), &Default::default());
            assert_eq!(unfinished.len(), 1);
            assert_eq!(unfinished[0].handler, "alone");
            assert_eq!(j.set_aside[0].handler, "both");
            assert!(j.set_aside[0].why.contains(why), "{:?}", j.set_aside);
        }
        std::fs::remove_dir_all(dir.join("set-aside")).unwrap();
        let (j, unfinished) = Journal::open("Bot", path.clone(), &Default::default());
        assert_eq!((unfinished.len(), j.set_aside.len()), (1, 1));
        let aside = std::fs::read_to_string(dir.join("set-aside")).unwrap();
        assert!(aside.contains("\"task\":true"), "{aside}");
        let (j, unfinished) = Journal::open("Bot", path.clone(), &Default::default());
        assert_eq!((unfinished.len(), j.set_aside.len()), (1, 0));
        std::fs::remove_file(dir.join("set-aside")).unwrap();
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// The numbers of an event outlive a build of Kavach: SipHash-2-4 with the
/// key and text of its authors' test vector.
#[test]
fn a_number_is_the_same_in_every_build() {
    let salt = calls::Salt::read_words(0x0706_0504_0302_0100, 0x0f0e_0d0c_0b0a_0908);
    let text: Vec<u8> = (0..15).collect();
    assert_eq!(salt.hash(&text), 0xa129_ca61_49be_45e5);
    assert_eq!(calls::Salt::read(&salt.text()), Some(salt));
}
