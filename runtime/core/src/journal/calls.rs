// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The calls of an event, and which outcome in the journal is whose (spec
//! 8.5, decision 0312). While an event's handler runs alone, its calls are
//! numbered 1, 2, 3, and are made again in that order. From its first task
//! on the order is not certain, so a call's number is its content: the
//! method, its arguments, and a count among equal calls. A call gets an
//! outcome only under its own number, so never another call's, and one a
//! crash cut off has the same number again.

use super::{Current, Journal, Outcome};
use crate::json::{self, Tree};
use std::hash::Hasher;

/// Where a task of an event is: which task, and how many calls, clock
/// reads and waits it made. The code alone decides it, so it is the same
/// in a second run.
#[derive(Clone, Debug, Default)]
pub struct Place {
    /// `2.1`: the first task that the handler's second task spawned; empty
    /// for the handler.
    task: String,
    made: u32,
    spawned: u32,
}

impl Place {
    /// A handler that starts.
    pub fn handler() -> Place {
        Place::default()
    }

    /// The task spawned here now.
    pub fn spawn(&mut self) -> Place {
        self.spawned += 1;
        let task = match self.task.as_str() {
            "" => self.spawned.to_string(),
            task => format!("{task}.{}", self.spawned),
        };
        Place {
            task,
            ..Place::default()
        }
    }

    /// Whether only the handler runs, as it has spawned no task yet.
    fn alone(&self) -> bool {
        self.task.is_empty() && self.spawned == 0
    }

    /// The next place here: `2.1:3`, or `:3` in the handler.
    fn next(&mut self) -> String {
        self.made += 1;
        format!("{}:{}", self.task, self.made)
    }

    /// Where the journal says that this task's time limit passed.
    fn limit(&self) -> String {
        format!("{}:0", self.task)
    }
}

/// A capability call, or an `ask`, of an event's handler, or one that the
/// implementation of another call makes.
#[derive(Clone, Debug)]
pub struct Call {
    event: i64,
    /// `2`, or `k3m9q2x7w5t1b`: the call's number in its event.
    number: String,
    name: String,
    /// Its place, once the order isn't certain.
    at: Option<String>,
    /// Made inside another call, whose outcome is what the journal has.
    inside: bool,
}

impl Call {
    pub(super) fn name(&self) -> &str {
        &self.name
    }
}

/// A call made when the order wasn't certain: its outcome, or `None` when
/// it began and nothing says how it ended.
#[derive(Clone, Debug)]
pub(super) struct Numbered {
    pub(super) number: String,
    pub(super) name: String,
    pub(super) at: String,
    pub(super) outcome: Option<Outcome>,
    pub(super) used: bool,
}

/// What passes a time limit, or a wait with one: `time.limit`, with the
/// limit's milliseconds, or `false` when it ended in time.
pub(super) const LIMIT: &str = "time.limit";

/// Whether `name` is a clock read or a wait, and no call.
pub(super) fn is_time(name: &str) -> bool {
    name.starts_with("time.")
}

/// The key that an event's numbers are made with, random for each event:
/// a number is shown in an approval request, and an argument can be a
/// secret that could be guessed from it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Salt(u64, u64);

impl Salt {
    pub(super) fn new() -> Salt {
        use std::hash::BuildHasher;
        // Each has keys of its own from the system's random source.
        let word = || {
            let mut h = std::collections::hash_map::RandomState::new().build_hasher();
            h.write_u64(std::process::id().into());
            h.finish()
        };
        Salt(word(), word())
    }

    /// As the journal has it, with a check that it is whole.
    pub(super) fn text(self) -> String {
        let check = self.hash(b"salt") as u32;
        format!("{:016x}{:016x}{check:08x}", self.0, self.1)
    }

    pub(super) fn read(text: &str) -> Option<Salt> {
        let word = |from: usize| u64::from_str_radix(text.get(from..from + 16)?, 16).ok();
        let salt = Salt(word(0)?, word(16)?);
        (salt.text() == text).then_some(salt)
    }

    #[cfg(test)]
    pub(super) fn read_words(a: u64, b: u64) -> Salt {
        Salt(a, b)
    }

