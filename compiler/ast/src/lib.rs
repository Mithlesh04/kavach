// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The Kavach syntax tree: what the parser produces and every later compiler
//! stage reads. It mirrors the source closely; names are not resolved and
//! types are not checked yet.

mod contract_parts;
mod exprs;
mod gpu_numbers;
mod items;
mod other_types;
mod patterns;
mod pipes;
pub mod rounds;
mod types;
pub mod visit;

pub use contract_parts::{contract_parts, contract_root};
pub use exprs::*;
pub use gpu_numbers::{GpuNumberAt, highest_gpu};
pub use items::*;
pub use kavach_lexer::{Code, FloorDivision, Keyword, Span};
pub use other_types::{kavach_type, other_type, other_union};
pub use patterns::*;
pub use types::*;

/// A name as written in the source.
#[derive(Clone, Debug, PartialEq)]
pub struct Ident {
    pub name: String,
    pub span: Span,
}

impl AsRef<str> for Ident {
    fn as_ref(&self) -> &str {
        &self.name
    }
}

/// Dotted names such as `Payments.refund` or `billing.invoice`.
#[derive(Clone, Debug, PartialEq)]
pub struct Path {
    pub segments: Vec<Ident>,
    pub span: Span,
}
