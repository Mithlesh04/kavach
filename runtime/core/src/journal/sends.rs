// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! An event that a handler of one durable agent sends to another (spec
//! 8.5, decision 0314). The sender's journal numbers the send as a call,
//! and the receiver's event has the send's key. So the same send, made
//! again after a stop, finds its event and starts no second one: an event
//! that ended gives its outcome again from the receiver's journal, and one
//! that didn't goes on.

use super::calls::letters;
use super::{Call, Journal, Outcome, Place, Unfinished, file, lock};
use crate::json::{self, Tree};
use std::collections::HashMap;
use std::path::Path;

/// A send, as the receiver's journal knows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sender {
    /// `Desk-3-2`: the call's key in the sender's journal.
    key: String,
    /// Made with the salt of the sender's event: a journal that was
    /// deleted and counts from 1 again gives the same keys.
    word: String,
    /// The sender's journal.
    journal: String,
}

impl Sender {
    pub(super) fn tree(&self) -> Tree {
        Tree::Object(vec![
            ("key".into(), Tree::Text(self.key.clone())),
            ("word".into(), Tree::Text(self.word.clone())),
            ("journal".into(), Tree::Text(self.journal.clone())),
        ])
    }

    /// The sender in event line `t`, if it has one.
    pub(super) fn read(t: &Tree) -> Option<Sender> {
        let by = file::field(t, "by")?;
        let text = |name: &str| match file::field(by, name) {
            Some(Tree::Text(s)) => s.clone(),
            _ => String::new(),
        };
        Some(Sender {
            key: text("key"),
            word: text("word"),
            journal: text("journal"),
        })
    }

    fn same(&self, other: &Sender) -> bool {
        self.key == other.key && self.word == other.word
    }
}

/// How an event starts.
#[derive(Debug)]
pub enum Start {
    /// A new one, of a send of another durable agent or not.
    New(Option<Sender>),
    /// One that the journal has.
    Again(Box<Unfinished>),
}

/// What the receiver's journal says of a send.
#[derive(Debug)]
pub enum Sent {
    Starts(Start),
    /// Its event, of this number, runs now: the send waits for it.
    Running(i64),
}

/// A send that a handler of a durable agent makes.
#[derive(Debug)]
pub struct Send {
    event: i64,
    call: Call,
    by: Sender,
    /// The sender's event runs again, so this may have been sent before.
    again: bool,
    /// What the sender's journal has: that it ended, or the text with
    /// which it failed as the receiver's handler panicked.
    noted: Option<Outcome>,
}

impl Send {
    /// The sender's event.
    pub fn event(&self) -> i64 {
        self.event
    }

    /// The text with which the send failed before the stop, as the
    /// receiver's handler panicked.
    pub fn failed(&self) -> Option<&str> {
        match &self.noted {
            Some(Outcome::Err(Tree::Text(why))) => Some(why),
            _ => None,
        }
    }

    /// The receiver keeps no journal: a send that ended can't give its
    /// outcome again, and making it again could do its work twice.
    pub fn without_journal(&self) -> Result<(), String> {
        match self.noted {
            Some(_) => Err(self
                .stops("it ended before the stop, and the agent keeps no journal that says how")),
            None => Ok(()),
        }
    }

    fn stops(&self, why: &str) -> String {
        format!(
            "event #{} can't go on: for its send `{}`, {why}. Check what was done (spec 8.5)",
            self.event,
            self.call.name()
        )
    }
}

/// `args` as text, to compare a send's with its event's.
fn shown(args: &[Tree]) -> Vec<String> {
    args.iter().map(|a| json::write(a, 0)).collect()
}

/// The events in the file at `path`, none when there is no file.
fn events_at(path: &Path) -> Result<Vec<Unfinished>, String> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(file::read(&text).events),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(format!(
            "{} can't be read: {e}",
            crate::files::shown_path(path)
        )),
    }
}

impl Journal {
    /// The handler of `event` sends `name` (`Clerk.refund`) with `args` at
    /// `place`, inside the call `outer` if any: numbered as a call is.
    /// `None` outside an event; `Err` stops the event, as for a call.
    pub fn send(
        &mut self,
        event: i64,
        place: &mut Place,
        outer: Option<&Call>,
        name: &str,
        args: &Tree,
    ) -> Result<Option<Send>, String> {
        let Some(c) = self.of(event) else {
            return Ok(None);
        };
        let (again, word) = (c.again, letters(c.salt.hash(b"send")));
        if !c.sends {
            let why = format!(
                "event #{event} can't go on: it began with Kavach 1.0.1 or older, which didn't note what a handler sends, so `{name}` may have been sent before the stop. Check what was done (spec 8.5)"
            );
            return Err(self.stop(event, why));
        }
        let (call, noted) = self.call(event, place, outer, name, args)?;
        let journal = std::path::absolute(&self.path).unwrap_or_else(|_| self.path.clone());
        let by = Sender {
            key: Journal::key(&call, &self.agent),
            word,
            journal: journal.to_string_lossy().into_owned(),
        };
        Ok(Some(Send {
            event,
            call,
            by,
            again,
            noted,
        }))
    }