    /// SipHash-2-4, the same in every build: a journal outlives them.
    pub(super) fn hash(self, bytes: &[u8]) -> u64 {
        #[allow(deprecated)]
        let mut h = std::hash::SipHasher::new_with_keys(self.0, self.1);
        h.write(bytes);
        h.finish()
    }
}

/// `n` as 13 letters and digits, with no `x`, which goes before a count,
/// and none of `l`, `o` and `0`.
pub(super) fn letters(n: u64) -> String {
    const LETTERS: &[u8; 32] = b"abcdefghijkmnpqrstuvwyz123456789";
    (0..13)
        .map(|i| LETTERS[(n >> (5 * i)) as usize & 31] as char)
        .collect()
}

/// `args` as the same text in both engines: a zero has no sign.
fn plain(args: &Tree) -> Tree {
    match args {
        Tree::Float(f) => Tree::Float(*f + 0.0),
        Tree::Array(items) => Tree::Array(items.iter().map(plain).collect()),
        Tree::Object(fields) => {
            Tree::Object(fields.iter().map(|(k, v)| (k.clone(), plain(v))).collect())
        }
        other => other.clone(),
    }
}

impl Current {
    /// The number of a call of `name` with `args`, made inside call
    /// `outer` if any: the next one among equal calls.
    fn number(&mut self, outer: &str, name: &str, args: &Tree) -> String {
        let args = json::write(&plain(args), 0);
        let content = format!("{outer}\n{name}\n{args}");
        let hash = self.salt.hash(content.as_bytes());
        let count = self.equal.entry(hash).or_insert(0);
        loop {
            *count += 1;
            let number = match *count {
                1 => letters(hash),
                n => format!("{}x{n}", letters(hash)),
            };
            // One of a task that isn't run again stays that call's.
            if !self.passed_over.contains(&number) {
                return number;
            }
        }
    }

    /// The outcome of the next call in order, which is `name`.
    fn in_order(&mut self, name: &str) -> Result<Option<Outcome>, String> {
        let Some((was, outcome)) = self.recorded.get(self.made) else {
            return Ok(None);
        };
        if was != name {
            return Err(format!(
                "the journal of event #{} recorded `{was}` here, but the handler now calls `{name}`",
                self.event
            ));
        }
        let outcome = outcome.clone();
        self.made += 1;
        Ok(Some(outcome))
    }

    /// Whether lines read in order are left for code at `place`: the
    /// handler's own, as it made its calls alone, or as 1.0.0 wrote them.
    fn ordered_left(&self, place: &Place) -> bool {
        place.task.is_empty() && self.made < self.recorded.len()
    }

    /// The outcome of call `name` made at `at`, numbered `number`; `None`
    /// when it must run. One that began before the stop, or the first one
    /// of its place, may run; another one may not.
    fn numbered(&mut self, name: &str, at: &str, number: &str) -> Result<Option<Outcome>, String> {
        let known = (self.numbered.iter_mut()).find(|n| n.number == number && !n.used);
        if let Some(n) = known {
            n.used = true;
            return Ok(n.outcome.clone());
        }
        // An equal call with another count asked for the same.
        let content = |n: &str| n.split('x').next().map(str::to_string);
        let other = (self.numbered.iter())
            .find(|n| !n.used && n.at == at && content(&n.number) != content(number));
        let Some(other) = other else {
            return Ok(None);
        };
        let what = match other.name == name {
            true => format!("`{name}` is called with other arguments than before the stop"),
            false => format!(
                "the journal recorded `{}` here, but `{name}` is called now",
                other.name
            ),
        };
        Err(format!(
            "event #{} can't go on: {what}, so the call could be made twice. Once a handler has started a task, the arguments of its calls must be the same in a second run: make random values, and read files and settings, before the first task, or in the code that sends the event (spec 8.5)",
            self.event
        ))
    }

    /// The calls whose outcomes nobody asked for: `Pay.refund, Mail.send`.
    pub(super) fn unasked(&self) -> Option<String> {
        let ordered = self.recorded.iter().skip(self.made).map(|(n, _)| n);
        let numbered = (self.numbered.iter())
            .filter(|n| !n.used && n.outcome.is_some())
            .map(|n| &n.name);
        let names: Vec<&str> = (ordered.chain(numbered).map(String::as_str))
            .filter(|n| !is_time(n))
            .collect();
        (!names.is_empty()).then(|| names.join(", "))
    }
}

