// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What the checker keeps about each declaration: fields, parameters,
//! function signatures, variants and types. Split from `checker.rs`.

use crate::ty::Ty;
use kavach_resolver::DefId;

#[derive(Clone, Debug)]
pub(crate) struct FieldInfo {
    pub(crate) name: String,
    pub(crate) ty: Ty,
    pub(crate) has_default: bool,
    pub(crate) secret: bool,
    pub(crate) is_pub: bool,
    /// `pub(read)` (spec 10.1): read anywhere, changed only in its module.
    pub(crate) read_only: bool,
    /// Its names in JSON when those aren't just `name` (spec 2.12).
    pub(crate) json: Vec<String>,
}

#[derive(Clone, Debug)]
pub(crate) struct ParamInfo {
    pub(crate) name: String,
    pub(crate) ty: Ty,
    pub(crate) has_default: bool,
    /// `secret card: String` (spec 8.7).
    pub(crate) secret: bool,
    /// `inout n: Int` (spec 3.9).
    pub(crate) inout: bool,
}

#[derive(Clone, Debug)]
pub(crate) struct FnSig {
    pub(crate) generics: Vec<(DefId, Vec<DefId>)>,
    pub(crate) params: Vec<ParamInfo>,
    pub(crate) ret: Ty,
    /// `-> secret T` (spec 8.7).
    pub(crate) ret_secret: bool,
    pub(crate) errors: Option<Ty>,
    pub(crate) uses: Vec<String>,
    pub(crate) has_self: bool,
    /// `inout self`: it changes the value it is called on (spec 2.5).
    pub(crate) self_inout: bool,
    /// The function's own definition, for following calls (spec 8.1).
    pub(crate) def: Option<DefId>,
}

#[derive(Clone, Debug)]
pub(crate) struct VariantInfo {
    pub(crate) name: String,
    pub(crate) def: DefId,
    pub(crate) fields: Vec<FieldInfo>,
    /// An enum variant's value (spec 2.6).
    pub(crate) value: Option<kavach_ast::VariantValue>,
}

#[derive(Clone, Debug)]
pub(crate) enum Shape {
    Record(Vec<FieldInfo>),
    Union(Vec<VariantInfo>),
    Other,
}

#[derive(Clone, Debug)]
pub(crate) struct TypeInfo {
    pub(crate) generics: Vec<DefId>,
    pub(crate) shape: Shape,
}
