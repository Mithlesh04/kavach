// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach audit --panics` (spec 11.10): each place of the program that
//! can panic, and what the generated calls of its functions showed of it.
//! Unlike `kavach test`, a function is called on after a failure, so one
//! crash hides no other.

use super::fix_edits::Fix;
use super::found::write_case;
use super::panic_sites::{Site, sites};
use super::targets::Target;
use super::values::Rng;
use super::{Outcome, TestOptions};
use crate::interp::Interp;
use crate::value::Value;
use kavach_ast::Span;

/// One place that can panic, and what is known of it.
#[derive(Clone, Debug)]
pub struct PanicPlace {
    pub at: Span,
    /// The first line of its code.
    pub code: String,
    pub known: Known,
    /// The ways to fix its crash.
    pub fixes: Vec<Fix>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Known {
    /// It panics: for which input, or how.
    Crashes(String),
    /// Calls reached it and none panicked: what speaks for it.
    Safe(String),
    NotReached,
}

/// What the calls showed of one site so far.
#[derive(Clone, Default)]
struct Seen {
    crash: Option<Crash>,
    calls: usize,
}

#[derive(Clone)]
struct Crash {
    message: String,
    /// `for items = []`.
    input: String,
}

/// What the calls showed so far of every site, and of other places that
/// panicked: an overflow, a broken `ensure`.
struct Tally {
    seen: Vec<Seen>,
    others: Vec<(Span, Crash)>,
}

impl<'a> Interp<'a> {
    /// Every place that can panic, in the order of the source, and
    /// whether an agent's scenarios failed (spec 11.6).
    pub(crate) fn panic_places(&mut self, opts: &TestOptions) -> (Vec<PanicPlace>, bool) {
        let sites = sites(self);
        std::rc::Rc::get_mut(&mut self.tables)
            .expect("nothing runs yet")
            .watch(sites.iter().map(|s| key(s.watched)));
        let mut tally = Tally {
            seen: vec![Seen::default(); sites.len()],
            others: Vec::new(),
        };
        let (targets, _) = self.targets(None);
        let mut rng = Rng::new(opts.seed);
        for t in &targets {
            self.filled = t.filled.clone();
            self.try_calls(t, opts, &sites, &mut rng, &mut tally);
        }
        self.filled.clear();
        self.tables.take_reached();
        let agent_failed = self.explore_agents(opts) != 0;
        let explored = self.tables.take_reached();
        let mut crashed = self.tables.crashed.take();
        // The shortest event that crashes at each place.
        crashed.sort_by_key(|(at, _, event)| (key(*at), event.len()));
        crashed.dedup_by_key(|(at, ..)| *at);
        for (at, message, event) in &crashed {
            let crash = Crash {
                message: message.clone(),
                input: format!("for {event}"),
            };
            match sites.iter().position(|s| s.at == *at) {
                Some(n) => tally.seen[n].crash.get_or_insert(crash),
                None if tally.others.iter().any(|(other, _)| other == at) => continue,
                None => {
                    tally.others.push((*at, crash));
                    continue;
                }
            };
        }
        let mut places = Vec::new();
        for (site, seen) in sites.iter().zip(tally.seen) {
            let fixes = (seen.crash.as_ref())
                .map_or(Vec::new(), |crash| self.fixes(&crash.message, site.at));
            let known = match (seen.crash, seen.calls) {
                (Some(crash), _) => Known::Crashes(crash.input),
                (None, 0)
                    if explored.contains(&key(site.watched))
                        && !crashed.iter().any(|(at, ..)| holds(site.at, *at)) =>
                {
                    Known::Safe("no crash in the agents' scenarios".to_string())
                }
                (None, 0) => Known::NotReached,
                (None, n) => Known::Safe(match self.required(site) {
                    Some(require) => format!("safe: {require}"),
                    None if n == 1 => "no crash in 1 generated call".to_string(),
                    None => format!("no crash in {n} generated calls"),
                }),
            };
            places.push(self.shown_place(site.at, known, fixes));
        }
        for (at, crash) in tally.others {
            let what = crash.message.lines().next().unwrap_or("");
            let known = Known::Crashes(format!("{}: {what}", crash.input));
            let fixes = self.fixes(&crash.message, at);
            places.push(self.shown_place(at, known, fixes));
        }
        places.sort_by_key(|p| (p.at.start, p.at.end));
        (places, agent_failed)
    }

