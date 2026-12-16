// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What `kavach test` says of agents it explores (spec 11.6).

use super::tested;

/// An agent whose handler starts two tasks, each printing `TEXT` first.
const SPAWNS: &str = "type EmailError = NotSent | Denied(reason: String)
type Note {
    to: String
    secret code: String
}

capability Email {
    fn send(to: String) ! EmailError
}

fn send(note: Note) uses Email, Console {
    print(`TEXT`)
    Email.send(note.to) catch _ => {}
}

agent Bot {
    can Email, Console

    on greet(note: Note) ! Error {
        print(\"handler\")
        const one = spawn send(note)
        const two = spawn send(note)
        try one.wait()
        try two.wait()
    }
}
";

/// A handler that starts tasks is explored as any other (spec 11.6): what
/// it and its tasks print stays out of the report.
#[test]
fn an_agent_that_starts_tasks_is_explored() {
    let out = tested(SPAWNS);
    assert!(out.contains("Bot   200 scenarios   ✓"), "{out}");
    assert!(!out.contains("handler") && !out.contains("TEXT"), "{out}");
}

/// A secret that a task prints is found in the scenario's output.
#[test]
fn a_secret_a_task_prints_is_found() {
    let out = tested(&SPAWNS.replace("TEXT", "{reveal(note.code)}"));
    assert!(out.contains("a secret reached the output"), "{out}");
}

/// A plain field with the text the generator also gives a secret is no
/// secret that got out (spec 11.6); a secret that does is still found.
#[test]
fn a_plain_text_is_not_taken_for_a_secret() {
    let src = "type PayError = Declined | Denied(reason: String)
type Order {
    note: String
    secret card: String
}

capability Payments {
    fn refund(note: String) ! PayError
}

agent Desk {
    can Payments

    on refund(order: Order, name: String) ! Error {
        try Payments.refund(order.note)
        try Payments.refund(name)
    }
}
";
    for seed in 1..=10 {
        let run = |src: &str| {
            let compiled = kavach_driver::compile(src, "desk.kav", Default::default());
            assert!(!compiled.has_errors(), "{}", compiled.render());
            let opts = crate::TestOptions {
                seed,
                ..Default::default()
            };
            crate::test(&compiled, &opts).stdout
        };
        let out = run(src);
        assert!(
            out.contains("Desk   200 scenarios   ✓"),
            "seed {seed}: {out}"
        );
        let out = run(&src.replace("(name)", "(reveal(order.card))"));
        let found = "a secret reached the audit log";
        assert!(out.contains(found), "seed {seed}: {out}");
    }
}

/// The numbers in an agent's rules are tried in what `ask` answers too
/// (spec 11.6), so `approve` is reached when the model gives the amount,
/// also as a `Decimal`.
#[test]
fn an_answer_reaches_the_rules() {
    let src = "type PayError = Declined | Denied(reason: String)
type Plan {
    refund: Decimal
    why: String
}

capability Payments {
    fn refund(amount: Decimal) ! PayError
}

agent Desk {
    can Ai, Payments.refund

    limit Payments.refund {
        amount <= 200
    }
    approve Payments.refund when amount > 50 by \"finance\"

    on ask_back(note: String) -> String ! Error {
        const plan = try ask<Plan>(`Refund? {note}`)
        try Payments.refund(plan.refund)
        plan.why
    }
}
";
    let compiled = kavach_driver::compile(src, "desk.kav", Default::default());
    assert!(!compiled.has_errors(), "{}", compiled.render());
    for seed in [1, 2, 7] {
        let opts = crate::TestOptions {
            seed,
            ..Default::default()
        };
        let out = crate::test(&compiled, &opts).stdout;
        assert!(
            out.contains("✓ approve Payments.refund"),
            "seed {seed}: {out}"
        );
        assert!(!out.contains("never asked"), "seed {seed}: {out}");
    }
}

/// A limited number in what `ask` answers (spec 2.1) is generated as any
/// other, and always fits its type.
#[test]
fn limited_numbers_are_answered() {
    let src = "type Plan {
    refund: Decimal<digits: 8, places: 2>
    tiny: Decimal<digits: 2, places: 2>
    share: Int<range: 1..=100>
    code: UInt<bits: 12>
    fee: Fee
}
type Fee = distinct Decimal<digits: 4, places: 1>

fn kept(x: Decimal<digits: 5, places: 2>) -> Decimal
    ensure result <= 999.99 and result >= -999.99 and result.round(2) == result
{
    Decimal(x)
}

agent Desk {
    can Ai

    on ask_back(note: String) -> Decimal ! Error {
        const plan = try ask<Plan>(`Refund? {note}`)
        const refund = Decimal(plan.refund)
        assert refund <= 999_999.99 and refund >= -999_999.99 and refund.round(2) == refund
        assert Decimal(plan.tiny) < 1 and Decimal(plan.tiny) > -1
        assert plan.share >= 1 and plan.share <= 100 and plan.code <= 4095
        refund
    }
}
";
    let compiled = kavach_driver::compile(src, "desk.kav", Default::default());
    assert!(!compiled.has_errors(), "{}", compiled.render());
    let out = crate::test(&compiled, &Default::default()).stdout;
    assert!(out.contains("Desk   200 scenarios   ✓"), "{out}");
    assert!(out.contains("✓ kept  200 cases"), "{out}");
}