impl Journal {
    /// A call of `name` with `args` starts at `place` in `event`, inside
    /// the call `outer` if any: the call, and its outcome when the journal
    /// has it, so that it doesn't run. `Err` stops the event: its code
    /// doesn't do what it did before, and a call could be made twice.
    pub fn call(
        &mut self,
        event: i64,
        place: &mut Place,
        outer: Option<&Call>,
        name: &str,
        args: &Tree,
    ) -> Result<(Call, Option<Outcome>), String> {
        let call = |number: String, at: Option<String>| Call {
            event,
            number,
            name: name.to_string(),
            at,
            inside: outer.is_some(),
        };
        let Some(c) = self.of(event) else {
            return Ok((call(String::new(), None), None));
        };
        if let Some(why) = &c.stopped {
            return Err(why.clone());
        }
        if let Some(outer) = outer {
            let number = c.number(&outer.number, name, args);
            return Ok((call(number, None), None));
        }
        let alone = place.alone();
        let at = place.next();
        let found = if alone || c.ordered_left(place) {
            let number = (c.made + 1).to_string();
            match c.in_order(name) {
                // Nothing in order: the program now does here what a task,
                // or the handler beside one, did before.
                Ok(None) => c.numbered(name, &at, "").map(|_| (number, None, None)),
                found => found.map(|o| (number, None, o)),
            }
        } else {
            let number = c.number("", name, args);
            c.numbered(name, &at, &number)
                .map(|o| (number, Some(at), o))
        };
        match found {
            Ok((number, _, None)) if c.ended => {
                let why = format!(
                    "event #{event} ended before the stop, but its journal doesn't say how `{name}` (call {number}) ended"
                );
                c.stopped = Some(why.clone());
                Err(why)
            }
            Ok((number, at, outcome)) => {
                let call = call(number, at);
                if outcome.is_none() {
                    self.began(&call)?;
                }
                Ok((call, outcome))
            }
            Err(why) => {
                c.stopped = Some(why.clone());
                Err(why)
            }
        }
    }

    /// Notes that `call` begins, once the order isn't certain: after a stop
    /// it may run again, and its number stays its own. Not forced to the
    /// disk: when the line is lost, such a call can only stop the event.
    fn began(&mut self, call: &Call) -> Result<(), String> {
        let Some(at) = &call.at else { return Ok(()) };
        let line = Tree::Object(vec![
            ("of".into(), Tree::Int(call.event)),
            ("call".into(), Tree::Text(call.name.clone())),
            ("began".into(), Tree::Bool(true)),
            ("task".into(), Tree::Bool(true)),
            ("number".into(), Tree::Text(call.number.clone())),
            ("at".into(), Tree::Text(at.clone())),
        ]);
        self.write(&line, false)
    }

    /// The key of `call`, made by agent `agent`: the same in the run after
    /// a crash, and no other call's (spec 14.16).
    pub fn key(call: &Call, agent: &str) -> String {
        format!("{agent}-{}-{}", call.event, call.number)
    }

    /// The outcome of a call that ran.
    pub fn record(&mut self, call: &Call, outcome: Outcome) -> Result<(), String> {
        if call.inside {
            return Ok(());
        }
        let Some(c) = self.of(call.event) else {
            return Ok(());
        };
        let Some(at) = &call.at else {
            // In order, so after a restart `made` is past what was recorded.
            c.made += 1;
            return self.line(call.event, &call.name, outcome, None);
        };
        let more = vec![
            ("number".to_string(), Tree::Text(call.number.clone())),
            ("at".to_string(), Tree::Text(at.clone())),
        ];
        self.line(call.event, &call.name, outcome, Some(more))
    }