    fn shown_place(&self, at: Span, known: Known, fixes: Vec<Fix>) -> PanicPlace {
        let mut lines = self.text(at).lines();
        let first = lines.next().unwrap_or("").trim_end();
        let code = match lines.next() {
            Some(_) => format!("{first} …"),
            None => first.to_string(),
        };
        PanicPlace {
            at,
            code,
            known,
            fixes,
        }
    }

    /// Calls `t` with its found cases and generated arguments, as
    /// `kavach test` does, and notes what each call shows.
    fn try_calls(
        &mut self,
        t: &Target<'a>,
        opts: &TestOptions,
        sites: &[Site],
        rng: &mut Rng,
        tally: &mut Tally,
    ) {
        let saved = (self.found_file(opts, t)).map_or(Vec::new(), |f| Self::saved_cases(&f));
        let start = format!("{}(", t.name);
        for line in saved.iter().filter(|l| l.starts_with(&start)) {
            if let Some(args) = self.read_case(t, line)
                && self.broken_in(&args).is_none()
                && !self.try_call(t, args, opts, sites, tally).0
            {
                return;
            }
        }
        let cases = if t.params.is_empty() { 1 } else { opts.cases };
        let (mut valid, mut k) = (0, 0);
        while valid < cases && k < cases * 5 {
            k += 1;
            let Some(args) = self.arguments(t, k - 1, rng) else {
                continue;
            };
            match self.try_call(t, args, opts, sites, tally) {
                (false, _) => return,
                (true, was_valid) => valid += usize::from(was_valid),
            }
        }
    }

    /// One call of `t`: whether more calls make sense, and whether `args`
    /// met its `require`.
    fn try_call(
        &mut self,
        t: &Target<'a>,
        args: Vec<Value<'a>>,
        opts: &TestOptions,
        sites: &[Site],
        tally: &mut Tally,
    ) -> (bool, bool) {
        let crash = match self.watched_call(t, &args, opts, sites) {
            Outcome::Native | Outcome::TooMuch(_) => return (false, false),
            Outcome::Invalid => return (true, false),
            Outcome::Pass => None,
            Outcome::Fail(message, at) => Some((message, at)),
        };
        let reached = self.tables.take_reached();
        for (site, seen) in sites.iter().zip(&mut tally.seen) {
            // What holds the place that panicked didn't finish.
            let whole = crash.as_ref().is_none_or(|(_, c)| !holds(site.at, *c));
            seen.calls += usize::from(whole && reached.contains(&key(site.watched)));
        }
        let Some((message, at)) = crash else {
            return (true, true);
        };
        let site = sites.iter().position(|s| s.at == at);
        let known = match site {
            Some(n) => tally.seen[n].crash.is_some(),
            None => tally.others.iter().any(|(other, _)| *other == at),
        };
        if !known {
            let args = self.crashing_args(t, args, at, opts, sites);
            // The message of the input shown, not of the first found.
            let message = match self.watched_call(t, &args, opts, sites) {
                Outcome::Fail(m, _) => m,
                _ => message,
            };
            let input = self.input(t, &args, at);
            let crash = Crash { message, input };
            match site {
                Some(n) => tally.seen[n].crash = Some(crash),
                None => tally.others.push((at, crash)),
            }
        }
        (true, true)
    }

