// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The report of an agent's exploration (spec 11.6): its scenarios and
//! whether they held, a line for each `limit` rule and `approve`, the
//! checks every scenario passed, and the findings for a reviewer.

use super::explore::Tally;
use crate::interp::Interp;
use kavach_ast::AgentDecl;

impl<'a> Interp<'a> {
    /// Prints `a`'s report after `ran` scenarios: whether it failed.
    pub(super) fn report(
        &mut self,
        a: &'a AgentDecl,
        ran: usize,
        tally: &Tally,
        failure: Option<String>,
    ) -> bool {
        let mark = if failure.is_some() { "✗" } else { "✓" };
        let mut text = format!("{}   {}   {mark}\n", a.name.name, scenarios(ran));
        if let Some(why) = &failure {
            text.push_str(&format!("  ✗ {why}\n"));
        }
        let (rules, _, approvals) = self.guards(&a.members);
        for (i, rule) in rules.iter().enumerate() {
            let shown = format!("limit {}: {}", rule.target, rule.text);
            text.push_str(&match tally.rules.get(&i) {
                None => format!("  ! {shown}: never reached in {}\n", scenarios(ran)),
                Some([allowed, _, broken]) if *broken > 0 => format!(
                    "  ! {shown}: {allowed} calls allowed, {broken} broke it and ran: observe mode only reports it (8.5)\n"
                ),
                Some([allowed, refused, _]) => {
                    format!("  ✓ {shown}: {allowed} calls allowed, {refused} refused\n")
                }
            });
        }
        for (k, shown) in self.approval_texts(&approvals).into_iter().enumerate() {
            text.push_str(&match tally.approvals.get(&k) {
                None => format!("  ! {shown}: never asked in {}\n", scenarios(ran)),
                Some([asked, 0, 0, 0]) => {
                    format!(
                        "  ✓ {shown}: needed {asked} times: observe mode only reports it (8.5)\n"
                    )
                }
                Some([_, yes, no, late]) => {
                    format!("  ✓ {shown}: {yes} approved, {no} rejected, {late} timed out\n")
                }
            });
        }
        if failure.is_none() {
            text.push_str("  ✓ no secret reached the audit log, a prompt or the output\n");
            text.push_str("  ✓ every capability call is in the audit log\n");
        }
        for ((ok, failed), n) in &tally.pairs {
            text.push_str(&format!(
                "  ! {failed} fails after {ok} succeeded in {}, and the event ends there. Is this intended?\n",
                scenarios(*n)
            ));
        }
        self.out.push_str(&text);
        failure.is_some()
    }
}

/// `1 scenario`, `2 scenarios`.
fn scenarios(n: usize) -> String {
    match n {
        1 => "1 scenario".into(),
        n => format!("{n} scenarios"),
    }
}
