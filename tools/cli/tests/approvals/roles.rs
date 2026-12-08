// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Two `approve` lines whose conditions hold: each role is asked in
//! turn, the second once the first approved (spec 8.3).

use crate::setup::*;

const TWO_ROLES: &str = r#"type PayError = Declined | Denied(reason: String)

capability Payments {
    fn pay(amount: Int) -> Int ! PayError
}

type Till: Payments {
    fn pay(self, amount: Int) -> Int ! PayError uses Console {
        print(`[pay] {amount}`)
        amount
    }
}

agent Bot {
    settings AgentSettings(audit: Audit())

    can Payments.pay
    approve Payments.pay when amount > 10 by "finance" within 30.seconds
    approve Payments.pay when amount > 20 by "legal" within 30.seconds

    on request(amount: Int) -> Int ! Error {
        try Payments.pay(amount)
    }
}

fn main() ! Error uses Console {
    const bot = Bot.start(Payments: Till())
    const paid = bot.request(50) catch e => {
        print(`refused: {e}`)
        return
    }
    print(`paid {paid}`)
}
"#;

fn each_role_in_turn(way: Way) {
    let dir = project_of(&format!("roles-{way:?}"), TWO_ROLES);
    // Both approve: the call runs.
    let mut child = start(&dir, way, &[]);
    let first = request_id(&mut child);
    assert!(
        answer(&dir, &["approvals"]).contains("by finance"),
        "{way:?}"
    );
    answer(&dir, &["approve", &first, "--as", "asha"]);
    let second = request_id(&mut child);
    assert_ne!(first, second, "{way:?}");
    assert!(answer(&dir, &["approvals"]).contains("by legal"), "{way:?}");
    answer(&dir, &["approve", &second, "--as", "lee"]);
    assert_eq!(
        output(child),
        ("[pay] 50\npaid 50\n".to_string(), Some(0)),
        "{way:?}"
    );
    let audit = std::fs::read_to_string(dir.join("agents/Bot/audit.log")).unwrap();
    assert!(
        audit.contains("approved by asha for finance (amount > 10)"),
        "{audit}"
    );
    assert!(
        audit.contains("approved by lee for legal (amount > 20)"),
        "{audit}"
    );

    let _ = std::fs::remove_dir_all(&dir);

    // The second says no: the call is refused, though the first approved.
    let dir = project_of(&format!("roles-deny-{way:?}"), TWO_ROLES);
    let mut child = start(&dir, way, &[]);
    let first = request_id(&mut child);
    answer(&dir, &["approve", &first, "--as", "asha"]);
    let second = request_id(&mut child);
    answer(&dir, &["deny", &second, "--as", "lee"]);
    let (said, code) = output(child);
    assert_eq!(code, Some(0), "{way:?}: {said}");
    assert!(
        said.contains("not approved by legal (amount > 20)"),
        "{said}"
    );
    assert!(!said.contains("[pay]"), "{way:?}: paid: {said}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn each_role_is_asked_in_turn() {
    each_role_in_turn(Way::Interpreted);
}

#[test]
fn native_code_asks_each_role_in_turn_too() {
    each_role_in_turn(Way::Native);
}