    /// Calls `t`: a failure's place is the site it is about, when it is
    /// one. A broken `require` is its caller's, so it is about the call.
    fn watched_call(
        &mut self,
        t: &Target<'a>,
        args: &[Value<'a>],
        opts: &TestOptions,
        sites: &[Site],
    ) -> Outcome {
        self.tables.take_reached();
        let outcome = self.run_case(t, args, opts.step_budget);
        let call = self.panic_trail.innermost();
        let at_call = |at: Span| {
            let is_site = |s: &&Site| Some(s.at) == call && s.requires.contains(&key(at));
            sites.iter().find(is_site).map(|s| s.at)
        };
        match outcome {
            Outcome::Fail(m, at) => Outcome::Fail(m, at_call(at).unwrap_or(at)),
            // Its own `require`, broken by a call of itself further in.
            Outcome::Invalid => {
                let mut own = t.f.requires.iter().map(|r| r.span);
                match own.find_map(at_call) {
                    Some(at) => Outcome::Fail("contract failed: require".to_string(), at),
                    None => Outcome::Invalid,
                }
            }
            other => other,
        }
    }

    /// The smallest arguments of `t` that still panic at `at`.
    fn crashing_args(
        &mut self,
        t: &Target<'a>,
        args: Vec<Value<'a>>,
        at: Span,
        opts: &TestOptions,
        sites: &[Site],
    ) -> Vec<Value<'a>> {
        let mut args = args;
        let mut tries = 0;
        'smaller: while tries < 2_000 {
            for p in 0..args.len() {
                for smaller in self.smaller(&args[p]) {
                    tries += 1;
                    let mut tried = args.clone();
                    tried[p] = smaller;
                    match self.watched_call(t, &tried, opts, sites) {
                        Outcome::Fail(_, there) if there == at => {
                            args = tried;
                            continue 'smaller;
                        }
                        Outcome::TooMuch(_) => break 'smaller,
                        _ => {}
                    }
                }
            }
            break;
        }
        args
    }

    /// `for items = []`: the arguments of `t` that panic at `at`. A place
    /// in another function names the call: `for first([])`.
    fn input(&self, t: &Target<'a>, args: &[Value<'a>], at: Span) -> String {
        let here =
            t.f.body
                .as_ref()
                .is_some_and(|b| t.f.name.span.start <= at.start && at.end <= b.span.end);
        if !here || t.has_self {
            return format!("for {}", write_case(self, &t.name, args));
        }
        if args.is_empty() {
            return "each time it runs".to_string();
        }
        let names = t.f.params.iter().map(|p| p.name.name.as_str());
        let shown: Vec<String> = (names.zip(args))
            .map(|(n, v)| format!("{n} = {}", self.code_of(v)))
            .collect();
        format!("for {}", shown.join(", "))
    }

    /// The `require`s of the function `site` is in that speak of what the
    /// site is about: `require not orders.is_empty()` for `orders[0]`.
    fn required(&self, site: &Site) -> Option<String> {
        let about = words(self.text(site.about?));
        let f = site.inside?;
        let params: Vec<&str> = (f.params.iter())
            .map(|p| p.name.name.as_str())
            .filter(|p| about.contains(p))
            .collect();
        let speaks = |text: &str| words(text).iter().any(|w| params.contains(w));
        let requires: Vec<String> = (f.requires.iter())
            .map(|r| self.text(r.span))
            .filter(|text| speaks(text))
            .map(|text| {
                format!(
                    "require {}",
                    text.split_whitespace().collect::<Vec<_>>().join(" ")
                )
            })
            .collect();
        (!requires.is_empty()).then(|| requires.join(", "))
    }
}

pub(crate) fn key(at: Span) -> (u32, u32) {
    (at.start, at.end)
}

fn holds(outer: Span, inner: Span) -> bool {
    outer.start <= inner.start && inner.end <= outer.end
}

/// The names and words in `text`.
fn words(text: &str) -> Vec<&str> {
    let part = |c: char| !(c.is_alphanumeric() || c == '_');
    text.split(part).filter(|w| !w.is_empty()).collect()
}
