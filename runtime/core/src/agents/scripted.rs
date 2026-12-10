// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A `test` block's answers to approval requests, `approvals: [yes, no]`
//! (spec 11.8): each request takes the next, in order, in both runtimes.

use super::Answered;
use std::collections::VecDeque;

/// The answers left, how many were given, and whether a request came
/// after the last.
#[derive(Debug, Default)]
pub struct ScriptedApprovals {
    left: VecDeque<bool>,
    given: usize,
    ran_out: bool,
}

impl ScriptedApprovals {
    /// `true` for `yes`, in order.
    pub fn new(answers: &[bool]) -> Self {
        ScriptedApprovals {
            left: answers.iter().copied().collect(),
            given: answers.len(),
            ran_out: false,
        }
    }

    /// The next answer, for `Guard::step_answered`. A request after the
    /// last is rejected, and marked: the caller panics with
    /// [`Self::ran_out`]'s message.
    pub fn answer(&mut self) -> Answered {
        match self.left.pop_front() {
            Some(true) => Answered::Approved,
            Some(false) => Answered::Rejected,
            None => {
                self.ran_out = true;
                Answered::Rejected
            }
        }
    }

    /// The panic of a request after the last answer, once one came.
    pub fn ran_out(&self) -> Option<String> {
        let given = self.given;
        self.ran_out
            .then(|| format!("the test's scripted approvals ran out ({given} given)"))
    }

    /// Why the test fails at its end, if it does: a request came after
    /// the last answer, or answers were left.
    pub fn unfinished(&self) -> Option<String> {
        let (given, left) = (self.given, self.left.len());
        self.ran_out().or_else(|| {
            (left > 0).then(|| {
                format!(
                    "the test used {} of its {given} scripted approvals",
                    given - left
                )
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each answer in order, then what the end of the test says.
    #[test]
    fn answers_are_taken_in_order() {
        let cases: [(&[bool], usize, Option<&str>); 4] = [
            (&[true, false], 2, None),
            (
                &[true, false],
                1,
                Some("the test used 1 of its 2 scripted approvals"),
            ),
            (
                &[true],
                2,
                Some("the test's scripted approvals ran out (1 given)"),
            ),
            (&[], 0, None),
        ];
        for (answers, asked, want) in cases {
            let mut s = ScriptedApprovals::new(answers);
            let got: Vec<Answered> = (0..asked).map(|_| s.answer()).collect();
            for (i, a) in got.iter().enumerate() {
                let expected = match answers.get(i) {
                    Some(true) => Answered::Approved,
                    _ => Answered::Rejected,
                };
                assert_eq!(*a, expected, "{answers:?}, request {i}");
            }
            assert_eq!(
                s.unfinished().as_deref(),
                want,
                "{answers:?}, {asked} asked"
            );
        }
    }
}
