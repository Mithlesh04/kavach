// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! One request, one call (spec 8.3): calls made at the same time in
//! tasks, or one inside another, each wait for an answer of their own, so
//! an answer never lets a call through that the person didn't see.

use crate::setup::{Way, answer, output, project_of, start, wait_for_requests};
use std::path::Path;

const PROGRAM: &str = "use std.cli
use std.time

type PayError = Declined | Denied(reason: String)

capability Payments {
    fn pay(amount: Int) -> Int ! PayError {
        print(`[pay] {amount}`)
        amount
    }
}

capability Orders {
    fn order(amount: Int) -> Int ! PayError uses Payments {
        print(`[order] {amount}`)
        try Payments.pay(amount)
    }
}

agent Bot {
    can Payments.pay, Orders.order
    approve Payments.pay when amount > 10 by \"finance\"
    approve Payments.pay when amount > 1000 by \"director\"
    approve Orders.order when amount > 10 by \"finance\"

    on both(a: Int, b: Int) -> String ! Error {
        const x = spawn Payments.pay(a)
        const y = SPAWN Payments.pay(b)
        const p = x.wait() catch _ => 0
        const q = y.wait() catch _ => 0
        `{p} {q}`
    }

    on nested(amount: Int) -> Int ! Error {
        try Orders.order(amount)
    }
}

fn main() {
    const bot = Bot.start()
    const how = cli.args()
    if how.contains(\"wait\") {
        time.sleep(12.seconds)
    }
    if how.contains(\"different\") {
        print(bot.both(60, 5000) catch e => `{e}`)
    }
    if how.contains(\"equal\") {
        print(bot.both(60, 60) catch e => `{e}`)
    }
    if how.contains(\"nested\") {
        print(bot.nested(70) catch e => {
            print(`{e}`)
            0
        })
    }
}
";

/// The requests waiting: each number, and the call it shows.
fn requests(dir: &Path) -> Vec<(String, String)> {
    (answer(dir, &["approvals"]).lines())
        .filter(|l| l.contains("  asked "))
        .map(|l| {
            let mut parts = l.split("  ");
            let mut next = || parts.next().unwrap_or_default().trim().to_string();
            (next(), next())
        })
        .collect()
}

/// Waits for the request of `call`, other than the one numbered `old`.
fn id_of(dir: &Path, call: &str, old: &str) -> String {
    for _ in 0..600 {
        let found = requests(dir);
        if let Some((id, _)) = found.iter().find(|(id, c)| c == call && id != old) {
            return id.clone();
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    panic!("no {call} but {old} in {:?}", requests(dir))
}

const WAYS: [(Way, &str); 4] = [
    (Way::Interpreted, "spawn"),
    (Way::Native, "spawn"),
    (Way::Interpreted, "spawn cores"),
    (Way::Native, "spawn cores"),
];

#[test]
fn an_answer_is_for_the_call_it_shows() {
    for (n, (way, spawn)) in WAYS.into_iter().enumerate() {
        let dir = project_of(&format!("alike-{n}"), &PROGRAM.replace("SPAWN", spawn));
        let child = start(&dir, way, &["different"]);
        let small = id_of(&dir, "Payments.pay(amount: 60)", "");
        let large = id_of(&dir, "Payments.pay(amount: 5000)", "");
        assert_ne!(small, large);
        answer(&dir, &["approve", &small, "--as", "anna"]);
        // The other still waits: finance says yes, the director no.
        std::thread::sleep(std::time::Duration::from_millis(2500));
        assert_eq!(id_of(&dir, "Payments.pay(amount: 5000)", ""), large);
        answer(&dir, &["approve", &large, "--as", "anna"]);
        let second = id_of(&dir, "Payments.pay(amount: 5000)", &large);
        answer(&dir, &["deny", &second, "--as", "liam"]);
        let (out, code) = output(child);
        assert_eq!(out, "[pay] 60\n60 0\n", "{way:?} {spawn}");
        assert_eq!(code, Some(0));
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[test]
fn equal_calls_wait_for_an_answer_each() {
    for (n, (way, spawn)) in WAYS.into_iter().enumerate() {
        let dir = project_of(&format!("equal-{n}"), &PROGRAM.replace("SPAWN", spawn));
        let child = start(&dir, way, &["equal"]);
        wait_for_requests(&dir, 2);
        let ids = requests(&dir);
        assert_ne!(ids[0].0, ids[1].0);
        answer(&dir, &["approve", &ids[0].0, "--as", "anna"]);
        answer(&dir, &["deny", &ids[1].0, "--as", "anna"]);
        let (out, _) = output(child);
        assert_eq!(
            out.matches("[pay] 60\n").count(),
            1,
            "{way:?} {spawn}: {out}"
        );
        assert!(out.ends_with("60 0\n") || out.ends_with("0 60\n"), "{out}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[test]
fn a_call_inside_another_has_its_own_request() {
    for (n, way) in [Way::Interpreted, Way::Native].into_iter().enumerate() {
        let dir = project_of(&format!("inside-{n}"), &PROGRAM.replace("SPAWN", "spawn"));
        let child = start(&dir, way, &["nested"]);
        let outer = id_of(&dir, "Orders.order(amount: 70)", "");
        answer(&dir, &["approve", &outer, "--as", "anna"]);
        let inner = id_of(&dir, "Payments.pay(amount: 70)", "");
        assert_ne!(inner, outer);
        answer(&dir, &["deny", &inner, "--as", "anna"]);
        let (out, _) = output(child);
        assert!(out.starts_with("[order] 70\n"), "{way:?}: {out}");
        assert!(!out.contains("[pay]"), "{way:?}: {out}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// One of two calls in tasks was approved and made when the program is
/// killed: after the restart the other still waits under the number the
/// person was given, and the first isn't made or asked for again.
#[test]
fn a_call_in_a_task_waits_across_a_restart() {
    for (n, (first, then)) in [
        (Way::Interpreted, Way::Interpreted),
        (Way::Native, Way::Native),
        (Way::Interpreted, Way::Native),
        (Way::Native, Way::Interpreted),
    ]
    .into_iter()
    .enumerate()
    {
        let dir = project_of(&format!("killed-{n}"), &PROGRAM.replace("SPAWN", "spawn"));
        let mut child = start(&dir, first, &["different"]);
        let small = id_of(&dir, "Payments.pay(amount: 60)", "");
        let large = id_of(&dir, "Payments.pay(amount: 5000)", "");
        answer(&dir, &["approve", &small, "--as", "anna"]);
        let journal = dir.join("agents/Bot/journal");
        for _ in 0..600 {
            let text = std::fs::read_to_string(&journal).unwrap_or_default();
            if text.contains("\"ok\":60") {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        child.kill().unwrap();
        child.wait().unwrap();
        let child = start(&dir, then, &["wait"]);
        std::thread::sleep(std::time::Duration::from_millis(2500));
        let waiting = requests(&dir);
        assert_eq!(
            waiting,
            [(large.clone(), "Payments.pay(amount: 5000)".into())]
        );
        answer(&dir, &["approve", &large, "--as", "anna"]);
        let second = id_of(&dir, "Payments.pay(amount: 5000)", &large);
        answer(&dir, &["approve", &second, "--as", "liam"]);
        let (out, _) = output(child);
        assert_eq!(out, "[pay] 5000\n", "{first:?} then {then:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
