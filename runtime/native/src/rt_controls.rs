// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! An agent's controls in native code (spec 8.11, decision 0321):
//! `agents.control`, which `RefundBot.unfinished()` and the others call
//! through std.agents, and `bot.pause()`, `resume()` and `stop()`. The
//! work is `kavach_runtime_core::journal::controls`'.

use crate::heap::{alloc_slots, new_str, release, shape, str_of};
use crate::rt::type_of;
use crate::rt_errors::set_error;
use kavach_kir::{RtOp, Shape, Type};
use kavach_runtime_core::journal::controls::{self, ControlError};
use std::path::PathBuf;

/// `a` is the agents' journals, a line `Name<TAB>path` each; `b` the
/// fields (both owned).
pub(crate) fn run(op: RtOp, a: i64, b: i64, code: i64) -> i64 {
    match op {
        RtOp::AgentPause | RtOp::AgentResume | RtOp::AgentStop => {
            crate::rt_agents::with_agent(a as usize, |s| match op {
                RtOp::AgentStop => s.guard.stop("the program"),
                _ => s.guard.pause(op == RtOp::AgentPause, "the program"),
            });
            return 0;
        }
        _ => {}
    }
    let table = str_of(a);
    release(a);
    let fields: Vec<String> = (&crate::shapes::items_of(b))
        .into_iter()
        .map(|s| str_of(*s as i64))
        .collect();
    release(b);
    let agent = fields.first().cloned().unwrap_or_default();
    let journal = (table.lines())
        .filter_map(|l| l.split_once('\t'))
        .find(|(name, _)| *name == agent)
        .map(|(_, path)| PathBuf::from(path));
    match controls::run(journal.as_deref(), &fields) {
        Ok(texts) => {
            let item = match shape(type_of(code)) {
                Shape::List(t) => *t,
                _ => Type::I64,
            };
            let items = texts.into_iter().map(|t| new_str(t, item) as u64).collect();
            alloc_slots(type_of(code), 0, items)
        }
        Err(e) => {
            let Some(ty) = crate::shapes::find_union("AgentError", "NotFound") else {
                return 0;
            };
            let text =
                |s: &str| crate::shapes::new_text(s, crate::heap::first_of(&Shape::Str)) as u64;
            let id = fields.get(2).cloned().unwrap_or_default();
            let error = match e {
                ControlError::NotFound => crate::rt_json::new_variant(ty, "NotFound", &[text(&id)]),
                ControlError::Failed(why) => {
                    crate::rt_json::new_variant(ty, "Failed", &[text(&why)])
                }
            };
            set_error(error);
            0
        }
    }
}
