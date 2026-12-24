// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! An agent's limit rules (spec 8.3): what each limits, and its window.
//! What they counted is in `totals.rs`.

use std::time::Duration;

/// One limit rule: what it limits, how (as written), and its window.
#[derive(Debug)]
pub struct Rule {
    /// `Payments.refund`, or `Ai` for a whole capability.
    pub target: String,
    /// `sum(amount) <= 100 per day`.
    pub text: String,
    pub(super) window: Option<Duration>,
}

impl Rule {
    /// A rule; `per` is its window's unit (`day`), if it has one.
    pub fn new(target: &str, expr: &str, per: Option<&str>) -> Rule {
        Rule {
            target: target.to_string(),
            text: match per {
                Some(p) => format!("{expr} per {p}"),
                None => expr.to_string(),
            },
            window: per.and_then(window),
        }
    }

    /// Its window in milliseconds (`per day`), if it has one.
    pub fn window_ms(&self) -> Option<i64> {
        self.window.map(|w| w.as_millis() as i64)
    }

    /// The key its calls are kept under in the state file: what it limits
    /// and how, so a rule that changed starts again from nothing.
    pub(super) fn key(&self) -> String {
        format!("{}: {}", self.target, self.text)
    }
}

fn window(per: &str) -> Option<Duration> {
    let hour = 3600;
    Some(Duration::from_secs(match per {
        "minute" => 60,
        "hour" => hour,
        "day" => 24 * hour,
        "week" => 7 * 24 * hour,
        "month" => 30 * 24 * hour,
        _ => return None,
    }))
}

/// Whether a rule or approval for `target` covers a call of `call`
/// (`Cap.method`): the method itself, or its whole capability, which may
/// be named through its module (`pay.Payments`, spec 8.3).
pub fn covers(target: &str, call: &str) -> bool {
    let method = |rest: &str| rest.strip_prefix('.').is_some_and(|m| !m.contains('.'));
    target == call || call.strip_prefix(target).is_some_and(method)
}

/// Why `kavach test` refuses a call that would run the own body of a
/// method of the capability `cap` (spec 8.2, 11.8).
pub fn no_own_body_in_test(cap: &str) -> String {
    format!(
        "no implementation of {cap}: its own body never runs in a test, so give the agent one, `start({cap}: …)`"
    )
}