    /// `event` can't go on, for `why`, which is given back: each call it
    /// still makes is refused, and it stays unfinished.
    pub fn stop(&mut self, event: i64, why: String) -> String {
        if let Some(c) = self.of(event) {
            c.stopped.get_or_insert_with(|| why.clone());
        }
        why
    }

    /// Send `send` of another agent reaches this one's `handler` with
    /// `args`: how its event starts. `Err` is for the sender's event to
    /// stop: nobody can tell how the send ended, or it was another one.
    pub fn sent(&mut self, send: &Send, handler: &str, args: &[Tree]) -> Result<Sent, String> {
        let new = Ok(Sent::Starts(Start::New(Some(send.by.clone()))));
        if !send.again {
            return new;
        }
        let mut in_use = lock(&self.shared);
        let of_send = |path: &Path| {
            let events = events_at(path).map_err(|why| send.stops(&why))?;
            let same = |e: &Unfinished| e.by.as_ref().is_some_and(|by| by.same(&send.by));
            Ok::<_, String>(events.into_iter().rev().find(same))
        };
        let Some(u) = of_send(&self.path)? else {
            if let Some(u) = of_send(&self.path.with_file_name("set-aside"))? {
                let why = format!("event #{} of {} was set aside", u.event, self.agent);
                return Err(send.stops(&why));
            }
            return match send.noted {
                Some(_) => Err(send.stops(&format!(
                    "which ended before the stop, the journal of {} has no event",
                    self.agent
                ))),
                None => new,
            };
        };
        if u.handler != handler || shown(&u.args) != shown(args) {
            return Err(send.stops(&format!(
                "event #{} of {} has another handler or other arguments",
                u.event, self.agent
            )));
        }
        if !in_use.running.insert(u.event) {
            return Ok(Sent::Running(u.event));
        }
        Ok(Sent::Starts(Start::Again(Box::new(u))))
    }

    /// The handler that `send` ran returned, with a value or an error, or
    /// panicked with a text: the sender's journal notes it.
    pub fn send_ended(&mut self, send: &Send, panicked: Option<&str>) -> Result<(), String> {
        if send.noted.is_some() {
            return Ok(());
        }
        let outcome = match panicked {
            None => Outcome::Ok(Tree::Null),
            Some(why) => Outcome::Err(Tree::Text(why.to_string())),
        };
        self.record(&send.call, outcome)
    }

    /// The event that `send` found had ended, and stopped with `why` when
    /// it ran again: the sender's event stops, as nobody can tell how the
    /// send ended.
    pub fn send_stopped(&mut self, send: &Send, why: &str) -> String {
        let why = format!("its event had ended, and now stops: {why}");
        self.stop(send.event, send.stops(&why))
    }

    /// Whether `event` of this journal has ended.
    pub fn has_ended(&self, event: i64) -> bool {
        let events = events_at(&self.path).unwrap_or_default();
        !events.iter().any(|e| e.event == event && !e.ended)
    }
}

/// The journals of senders, read once while a receiver's is opened.
#[derive(Default)]
pub(super) struct Senders(HashMap<String, Option<Vec<Unfinished>>>);

impl Senders {
    /// Whether the event that made send `by` may run again and ask for the
    /// send's event: it hasn't ended, or its own sender may ask for it.
    /// Yes when its journal can't be read: an event too many is kept.
    pub(super) fn may_ask(&mut self, by: &Sender) -> bool {
        let mut by = by.clone();
        // The events go back in time, so this ends; a damaged file may not.
        for _ in 0..1000 {
            let events = self.0.entry(by.journal.clone()).or_insert_with(|| {
                let text = std::fs::read_to_string(&by.journal).ok()?;
                Some(file::read(&text).events)
            });
            let Some(events) = events else { return true };
            let number = by.key.rsplit('-').nth(1).and_then(|n| n.parse().ok());
            let word = |e: &Unfinished| e.salt.map(|s| letters(s.hash(b"send")));
            let sender = (events.iter())
                .find(|e| Some(e.event) == number && word(e).as_ref() == Some(&by.word));
            match sender {
                None => return false,
                Some(e) if !e.ended => return true,
                Some(e) => match &e.by {
                    None => return false,
                    Some(next) => by = next.clone(),
                },
            }
        }
        true
    }
}