/// A handler that starts another agent (spec 8.8): that one's calls are in
/// its own audit log, so none is missing from the explored agent's.
#[test]
fn an_agent_may_start_another() {
    let out = tested(
        "type EmailError = NotSent | Denied(reason: String)

capability Email {
    fn send(to: String) ! EmailError
}

type Post: Email {
    fn send(self, to: String) ! EmailError {}
}

agent Clerk {
    can Email.send

    on write(to: String) ! Error {
        try Email.send(to)
    }
}

agent Boss {
    can Email.send

    on ask(to: String) ! Error {
        try Email.send(to)
        try Clerk.start(Email: Post()).write(to)
    }
}
",
    );
    assert!(out.contains("Boss   200 scenarios   ✓"), "{out}");
}

/// A call that a handler makes in a task is the scenario's as any other
/// (spec 11.6): it gets a fake answer, and its rules count as reached.
#[test]
fn a_call_in_a_task_reaches_the_rules() {
    let out = tested(
        "type PriceError = Unknown | Denied(reason: String)

capability Shops {
    fn price(item: Int) -> Int ! PriceError
}

agent Buyer {
    can Shops.price

    limit Shops.price {
        item <= 100
    }
    approve Shops.price when item > 50 by \"finance\"

    on ask(item: Int) -> Int ! Error {
        try (spawn Shops.price(item)).wait()
    }
}
",
    );
    assert!(out.contains("Buyer   200 scenarios   ✓"), "{out}");
    assert!(out.contains("✓ limit Shops.price: item <= 100"), "{out}");
    assert!(out.contains("✓ approve Shops.price"), "{out}");
}

/// A capability's own body never runs in a test (spec 8.2), so the report
/// names it, and the run doesn't fail for it.
#[test]
fn a_capabilitys_body_is_listed() {
    let src = "type BookError = Full | Denied(reason: String)

capability Carrier {
    fn book(items: Int) -> Int ! BookError {
        panic(\"booked\")
    }
}

agent Desk {
    can Carrier.book

    on send(items: Int) -> Int ! BookError {
        try Carrier.book(items)
    }
}
";
    let compiled = kavach_driver::compile(src, "desk.kav", Default::default());
    assert!(!compiled.has_errors(), "{}", compiled.render());
    let out = crate::test(&compiled, &Default::default());
    let line = "\n  not generated: Carrier.book: a capability's own body, which never runs in a test (8.2)\n";
    assert!(out.stdout.contains(line), "{}", out.stdout);
    assert_eq!(out.exit_code, 0, "{}", out.stdout);
}
