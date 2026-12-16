// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Approval requests answered in code in native programs (spec 14.16,
//! decision 0072), from `kavach_runtime_core::agents`, as the interpreter
//! does: found and answered in the project's agents folder, which the
//! compiler passes first.

use crate::heap::{alloc_slots, new_str, release, shape, str_of};
use crate::rt::type_of;
use crate::rt_errors::set_error;
use kavach_kir::{RtOp, Shape, Type};
use kavach_runtime_core::agents::ScriptedApprovals;
use kavach_runtime_core::agents::{Answer, AnswerError, answer_request, request_fields};
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

/// `a` is the agents folder (owned, empty outside a project); for an
/// answer, `b` is `[id, "yes" or "no", by, reason]` (owned).
pub(crate) fn run(op: RtOp, a: i64, b: i64, code: i64) -> i64 {
    let folder = Some(str_of(a)).filter(|f| !f.is_empty()).map(PathBuf::from);
    release(a);
    if op == RtOp::AgentApprovals {
        let item = match shape(type_of(code)) {
            Shape::List(t) => *t,
            _ => Type::I64,
        };
        let texts = folder.as_deref().map(request_fields).unwrap_or_default();
        let items = texts.into_iter().map(|t| new_str(t, item) as u64).collect();
        return alloc_slots(type_of(code), 0, items);
    }
    let fields: Vec<String> = (&crate::shapes::items_of(b))
        .into_iter()
        .map(|s| str_of(*s as i64))
        .collect();
    release(b);
    let field = |i: usize| fields.get(i).cloned().unwrap_or_default();
    let answer = Answer {
        approved: field(1) == "yes",
        by: field(2),
        reason: Some(field(3)).filter(|r| !r.is_empty()),
    };
    let done = match &folder {
        Some(f) => answer_request(f, &field(0), &answer),
        None => Err(AnswerError::NotWaiting),
    };
    let Err(e) = done else {
        return 0;
    };
    let Some(ty) = crate::shapes::find_union("ApprovalError", "NotWaiting") else {
        return 0;
    };
    let text = |s: &str| crate::shapes::new_text(s, crate::heap::first_of(&Shape::Str)) as u64;
    let error = match e {
        AnswerError::NotWaiting => {
            crate::rt_json::new_variant(ty, "NotWaiting", &[text(&field(0))])
        }
        AnswerError::Failed(why) => {
            crate::rt_json::new_variant(ty, "Failed", &[text(&field(0)), text(&why)])
        }
    };
    set_error(error);
    0
}

/// A `test` block's answers to approval requests (spec 11.8), when
/// `kavach test` gives this native test some: `KAVACH_TEST_APPROVALS`,
/// as `[yes,no]`.
fn script() -> Option<&'static Mutex<ScriptedApprovals>> {
    static SCRIPT: OnceLock<Option<Mutex<ScriptedApprovals>>> = OnceLock::new();
    let script = SCRIPT.get_or_init(|| {
        let text = std::env::var("KAVACH_TEST_APPROVALS").ok()?;
        let inside = text.trim().trim_start_matches('[').trim_end_matches(']');
        let answers: Vec<bool> = (inside.split(',').map(str::trim))
            .filter(|a| !a.is_empty())
            .map(|a| a == "yes")
            .collect();
        crate::rt_end::at_exit(left_over);
        Some(Mutex::new(ScriptedApprovals::new(&answers)))
    });
    script.as_ref()
}

/// Reads the script before the program runs, so its end is checked
/// even when no request came: a native test's `main` calls it when
/// `kavach test` gives it approvals (`Program::approvals`), so other
/// programs don't link this code.
#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_read_approvals() {
    let _ = script();
}

/// Step 4 for pending call `pending`, answered by the test's script:
/// the verdict of `AgentDecide`, `None` without a script. A request after
/// the last answer is a panic.
pub(crate) fn scripted(pending: i64, line: i32) -> Option<i64> {
    let script = script()?;
    let mut s = script.lock().unwrap_or_else(|e| e.into_inner());
    let verdict = crate::rt_agents::with_pending(pending, |p, agent| {
        let (refused, _) = (agent.guard).step_answered(&mut p.check, |_| s.answer());
        match refused {
            true => 1,
            false => crate::rt_agents::starts(p, agent),
        }
    });
    if let Some(why) = s.ran_out() {
        drop(s);
        crate::rt::panic_with(&why, line)
    }
    Some(verdict)
}

/// At the end of a test that returned: the test fails when its script
/// ran out (in a handler, whose panic the send may have caught) or has
/// answers left.
fn left_over() {
    let Some(script) = script() else {
        return;
    };
    let why = script
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .unfinished();
    if let Some(why) = why
        && crate::rt_end::after_main()
    {
        eprintln!("panic: {why}");
        crate::rt_end::end_now(101)
    }
}
