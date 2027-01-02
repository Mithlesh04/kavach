// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Tools that let AI assistants ask the compiler instead of reading files
//! (spec chapter 13, decision 0015): `outline`, `query` and compact
//! machine-readable messages. `query` and `context` answer from the
//! program's index, which a project keeps in `.kavach/index`.

mod callers;
mod clauses;
mod context;
mod edit;
mod evaluate;
mod files;
mod find;
mod index;
mod json;
mod kinds;
mod line;
mod marks;
mod mcp;
mod moves;
mod outline;
mod part_tests;
mod parts;
mod pattern;
mod places;
mod query;
mod read;
mod sections;
mod short;
mod store;
mod swap;
mod types;

pub use callers::callers;
pub use context::{context, estimate_tokens};
pub use edit::{Change, Op, changes, edit, plan};
pub use evaluate::evaluated;
pub use files::{SourceFile, files};
pub use find::{find, find_comments};
pub use index::{Decl, Index, Ref};
pub use json::{audit_json, line_json, messages_json, messages_short, unchecked_json};
pub use kinds::kinds;
pub use line::{Runs, needs_code, run_line};
pub use mcp::serve;
pub use moves::{delete, move_to};
pub use outline::outline;
pub use part_tests::tests_of;
pub use pattern::Wanted;
pub use places::{Place, mark, places};
pub use query::query;
pub use read::{count, read, read_lines};
pub use store::{NoIndex, index_for};
pub use swap::swap;
pub use types::type_answer;
