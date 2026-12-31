// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Patterns in `match`, `let` and `for` (spec 4.3, 1.12).

use crate::{Expr, Ident, MatchArm, Path, Span, TypeExpr};

#[derive(Clone, Debug, PartialEq)]
pub struct Pattern {
    pub kind: PatternKind,
    pub span: Span,
}

impl Pattern {
    /// The patterns of a `match` arm: those of `1 | 2`, or this one.
    pub fn alternatives(&self) -> &[Pattern] {
        match &self.kind {
            PatternKind::AnyOf(ps) => ps,
            _ => std::slice::from_ref(self),
        }
    }
}

impl MatchArm {
    /// Whether one of its patterns is `none`.
    pub fn takes_none(&self) -> bool {
        (self.pattern.alternatives().iter()).any(|p| matches!(p.kind, PatternKind::None))
    }

    /// Whether one of its patterns is `ok(…)` or `err(…)`.
    pub fn takes_result(&self) -> bool {
        (self.pattern.alternatives().iter())
            .any(|p| matches!(p.kind, PatternKind::Ok(_) | PatternKind::Err(_)))
    }
}

/// Patterns in `match`, `let` and `for` (spec 4.3).
#[derive(Clone, Debug, PartialEq)]
pub enum PatternKind {
    Wildcard,
    Binding(Ident),
    /// `s: String` in a `match` on an inline union (spec 2.6): the member
    /// of that type, named `s` (`_` for no name).
    Typed(Ident, TypeExpr),
    Literal(Expr),
    Range {
        lo: Expr,
        hi: Expr,
        inclusive: bool,
    },
    Tuple(Vec<Pattern>),
    None,
    /// `Paid`, `Circle(radius)`, `Rect(width: w, height: _)`, `Shape.Circle`.
    Variant {
        path: Path,
        fields: Option<Vec<FieldPattern>>,
    },
    /// `ok(value)` and `err(e)` for calls that can fail (spec 5.4).
    Ok(Box<Pattern>),
    Err(Box<Pattern>),
    /// `[first, second = 0, ...rest]` in `const` and `let` (spec 1.12).
    List {
        items: Vec<ListItem>,
        rest: Option<Ident>,
    },
    /// `{ name, age: years, city = "unknown" }` in `const` and `let`
    /// (spec 1.12).
    Record(Vec<RecordFieldPattern>),
    /// `1 | 2` in a `match` arm: any of them matches, and all bind the
    /// same names (spec 4.3). Only an arm's whole pattern is one.
    AnyOf(Vec<Pattern>),
}

/// An item of a list pattern: a name or `_`, maybe with a default. On a
/// map, `key` says which value it takes (`"anna": a`, `host: server`);
/// a bare name takes the text key spelled like it (spec 1.12).
#[derive(Clone, Debug, PartialEq)]
pub struct ListItem {
    pub key: Option<MapKey>,
    pub pattern: Pattern,
    pub default: Option<Expr>,
}

/// The key of a map pattern's item.
#[derive(Clone, Debug, PartialEq)]
pub enum MapKey {
    /// `host:`: the text key `"host"`.
    Name(Ident),
    /// `"anna":` or `7:`.
    Literal(Expr),
}

/// A field of a record pattern: `name`, `age: years`, `city = "?"`, or
/// `home: { city }`, a pattern nested in it.
#[derive(Clone, Debug, PartialEq)]
pub struct RecordFieldPattern {
    pub field: Ident,
    /// What takes the field: a name (`field` itself unless renamed), or
    /// a nested pattern.
    pub pattern: Pattern,
    pub default: Option<Expr>,
}

/// `radius` (binds the field of that name) or `width: w`.
#[derive(Clone, Debug, PartialEq)]
pub struct FieldPattern {
    pub name: Option<Ident>,
    pub pattern: Pattern,
}
