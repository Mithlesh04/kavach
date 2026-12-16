// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A journal keeps values by their fields' own names (spec 2.12, *JSON
//! names*): giving a type JSON names, or another, between a stop and the
//! restart doesn't break the run that waits to go on (spec 8.5).

use std::path::Path;
use std::process::Command;

/// What a program says that ends with an event of its agent unfinished.
const LEFT: &str =
    "Bot stopped with 1 event unfinished: it goes on when the agent starts again (spec 8.5)\n";

/// The program, with `head` and `field` as the changing parts of its type.
fn program(head: &str, field: &str) -> String {
    r#"use std.cli

type Receipt HEAD{
    receipt_id: StringFIELD
}
type PayError = Declined | Denied(reason: String)
type MailError = NotSent | Denied(reason: String)

capability Payments {
    fn refund(order_id: Int) -> Receipt ! PayError
}

capability Email {
    fn send(to: String) ! MailError
}

type Shop: Payments {
    fn refund(self, order_id: Int) -> Receipt ! PayError uses Console {
        print(`[pay] refund {order_id}`)
        Receipt(receipt_id: `r{order_id}`)
    }
}

type Mail: Email {
    crash: Bool

    fn send(self, to: String) ! MailError uses Console, Env {
        if self.crash {
            cli.exit(3)
        }
        print(`[email] {to}`)
    }
}

agent Bot {
    can Payments.refund, Email.send

    on request(order_id: Int) -> String ! Error {
        const r = try Payments.refund(order_id)
        try Email.send(r.receipt_id)
        r.receipt_id
    }
}

fn main() ! Error {
    const crash = cli.args().contains("crash")
    const bot = Bot.start(Payments: Shop(), Email: Mail(crash: crash))
    if crash {
        const _id = try bot.request(7)
    }
    print("started")
}
"#
    .replace("HEAD", head)
    .replace("FIELD", field)
}

fn run(dir: &Path, native: bool, arg: Option<&str>) -> (String, Option<i32>) {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_kavach"));
    cmd.arg("run");
    if native {
        cmd.arg("--native").env("KAVACH_CHECK_LEAKS", "1");
    }
    let out = cmd
        .arg(dir.join("src/main.kav"))
        .args(arg)
        .output()
        .unwrap();
    let printed =
        String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr);
    (printed, out.status.code())
}

#[test]
fn a_journal_goes_on_after_a_type_gets_json_names() {
    let changes = [
        (("", ""), ("json camel ", "")),
        (("json camel ", ""), ("", r#" as "id""#)),
        (("", r#" as "id""#), ("", r#" as "id" | "receiptId""#)),
    ];
    for (n, (before, after)) in changes.into_iter().enumerate() {
        for (first, then) in [(false, false), (true, true), (false, true), (true, false)] {
            let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
                "kavach-durable-names-{n}-{first}-{then}-{}",
                std::process::id()
            ));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(dir.join("src")).unwrap();
            std::fs::write(dir.join("kavach.toml"), "[package]\nname = \"shop\"\n").unwrap();
            let write = |(head, field)| {
                std::fs::write(dir.join("src/main.kav"), program(head, field)).unwrap();
            };
            write(before);
            let stopped = run(&dir, first, Some("crash"));
            assert_eq!(stopped, (format!("[pay] refund 7\n{LEFT}"), Some(3)));
            write(after);
            let went_on = run(&dir, then, None);
            assert_eq!(went_on, ("[email] r7\nstarted\n".to_string(), Some(0)));
            let _ = std::fs::remove_dir_all(&dir);
        }
    }
}
