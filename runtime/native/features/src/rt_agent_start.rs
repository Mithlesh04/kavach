// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Starting an agent (spec 8.3): its audit log is sealed with the
//! network crate's hash and signature (decision 0186) and may go to a
//! collector (spec 8.6). The rest of an agent is in `runtime/native`,
//! which every program with tasks links; only this needs that crate.

use kavach_runtime_core::agents;
use kavach_runtime_net::{audit_seal, otlp};

crate::rt_data::entry!(kv_rt_agent_start, |op, a, b, c, code, line| {
    agents::set_audit_seal(audit_seal::audit_seal());
    agents::set_audit_sink(otlp::export_audit);
    let _ = crate::rt_agents::AUDIT_FINISH.set(otlp::finish);
    crate::rt_agents::agent_op(op, a, b, c, code, line)
});
