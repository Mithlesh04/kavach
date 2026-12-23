// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Expressions, statements and patterns.

use crate::{Ident, Pattern, Span, TypeExpr};

#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    pub stmts: Vec<Stmt>,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Stmt {
    pub kind: StmtKind,
    pub span: Span,
}

/// Where a loop's rounds run (spec 4.9): `on cores`, `on cores(n)` or
/// `on threads(n)`.
#[derive(Clone, Debug, PartialEq)]
pub struct LoopPlace {
    /// `on threads(n)`, for waiting work; else `on cores`.
    pub threads: bool,
    /// The most cores or threads, when written.
    pub count: Option<Expr>,
    pub span: Span,
}

/// Where a value is worked out (spec 4.9): `on cores(n) x`, `on cpu x`,
/// `on gpu(n) x`.
#[derive(Clone, Debug, PartialEq)]
pub enum ValuePlace {
    /// `on cores` or `on cores(n)`: library work on at most `n` cores.
    Cores(Option<Box<Expr>>),
    /// `on cpu`: its GPU maps on the CPU.
    Cpu,
    /// `on gpu(n)`: its GPU maps on GPU `n`.
    Gpu(Box<Expr>),
}

#[derive(Clone, Debug, PartialEq)]
pub enum StmtKind {
    Let {
        mutable: bool,
        pattern: Pattern,
        ty: Option<TypeExpr>,
        value: Expr,
    },
    Assign {
        target: Expr,
        op: AssignOp,
        value: Expr,
    },
    /// With `label`, `outer: for …` (spec 4.6); with `place`, `on cores
    /// for …` (spec 4.9).
    For {
        label: Option<Ident>,
        place: Option<LoopPlace>,
        pattern: Pattern,
        iter: Expr,
        body: Block,
    },
    While {
        label: Option<Ident>,
        cond: Expr,
        body: Block,
    },
    Assert(Expr),
    Expr(Expr),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AssignOp {
    Set,
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    MatMul,
    Pow,
    BitAnd,
    BitOr,
    BitXor,
    Shl,
    Shr,
}

impl AssignOp {
    /// The operator `x op= v` applies (`x = x op v`), or `None` for `=`.
    pub fn binary(self) -> Option<BinaryOp> {
        Some(match self {
            AssignOp::Set => return None,
            AssignOp::Add => BinaryOp::Add,
            AssignOp::MatMul => BinaryOp::MatMul,
            AssignOp::Sub => BinaryOp::Sub,
            AssignOp::Mul => BinaryOp::Mul,
            AssignOp::Div => BinaryOp::Div,
            AssignOp::Rem => BinaryOp::Rem,
            AssignOp::Pow => BinaryOp::Pow,
            AssignOp::BitAnd => BinaryOp::BitAnd,
            AssignOp::BitOr => BinaryOp::BitOr,
            AssignOp::BitXor => BinaryOp::BitXor,
            AssignOp::Shl => BinaryOp::Shl,
            AssignOp::Shr => BinaryOp::Shr,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Expr {
    pub kind: ExprKind,
    pub span: Span,
}

impl Expr {
    /// Where the checker notes this expression's type: its span, but for
    /// `.price * 2`, which has the span of its body. That is the body's,
    /// and the lambda's has a start past any file's end.
    pub fn type_span(&self) -> Span {
        match self.kind {
            ExprKind::DotLambda(_) => Span {
                start: !self.span.start,
                end: self.span.end,
            },
            // Its one hole has its span.
            ExprKind::Content(_) => Span {
                start: self.span.start,
                end: !self.span.end,
            },
            _ => self.span,
        }
    }

    /// `type_span` as the key of the checked types.
    pub fn type_key(&self) -> (u32, u32) {
        let at = self.type_span();
        (at.start, at.end)
    }

    /// The places an assignment to this sets: itself, or each place of a
    /// tuple of places, as in `(a, (b, c)) = …` (spec 1.14).
    pub fn places(&self) -> Vec<&Expr> {
        match &self.kind {
            ExprKind::Tuple(parts) => parts.iter().flat_map(Expr::places).collect(),
            _ => vec![self],
        }
    }

    /// What this is a part of: `xs` in `xs[0].name`, where a change of
    /// this goes. A slice is a new value (spec 2.19), not a part.
    pub fn whole(&self) -> &Expr {
        match &self.kind {
            ExprKind::Field { base, .. } | ExprKind::TupleField { base, .. } => base.whole(),
            ExprKind::Index { base, index } if !matches!(index.kind, ExprKind::Part { .. }) => {
                base.whole()
            }
            _ => self,
        }
    }

    /// Whether working this out can't be seen: names, number and other
    /// plain literals, fields, and arithmetic on them. A call, or anything
    /// that may hold one, can be (spec 3.10).
    pub fn is_plain(&self) -> bool {
        match &self.kind {
            ExprKind::Int(_)
            | ExprKind::Float(_)
            | ExprKind::Bool(_)
            | ExprKind::Infinity
            | ExprKind::Char(_)
            | ExprKind::Name(_)
            | ExprKind::SelfValue
            | ExprKind::It => true,
            ExprKind::Field { base, .. } | ExprKind::TupleField { base, .. } => base.is_plain(),
            ExprKind::Unary(_, x) => x.is_plain(),
            ExprKind::Binary(_, l, r) => l.is_plain() && r.is_plain(),
            _ => false,
        }
    }

    /// Whether every key in this place is plain (`is_plain`): `xs[i][j + 1]`,
    /// not `xs[pick()]`.
    pub fn has_plain_keys(&self) -> bool {
        match &self.kind {
            ExprKind::Field { base, .. } | ExprKind::TupleField { base, .. } => {
                base.has_plain_keys()
            }
            ExprKind::Index { base, index } => index.is_plain() && base.has_plain_keys(),
            _ => true,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ExprKind {
    Int(u64),
    /// A whole-number literal too big for 64 bits, as its digits (spec 2.1).
    BigInt(String),
    /// Digits as written (without `_`); a `Float` or `Decimal` by context.
    Float(String),
    Char(char),
    Str(Vec<StrPart>),
    Bool(bool),
    None,
    /// `infinity` (spec 1.7): a `Float`, and the end of a range that
    /// never ends (`0..infinity`, spec 1.8).
    Infinity,
    Name(Ident),
    SelfValue,
    /// The implicit value of a dot lambda: `.status` in `filter(.status == Paid)`.
    It,
    List(Vec<Expr>),
    /// `[header, if signed_in { avatar }, for x in xs { row(x) }]`: a list
    /// literal with `if` or `for` items (spec 2.2). An item `if` with no
    /// `else` gets [`ExprKind::NoItem`] as its `else`, and the last
    /// expression of each item body is an item again.
    ListOf(Vec<Expr>),
    /// `for x in xs { row(x) }` as an item of a [`ExprKind::ListOf`]: the
    /// body's last expression, once a round. `break` and `continue` can't
    /// leave it.
    ItemsFor {
        pattern: Box<Pattern>,
        iter: Box<Expr>,
        body: Block,
    },
    /// The `else` of an item `if` written without one: no item.
    NoItem,
    /// Text and holes side by side in a tag's content, an item of its
    /// `children` list (spec 1.16): the checker decides what items each
    /// part gives, by its type (`Checked::content`).
    Content(Vec<StrPart>),
    Map(Vec<(Expr, Expr)>),
    Tuple(Vec<Expr>),
    /// `(on: f, retries: 3)`: an anonymous record (spec 2.14).
    AnonRecord(Vec<(Ident, Expr)>),
    Unary(UnaryOp, Box<Expr>),
    Binary(BinaryOp, Box<Expr>, Box<Expr>),
    /// `a < b <= c`: two or more comparisons in a row, each pair of
    /// neighbours compared, each operand worked out once (spec 1.8).
    Compare(Box<Expr>, Vec<(BinaryOp, Expr)>),
    /// `x is T`: whether `x` holds a `T` (spec 2.15).
    Is(Box<Expr>, TypeExpr),
    Call {
        callee: Box<Expr>,
        /// `ask<RefundDecision>(…)`
        generics: Vec<TypeExpr>,
        args: Vec<Arg>,
    },
    /// `a.b`, or `a?.b` when `optional`.
    Field {
        base: Box<Expr>,
        name: Ident,
        optional: bool,
    },
    TupleField {
        base: Box<Expr>,
        index: u64,
    },
    Index {
        base: Box<Expr>,
        index: Box<Expr>,
    },
    /// `#k` inside `[ ]`: the position `k` from the end (spec 2.19).
    FromEnd(Box<Expr>),
    /// `start:end:step` inside `[ ]`, each part optional: the index of a
    /// slice (spec 2.19).
    Part {
        start: Option<Box<Expr>>,
        end: Option<Box<Expr>>,
        step: Option<Box<Expr>>,
    },
    /// `m[1, 2]`: one part per dimension, inside `[ ]` (spec 2.19).
    Dims(Vec<Expr>),
    /// `user with { age: 32 }` (spec 2.4); `user with changes` (2.24) is one field with no name.
    With {
        base: Box<Expr>,
        fields: Vec<(Ident, Expr)>,
    },
    If {
        cond: Box<Expr>,
        then: Block,
        otherwise: Option<Box<Expr>>,
    },
    IfLet {
        name: Ident,
        value: Box<Expr>,
        then: Block,
        otherwise: Option<Box<Expr>>,
    },
    Match {
        scrutinee: Box<Expr>,
        arms: Vec<MatchArm>,
    },
    /// `select { … }` (spec 9.10): runs the arm of the first channel wait
    /// that can go on.
    Select(Vec<SelectArm>),
    Block(Block),
    /// `sql"…"` or `pg.sql"…"` (spec 10.15): `args` holds the text, as
    /// one argument of the tag's type.
    Tagged {
        tag: crate::Path,
        args: Vec<Arg>,
    },
    Lambda {
        params: Vec<LambdaParam>,
        body: Box<Expr>,
    },
    /// `.status == Paid` as an argument: a lambda over [`ExprKind::It`].
    DotLambda(Box<Expr>),
    /// `try call()`, optionally with `context "text"` (spec 5.7).
    Try {
        expr: Box<Expr>,
        context: Option<Box<Expr>>,
    },
    /// `call() catch default` or `call() catch e => handler`.
    Catch {
        expr: Box<Expr>,
        binding: Option<Ident>,
        handler: Box<Expr>,
    },
    Fail(Box<Expr>),
    Return(Option<Box<Expr>>),
    /// `break`, or `break outer` for the loop labeled `outer` (spec 4.6).
    Break(Option<Ident>),
    /// `continue`, or `continue outer`.
    Continue(Option<Ident>),
    /// `spawn x`, `spawn thread x` or `spawn cores x` (spec 9.8), with
    /// a time limit when `within d` follows (9.6).
    Spawn(SpawnKind, Box<Expr>, Option<Box<Expr>>),
    Arena(Block),
    Unsafe(Block),
    /// `log.span("name") { … }` and `random.seeded(seed) { … }`: a block
    /// given to a call, run inside what the call sets up (spec 4.8).
    Scoped {
        call: Box<Expr>,
        body: Block,
    },
    /// `provide Theme = value { … }` (spec 3.12).
    Provide {
        name: Ident,
        value: Box<Expr>,
        body: Block,
    },
    /// `on cores(n) x`, `on cpu x` or `on gpu(n) x` (spec 4.9).
    On {
        place: ValuePlace,
        value: Box<Expr>,
    },
    /// Stands in for an expression that had a syntax error.
    Error,
}

#[derive(Clone, Debug, PartialEq)]
pub enum StrPart {
    Text(String),
    Expr(Expr),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Arg {
    pub name: Option<Ident>,
    pub value: Expr,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LambdaParam {
    pub name: Ident,
    pub ty: Option<TypeExpr>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MatchArm {
    pub pattern: Pattern,
    pub guard: Option<Expr>,
    pub body: Expr,
}

/// An arm of a `select` (spec 9.10).
#[derive(Clone, Debug, PartialEq)]
pub struct SelectArm {
    pub wait: SelectWait,
    pub body: Expr,
}

#[derive(Clone, Debug, PartialEq)]
pub enum SelectWait {
    /// `receive.take()` or `send.put(v)`, after `pattern =` when written.
    Call {
        pattern: Option<Pattern>,
        call: Box<Expr>,
    },
    /// `after d`: the time limit.
    After(Expr),
    /// `else`: every other arm is left out.
    Else,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnaryOp {
    Neg,
    Not,
    BitNot,
    /// `*p`: the value a `Ptr` points at (spec 6.4).
    Deref,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    /// `a @ b`, the matrix product (spec 2.17).
    MatMul,
    /// `a ** b` (spec 1.8).
    Pow,
    Eq,
    NotEq,
    Lt,
    Le,
    Gt,
    Ge,
    And,
    Or,
    BitAnd,
    BitOr,
    BitXor,
    Shl,
    Shr,
    Range,
    RangeInclusive,
    /// `??`
    Default,
}

impl BinaryOp {
    pub fn as_str(self) -> &'static str {
        use BinaryOp::*;
        match self {
            Add => "+",
            Sub => "-",
            Mul => "*",
            Div => "/",
            Rem => "%",
            MatMul => "@",
            Pow => "**",
            Eq => "==",
            NotEq => "!=",
            Lt => "<",
            Le => "<=",
            Gt => ">",
            Ge => ">=",
            And => "and",
            Or => "or",
            BitAnd => "&",
            BitOr => "|",
            BitXor => "^",
            Shl => "<<",
            Shr => ">>",
            Range => "..",
            RangeInclusive => "..=",
            Default => "??",
        }
    }
}

/// How a spawned task runs (spec 9.8, decision 0069).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SpawnKind {
    /// `spawn`: a coroutine on the spawner's thread.
    #[default]
    Coroutine,
    /// `spawn thread`: an operating-system thread of its own.
    Thread,
    /// `spawn cores`: on a worker thread per core.
    Cores,
    /// `spawn process`: an operating-system process of its own, running
    /// one call of the program's code.
    Process,
}

impl SpawnKind {
    /// The word after `spawn` that asks for this kind, if any.
    pub fn word(self) -> Option<&'static str> {
        match self {
            SpawnKind::Coroutine => None,
            SpawnKind::Thread => Some("thread"),
            SpawnKind::Cores => Some("cores"),
            SpawnKind::Process => Some("process"),
        }
    }
}
