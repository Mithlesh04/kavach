// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The passes over KIR after lowering. Each takes KIR and gives KIR,
//! reading nothing of the syntax tree or the checker. `kavach-lower`'s
//! `passes::finish` runs them in order.

pub mod caller_lines;
pub mod cancel;
pub mod checked_fits;
pub mod coalesce;
pub mod contract_values;
pub mod counters;
pub mod devirt;
pub mod drop_scopes;
pub mod exits;
pub mod fuse;
pub mod gpu_later;
pub mod gpu_stay;
pub mod gpu_tensors;
pub mod inline;
pub mod inout_stash;
pub mod jam;
pub mod loop_fields;
pub mod loop_lens;
pub mod moves;
pub mod nan_watch;
pub mod no_result;
pub mod par;
pub mod pass_set;
pub mod prefetch;
pub mod prune;
pub mod ranges;
pub mod sroa;
pub mod stop_points;
pub mod text_consts;
pub mod tuple_lets;
pub mod unrecurse;
pub mod unused;
pub mod version;
pub mod whole_lines;

pub use pass_set::PassSet;
