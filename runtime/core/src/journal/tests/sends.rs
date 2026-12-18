// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Events that durable agents send each other (decision 0314): which
//! event a send finds, and how long the receiver keeps it.

use super::*;

/// Three agents, each with its journal in a folder of its own.
struct Agents(PathBuf);

impl Agents {
    fn new(name: &str) -> Agents {
        let name = format!("kavach-journal-sends-{name}-{}", std::process::id());
        let dir = std::env::temp_dir().join(name);
        let _ = std::fs::remove_dir_all(&dir);
        Agents(dir)
    }

    /// Agent `name` starts in a new program.
    fn open(&self, name: &str) -> (Journal, Vec<Unfinished>) {
        Journal::open(name, self.0.join(name).join("journal"), &Program::default())
    }

    /// How many events the journal of `name` has once it started again.
    fn kept(&self, name: &str) -> usize {
        drop(self.open(name));
        let text = std::fs::read_to_string(self.0.join(name).join("journal")).unwrap();
        text.matches("\"handler\"").count()
    }
}

impl Drop for Agents {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// `from`'s event sends 5 to `to`: the send, and how its event starts.
fn sends(from: &mut Journal, event: i64, to: &mut Journal) -> (Send, Result<Sent, String>) {
    let args = [Tree::Int(5)];
    let request = Tree::Array(args.to_vec());
    let place = &mut Place::handler();
    let send = from.send(event, place, None, "X.pay", &request);
    let send = send.unwrap().unwrap();
    let sent = to.sent(&send, "pay", &args);
    (send, sent)
}

/// The same, as a new event, whose number is given.
fn begins(from: &mut Journal, event: i64, to: &mut Journal) -> (Send, i64) {
    let (send, sent) = sends(from, event, to);
    let Ok(Sent::Starts(Start::New(Some(by)))) = sent else {
        panic!("{sent:?}");
    };
    let event = to.begin_by("pay", vec![Tree::Int(5)], Some(&by));
    (send, event.unwrap())
}

/// A desk sends to a clerk, and the clerk to a bank. The bank's event goes
/// only when the desk's has ended: until then the desk may ask the clerk
/// again, whose handler then asks the bank.
#[test]
fn an_event_is_kept_while_anyone_may_ask_for_it() {
    let all = Agents::new("chain");
    let (mut desk, _) = all.open("Desk");
    let (mut clerk, _) = all.open("Clerk");
    let (mut bank, _) = all.open("Bank");
    let first = desk.begin("go", Vec::new()).unwrap();
    let (to_clerk, second) = begins(&mut desk, first, &mut clerk);
    let (to_bank, third) = begins(&mut clerk, second, &mut bank);
    bank.end(third).unwrap();
    clerk.send_ended(&to_bank, None).unwrap();
    clerk.end(second).unwrap();
    assert_eq!((all.kept("Clerk"), all.kept("Bank")), (1, 1));

    // After a stop: each finds its event, which had ended.
    let (mut desk, mut unfinished) = all.open("Desk");
    let (mut clerk, none) = all.open("Clerk");
    let (mut bank, _) = all.open("Bank");
    assert!(none.is_empty(), "{none:?}");
    let first = desk.again(unfinished.remove(0)).unwrap();
    let finds = |from: &mut Journal, event, to: &mut Journal| {
        let (_, sent) = sends(from, event, to);
        let Ok(Sent::Starts(Start::Again(u))) = sent else {
            panic!("{sent:?}");
        };
        assert!(u.has_ended());
        to.again(*u).unwrap()
    };
    let second = finds(&mut desk, first, &mut clerk);
    finds(&mut clerk, second, &mut bank);
    // Nothing new is done in one that had ended.
    let more = clerk.call(
        second,
        &mut Place::handler(),
        None,
        "Pay.refund",
        &Tree::Null,
    );
    assert!(more.is_err(), "{more:?}");

    desk.send_ended(&to_clerk, None).unwrap();
    desk.end(first).unwrap();
    assert_eq!((all.kept("Bank"), all.kept("Clerk")), (0, 0));
}

/// A journal that can't be read says nothing: the event stays. One that
/// began at 1 again has another event 1.
#[test]
fn a_senders_journal_that_is_gone_keeps_the_event() {
    let all = Agents::new("gone");
    let (mut desk, _) = all.open("Desk");
    let (mut clerk, _) = all.open("Clerk");
    let first = desk.begin("go", Vec::new()).unwrap();
    let (_, second) = begins(&mut desk, first, &mut clerk);
    clerk.end(second).unwrap();
    std::fs::remove_file(all.0.join("Desk/journal")).unwrap();
    assert_eq!(all.kept("Clerk"), 1);
    let (mut desk, _) = all.open("Desk");
    let first = desk.begin("go", Vec::new()).unwrap();
    let (mut clerk, _) = all.open("Clerk");
    begins(&mut desk, first, &mut clerk);
    let (mut desk, mut unfinished) = all.open("Desk");
    let first = desk.again(unfinished.remove(0)).unwrap();
    let (_, sent) = sends(&mut desk, first, &mut clerk);
    // The new event 2, not the old event 1.
    assert!(matches!(sent, Ok(Sent::Running(2))), "{sent:?}");
    assert_eq!(all.kept("Clerk"), 1);
}
