// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Tools that let AI assistants ask the compiler instead of reading files
//! (spec chapter 13, decision 0015): `outline`, `query` and compact
//! machine-readable messages. `query` and `context` answer from the
//! program's index, which a project keeps in `.kavach/index`.

mod context;
mod edit;
mod files;
mod index;
mod json;
mod mcp;
mod outline;
mod places;
mod query;
mod read;
mod store;
mod types;

pub use context::{context, estimate_tokens};
pub use edit::{Change, Op, changes, edit, plan};
pub use files::{SourceFile, files};
pub use index::{Decl, Index, Ref};
pub use json::{audit_json, line_json, messages_json, unchecked_json};
pub use mcp::serve;
pub use outline::{outline, outline_item};
pub use places::{Place, mark, places};
pub use query::query;
pub use read::{count, read};
pub use store::{NoIndex, index_for};
pub use types::type_answer;