    /// A clock read or a wait's end, `name`, at `place` (decision 0062):
    /// the moment that the journal has for it, or `now`, written to it.
    pub fn time(
        &mut self,
        event: i64,
        place: &mut Place,
        name: &str,
        now: i64,
    ) -> Result<i64, String> {
        let Some(c) = self.of(event) else {
            return Ok(now);
        };
        if let Some(why) = &c.stopped {
            return Err(why.clone());
        }
        let alone = place.alone();
        let at = place.next();
        if alone || c.ordered_left(place) {
            match c.in_order(name) {
                Ok(Some(Outcome::Ok(Tree::Int(ms)))) => return Ok(ms),
                Ok(Some(_)) => return Ok(now),
                Ok(None) => {}
                Err(why) => {
                    c.stopped = Some(why.clone());
                    return Err(why);
                }
            }
        } else if let Some(Tree::Int(ms)) = c.time_at(name, &at) {
            return Ok(ms);
        }
        let more = match alone {
            true => {
                c.made += 1;
                None
            }
            false => Some(vec![("at".to_string(), Tree::Text(at))]),
        };
        self.line(event, name, Outcome::Ok(Tree::Int(now)), more)?;
        Ok(now)
    }

    /// A wait with a time limit starts at `place`: where it is, for
    /// `waited`, and how it ended in an earlier run: at its limit of so
    /// many milliseconds, or (`Some(None)`) in time. The place is `None`
    /// while the handler runs alone: then nothing else can come first.
    #[allow(clippy::type_complexity)]
    pub fn waits(
        &mut self,
        event: i64,
        place: &mut Place,
    ) -> Option<(String, Option<Option<i64>>)> {
        if place.alone() {
            return None;
        }
        let at = place.next();
        let c = self.of(event)?;
        let was = c.time_at(LIMIT, &at).map(|t| match t {
            Tree::Int(ms) => Some(ms),
            _ => None,
        });
        Some((at, was))
    }

    /// The wait at `at` ended at its limit of `passed` milliseconds, or in
    /// time.
    pub fn waited(&mut self, event: i64, at: &str, passed: Option<i64>) -> Result<(), String> {
        if self.of(event).is_none() {
            return Ok(());
        }
        let how = passed.map_or(Tree::Bool(false), Tree::Int);
        let more = vec![("at".to_string(), Tree::Text(at.to_string()))];
        self.line(event, LIMIT, Outcome::Ok(how), Some(more))
    }

    /// The time limit, in milliseconds, at which the task at `place`
    /// stopped in an earlier run: it isn't run again, and its calls, with
    /// those of the tasks it spawned, keep their numbers.
    pub fn stopped_at(&mut self, event: i64, place: &Place) -> Option<i64> {
        let c = self.of(event)?;
        let Some(Tree::Int(ms)) = c.time_at(LIMIT, &place.limit()) else {
            return None;
        };
        let (own, below) = (format!("{}:", place.task), format!("{}.", place.task));
        for n in &mut c.numbered {
            if n.at.starts_with(&own) || n.at.starts_with(&below) {
                n.used = true;
                c.passed_over.insert(n.number.clone());
            }
        }
        Some(ms)
    }

    /// The task at `place` stops at its time limit of `ms`.
    pub fn stops_at(&mut self, event: i64, place: &Place, ms: i64) -> Result<(), String> {
        self.waited(event, &place.limit(), Some(ms))
    }

    /// Writes an outcome, with `more` fields once the order isn't certain.
    /// `task` is for Kavach 1.0.0, which sets such an event aside.
    fn line(
        &mut self,
        event: i64,
        name: &str,
        outcome: Outcome,
        more: Option<Vec<(String, Tree)>>,
    ) -> Result<(), String> {
        // Of one that ended, everything is written.
        if self.of(event).is_some_and(|c| c.ended) {
            return Ok(());
        }
        let (key, value) = match outcome {
            Outcome::Ok(v) => ("ok", v),
            Outcome::Err(e) => ("error", e),
        };
        let mut line = vec![
            ("of".into(), Tree::Int(event)),
            ("call".into(), Tree::Text(name.into())),
            (key.into(), value),
        ];
        if let Some(more) = more {
            line.push(("task".into(), Tree::Bool(true)));
            line.extend(more);
        }
        self.append(Tree::Object(line))
    }
}

impl Current {
    /// What the journal has for clock read or wait `name` at `at`.
    fn time_at(&self, name: &str, at: &str) -> Option<Tree> {
        let found = self.times.iter().find(|(n, a, _)| n == name && a == at);
        found.map(|(.., value)| value.clone())
    }
}
