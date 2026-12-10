// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The stable code of each message (spec 13.6): what kind of mistake it
//! is, for tools and AI assistants that act on the kind, not the wording.
//! Each message is made with its code (decision 0165). It lives here, in
//! the first stage, because every stage makes messages.

/// What kind of mistake a message is about (spec 13.6).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Code {
    Syntax,
    NotKavach,
    AlwaysFails,
    Unsafe,
    Gpu,
    Contract,
    AgentSetting,
    Secret,
    Private,
    Operators,
    Unused,
    Capability,
    UnknownName,
    Duplicate,
    Variant,
    WrongPlace,
    EmbeddedFile,
    NoValue,
    NoField,
    NoMethod,
    CannotChange,
    CanFail,
    NotCovered,
    Style,
    Arguments,
    TypeMismatch,
    TooLong,
    Literal,
    Settings,
    ReadOnce,
    Deprecated,
    NeverRuns,
    Unwrap,
    Select,
    Board,
    Check,
}

impl Code {
    /// The code as tools see it: `unknown-name`, `syntax`, …
    pub fn as_str(self) -> &'static str {
        match self {
            Code::Syntax => "syntax",
            Code::NotKavach => "not-kavach",
            Code::AlwaysFails => "always-fails",
            Code::Unsafe => "unsafe",
            Code::Gpu => "gpu",
            Code::Contract => "contract",
            Code::AgentSetting => "agent-setting",
            Code::Secret => "secret",
            Code::Private => "private",
            Code::Operators => "operators",
            Code::Unused => "unused",
            Code::Capability => "capability",
            Code::UnknownName => "unknown-name",
            Code::Duplicate => "duplicate",
            Code::Variant => "variant",
            Code::WrongPlace => "wrong-place",
            Code::EmbeddedFile => "embedded-file",
            Code::NoValue => "no-value",
            Code::NoField => "no-field",
            Code::NoMethod => "no-method",
            Code::CannotChange => "cannot-change",
            Code::CanFail => "can-fail",
            Code::NotCovered => "not-covered",
            Code::Style => "style",
            Code::Arguments => "arguments",
            Code::TypeMismatch => "type-mismatch",
            Code::TooLong => "too-long",
            Code::Literal => "literal",
            Code::Settings => "settings",
            Code::ReadOnce => "read-once",
            Code::Deprecated => "deprecated",
            Code::NeverRuns => "never-runs",
            Code::Unwrap => "unwrap",
            Code::Select => "select",
            Code::Board => "board",
            Code::Check => "check",
        }
    }
}
