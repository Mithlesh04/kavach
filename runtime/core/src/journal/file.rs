// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A journal's file, read back: the events that its lines tell of.

use super::calls::{Numbered, Salt, is_time};
use super::sends::Sender;
use super::{Outcome, Unfinished};
use crate::json::{self, Tree};

/// What a journal's lines say.
pub(super) struct Lines {
    /// The events that never ended, and those that ended but that another
    /// agent sent, in order.
    pub(super) events: Vec<Unfinished>,
    /// The next event's number.
    pub(super) next: i64,
    /// Whether some lines are of no more use.
    pub(super) dropped: bool,
}

/// Reads the lines of `text`.
pub(super) fn read(text: &str) -> Lines {
    let mut events: Vec<Unfinished> = Vec::new();
    let (mut next, mut dropped) = (1, false);
    for line in text.lines() {
        let Ok(t) = json::parse(line, &json::Limits::default()) else {
            dropped = true; // a line cut off by a crash
            continue;
        };
        if let (Some(Tree::Int(n)), Some(Tree::Text(h))) =
            (field(&t, "event"), field(&t, "handler"))
        {
            let args = match field(&t, "args") {
                Some(Tree::Array(a)) => a.clone(),
                _ => Vec::new(),
            };
            next = next.max(n + 1);
            events.push(Unfinished {
                event: *n,
                handler: h.clone(),
                args,
                calls: Vec::new(),
                numbered: Vec::new(),
                times: Vec::new(),
                salt: salt_of(&t),
                lines: vec![line.to_string()],
                again: 0,
                unnumbered: false,
                sends: field(&t, "sends").is_some(),
                by: Sender::read(&t),
                ended: false,
            });
        } else if let (Some(Tree::Int(n)), Some(Tree::Text(call))) =
            (field(&t, "of"), field(&t, "call"))
        {
            if let Some(e) = events.iter_mut().rev().find(|e| e.event == *n) {
                e.outcome(call, &t);
                e.lines.push(line.to_string());
            }
        } else if let Some(Tree::Int(n)) = field(&t, "again") {
            if let Some(e) = events.iter_mut().rev().find(|e| e.event == *n) {
                e.again += 1;
                e.salt = e.salt.or(salt_of(&t));
                e.lines.push(line.to_string());
            }
        } else if let Some(Tree::Int(n)) = field(&t, "done") {
            match events.iter_mut().rev().find(|e| e.event == *n) {
                Some(e) if e.by.is_some() => {
                    e.ended = true;
                    e.lines.push(line.to_string());
                }
                _ => {
                    events.retain(|e| e.event != *n);
                    dropped = true;
                }
            }
        } else if let Some(Tree::Int(n)) = field(&t, "next") {
            next = next.max(*n);
        }
    }
    Lines {
        events,
        next,
        dropped,
    }
}

pub(super) fn field<'t>(t: &'t Tree, name: &str) -> Option<&'t Tree> {
    match t {
        Tree::Object(fs) => fs.iter().find(|(k, _)| k == name).map(|(_, v)| v),
        _ => None,
    }
}

/// The salt in an event's line, when it is there and whole.
fn salt_of(t: &Tree) -> Option<Salt> {
    match field(t, "salt") {
        Some(Tree::Text(salt)) => Salt::read(salt),
        _ => None,
    }
}

impl Unfinished {
    /// Reads line `t`, the outcome of `call`.
    fn outcome(&mut self, call: &str, t: &Tree) {
        let text = |name: &str| match field(t, name) {
            Some(Tree::Text(s)) => Some(s.clone()),
            _ => None,
        };
        let outcome = match (field(t, "ok"), field(t, "error"), field(t, "began")) {
            (_, Some(e), _) => Some(Outcome::Err(e.clone())),
            (Some(v), None, _) => Some(Outcome::Ok(v.clone())),
            (None, None, Some(_)) => None,
            (None, None, None) => Some(Outcome::Ok(Tree::Null)),
        };
        match (text("at"), text("number"), outcome) {
            (Some(at), Some(number), outcome) => {
                let began = self.numbered.iter().position(|n| n.number == number);
                let call = Numbered {
                    number,
                    name: call.to_string(),
                    at,
                    outcome,
                    used: false,
                };
                match began {
                    // It ended, or began again after a stop.
                    Some(i) if call.outcome.is_some() => self.numbered[i] = call,
                    Some(_) => {}
                    None => self.numbered.push(call),
                }
            }
            (Some(at), None, Some(Outcome::Ok(value))) if is_time(call) => {
                self.times.push((call.to_string(), at, value));
            }
            (None, None, Some(outcome)) if field(t, "task").is_none() => {
                self.calls.push((call.to_string(), outcome));
            }
            _ => self.unnumbered = true,
        }
    }
}
