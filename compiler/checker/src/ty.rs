// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Types as the checker sees them.

use kavach_resolver::DefId;

/// Built-in scalar types (spec 2.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Prim {
    Int,
    Int8,
    Int16,
    Int32,
    UInt8,
    UInt16,
    UInt32,
    UInt64,
    Float,
    Float32,
    Decimal,
    /// A whole number of any size (spec 2.1).
    BigInt,
    Bool,
    Char,
    String,
    Bytes,
    /// `Int<bits: n>` or `UInt<bits: n>` (spec 2.1) of a width other than
    /// 8, 16, 32 and 64, which are `Int8` … `UInt64`: the width, and
    /// whether it has a sign. Kept in an `Int`'s 64 bits.
    Bits(u16, bool),
    /// `Int<range: lo..=hi>` (spec 2.1): a whole number always in the
    /// range. `Int<range: 1..10>` is `Int<range: 1..=9>`.
    Ranged(i64, i64),
    /// `Decimal<digits: d, places: p>` (spec 2.1): a `Decimal` of at most
    /// `d` digits, `p` of them after the point; its values are held as a
    /// `Decimal`'s, and each result is rounded and checked
    /// (`decimal_places.rs`).
    Places(u16, u16),
}

const PRIMS: &[(&str, Prim)] = &[
    ("Int", Prim::Int),
    ("Int8", Prim::Int8),
    ("Int16", Prim::Int16),
    ("Int32", Prim::Int32),
    ("UInt8", Prim::UInt8),
    ("UInt16", Prim::UInt16),
    ("UInt32", Prim::UInt32),
    ("UInt64", Prim::UInt64),
    ("Float", Prim::Float),
    ("Float32", Prim::Float32),
    ("Decimal", Prim::Decimal),
    ("BigInt", Prim::BigInt),
    ("Bool", Prim::Bool),
    ("Char", Prim::Char),
    ("String", Prim::String),
    ("Bytes", Prim::Bytes),
];

impl Prim {
    pub fn from_name(name: &str) -> Option<Prim> {
        PRIMS.iter().find(|(n, _)| *n == name).map(|(_, p)| *p)
    }

    pub fn name(self) -> &'static str {
        match self {
            Prim::Bits(..) | Prim::Ranged(..) | Prim::Places(..) => crate::int_numbers::name(self),
            _ => PRIMS
                .iter()
                .find(|(_, p)| *p == self)
                .map(|(n, _)| *n)
                .unwrap_or("?"),
        }
    }

    pub fn is_int(self) -> bool {
        use Prim::*;
        matches!(
            self,
            Int | Int8 | Int16 | Int32 | UInt8 | UInt16 | UInt32 | UInt64 | Bits(..) | Ranged(..)
        )
    }

    /// The smallest and largest value of a whole-number type; `None` for
    /// the others, for `BigInt`, which has no limits, and for a `bits`
    /// type wider than 64, whose limits are `BigInt`s
    /// (`kavach_runtime_core::wide`).
    pub fn int_range(self) -> Option<(i128, i128)> {
        Some(match self {
            Prim::Bits(n, _) if n > 64 => return None,
            Prim::Int => (i64::MIN.into(), i64::MAX.into()),
            Prim::Int8 => (i8::MIN.into(), i8::MAX.into()),
            Prim::Int16 => (i16::MIN.into(), i16::MAX.into()),
            Prim::Int32 => (i32::MIN.into(), i32::MAX.into()),
            Prim::UInt8 => (0, u8::MAX.into()),
            Prim::UInt16 => (0, u16::MAX.into()),
            Prim::UInt32 => (0, u32::MAX.into()),
            Prim::UInt64 => (0, u64::MAX.into()),
            Prim::Bits(n, true) => (-(1i128 << (n - 1)), (1i128 << (n - 1)) - 1),
            Prim::Bits(n, false) => (0, (1i128 << n) - 1),
            Prim::Ranged(lo, hi) => (lo.into(), hi.into()),
            _ => return None,
        })
    }

    /// An `Int<bits: n>` or `Int<range: …>` other than `Int8` …
    /// `UInt64`, with its own limits checked: kept in an `Int`, or, when
    /// wider than 64 bits, in a `BigInt` (`is_wide`).
    pub fn is_narrow(self) -> bool {
        matches!(self, Prim::Bits(..) | Prim::Ranged(..))
    }

    /// A `bits` type wider than 64 (spec 2.1): its values are `BigInt`s,
    /// checked against its width after every operation.
    pub fn is_wide(self) -> bool {
        matches!(self, Prim::Bits(n, _) if n > 64)
    }

    pub fn is_numeric(self) -> bool {
        self.is_int()
            || self.is_decimal()
            || matches!(self, Prim::Float | Prim::Float32 | Prim::BigInt)
    }

    /// `Decimal`, or a `Decimal<digits: d, places: p>`: values held as a
    /// `Decimal`'s.
    pub fn is_decimal(self) -> bool {
        matches!(self, Prim::Decimal | Prim::Places(..))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Ty {
    Prim(Prim),
    /// What a function without `->` returns (spec 3.1).
    Unit,
    /// The type of `return`, `fail`, `break` and `panic(…)`: they never
    /// produce a value, so they fit anywhere.
    Never,
    /// A type that could not be worked out because of an earlier error.
    /// It fits anywhere, so one mistake is reported once.
    Error,
    List(Box<Ty>),
    Map(Box<Ty>, Box<Ty>),
    Set(Box<Ty>),
    Optional(Box<Ty>),
    Tuple(Vec<Ty>),
    /// `(lo: Int, hi: Int)`: an anonymous record (spec 2.14). Fields are
    /// kept sorted by name, so equal shapes are equal types. A type made
    /// from a record (2.24) also carries `Made`, which equality ignores.
    Anon(Vec<(String, Ty)>, Made),
    Range(Box<Ty>),
    /// Parameters, result (a `Result` for one that can fail), and the
    /// most its functions may use (`uses`, spec 3.4): `None` sets no limit.
    Fn(Vec<Ty>, Box<Ty>, Option<Vec<String>>),
    /// A record, union, interface, capability or agent, with type arguments.
    Adt(DefId, Vec<Ty>),
    /// Built-in generic and library types: `Shared<T>`, `Task<T>`, `Error`…
    Builtin(&'static str, Vec<Ty>),
    /// A generic parameter inside its own declaration.
    Param(DefId),
    /// The value of a call that can fail (spec 5): it must be handled with
    /// `try`, `catch` or `match` before the success value can be used.
    Result(Box<Ty>, Box<Ty>),
    /// An unknown type being inferred.
    Var(u32),
    /// A number in a type (spec 2.9): `3` in `Grid<Float, width: 3>`.
    Num(i64),
    /// A list, dict, set, ring or `Bytes` with a number in its type
    /// (spec 2.2, 2.13): `[Int]<max: 2>`, `Bytes<len: 32>`. The number is
    /// a `Num`, a number parameter's `Param`, or a `Var`. `Infer::shallow`
    /// sees through it, so code that doesn't care about the number sees
    /// the plain type.
    Sized(Box<Ty>, SizeKind, Box<Ty>),
    /// `Frozen<T>` and `Frozen<T, K>` (spec 2.20): a value whose fields
    /// and items never change; `true` when frozen all the way down, and
    /// the key's type when sealed with one. `Infer::shallow` sees through
    /// it, so reading works as on `T`.
    Frozen(Box<Ty>, bool, Option<Box<Ty>>),
    /// `String | Int`: an inline union (spec 2.6). At least two members,
    /// each different, none an inline union or optional itself; `none`
    /// among them makes the whole an `Optional`. One set of members has
    /// one order in a program, the first written (`inline_unions.rs`),
    /// so equal unions are equal here.
    Union(Vec<Ty>),
    /// `DbError without NotFound` (spec 2.24): values of a declared
    /// union (the `Adt`) of only the variants named, in the union's order.
    /// `Made` keeps the type as written, for messages; equality ignores
    /// it. `Infer::shallow` sees through it, so a value works as the
    /// union's.
    Variants(Box<Ty>, Vec<String>, Made),
}

/// What a type made from a record (`User without password`, spec 2.24)
/// keeps besides its fields' types. Empty for an anonymous record written
/// out. Types are equal whatever their `Made`, but for being `partial`,
/// for other names in JSON and for their `secret` fields (8.7): the shape
/// is the type.
#[derive(Clone, Debug, Default)]
pub struct Made(pub Option<std::sync::Arc<MadeFrom>>);

#[derive(Clone, Debug, Default)]
pub struct MadeFrom {
    /// The type as written, for messages: `User only id, name`; empty
    /// for an anonymous record written out.
    pub written: String,
    /// The declared record it was made from, whose default values fill
    /// the kept fields left out of a literal.
    pub record: Option<DefId>,
    /// The kept fields that have a default value in `record`.
    pub defaults: Vec<String>,
    /// The kept fields marked `secret` (2.11).
    pub secret: Vec<String>,
    /// The kept fields named another way in JSON, with those names (spec
    /// 2.12), sorted.
    pub json: Vec<(String, Vec<String>)>,
    /// For `partial R`: the fields that can be cleared, those optional in
    /// `R` (spec 2.24). Each field of a value is left out, given or
    /// cleared.
    pub partial: Option<Vec<String>>,
}

impl PartialEq for Made {
    fn eq(&self, other: &Made) -> bool {
        self.is_partial() == other.is_partial()
            && self.json() == other.json()
            && self.secrets() == other.secrets()
    }
}

impl Made {
    /// The mark of an anonymous record type written with fields that may
    /// be left out, `(id: Int, note?: String)` (spec 2.14); none when
    /// `names` is empty.
    pub fn may_leave_out(names: Vec<String>) -> Made {
        if names.is_empty() {
            return Made::default();
        }
        Made(Some(std::sync::Arc::new(MadeFrom {
            written: String::new(),
            record: None,
            defaults: names,
            ..Default::default()
        })))
    }

    /// Whether this is a `partial` type (spec 2.24).
    pub fn is_partial(&self) -> bool {
        self.0.as_ref().is_some_and(|m| m.partial.is_some())
    }

    /// Whether field `name` of a `partial` type can be cleared: it is
    /// optional in the record the type was made from.
    pub fn can_clear(&self, name: &str) -> bool {
        let clearable = self.0.as_ref().and_then(|m| m.partial.as_ref());
        clearable.is_some_and(|c| c.iter().any(|n| n == name))
    }

    /// The type as written, for a type made from another (spec 2.24).
    pub fn written(&self) -> Option<&str> {
        self.0
            .as_ref()
            .map(|m| m.written.as_str())
            .filter(|w| !w.is_empty())
    }

    /// The mark of an anonymous record whose fields `names` are `secret`;
    /// none when `names` is empty.
    pub fn with_secrets(names: Vec<String>) -> Made {
        if names.is_empty() {
            return Made::default();
        }
        Made(Some(std::sync::Arc::new(MadeFrom {
            secret: names,
            ..Default::default()
        })))
    }

    /// The names of the `secret` fields, sorted.
    fn secrets(&self) -> Vec<&str> {
        let mut names: Vec<&str> = (self.0.iter())
            .flat_map(|m| m.secret.iter().map(|s| s.as_str()))
            .collect();
        names.sort_unstable();
        names
    }

    /// Whether field `name` is secret.
    pub fn is_secret(&self, name: &str) -> bool {
        self.0
            .as_ref()
            .is_some_and(|m| m.secret.iter().any(|s| s == name))
    }

    fn json(&self) -> &[(String, Vec<String>)] {
        self.0.as_ref().map_or(&[], |m| &m.json)
    }

    /// The names of field `name` in JSON, the first for writing; empty
    /// when it has only its own (spec 2.12).
    pub fn json_names(&self, name: &str) -> &[String] {
        (self.json().iter())
            .find(|(n, _)| n == name)
            .map_or(&[], |(_, j)| j)
    }

    /// Whether field `name` may be left out of a literal.
    pub fn has_default(&self, name: &str) -> bool {
        self.0
            .as_ref()
            .is_some_and(|m| m.defaults.iter().any(|s| s == name))
    }
}

/// What a collection's number says (spec 2.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SizeKind {
    /// `max`: at most that many entries.
    Max,
    /// `len`: exactly that many.
    Len,
    /// A tensor's `dims`: how many dimensions it has (spec 14.33).
    Dims,
    /// A tensor's `shape`: its sizes, a tuple.
    Shape,
}

impl SizeKind {
    pub fn name(self) -> &'static str {
        match self {
            SizeKind::Max => "max",
            SizeKind::Len => "len",
            SizeKind::Dims => "dims",
            SizeKind::Shape => "shape",
        }
    }
}

/// Names of built-in types that are not scalars, as `&'static str`.
pub(crate) fn builtin_name(name: &str) -> &'static str {
    const NAMES: &[&str] = &[
        "Shared",
        "Weak",
        "Ring",
        "StrView",
        "TextBuilder",
        "Task",
        "Tasks",
        "Channel",
        "Sender",
        "Receiver",
        "Listener",
        "Connection",
        "UdpSocket",
        "Ptr",
        "Error",
        "ParseError",
        "InvariantError",
        "SizeError",
        "MemoryError",
        "CliError",
        "LibraryError",
        "Regex",
        "Ticker",
        "Stream",
        "Display",
        "Drop",
        "Columns",
        "Pipeline",
        "Add",
        "Sub",
        "Mul",
        "Div",
        "Rem",
        "Neg",
        "MatMul",
        "Pow",
        "Comparable",
        "Compare",
        "BitAnd",
        "BitOr",
        "BitNot",
        "BitXor",
        "Shl",
        "Shr",
        "Number",
        "Floating",
        "Console",
        "Fs",
        "Net",
        "Env",
        "Clock",
        "Random",
        "Ai",
        "Foreign",
        "Clipboard",
        "Serial",
        "Approvals",
        "Agents",
        "Window",
        "Input",
        "Process",
        "System",
        "Audio",
        "Microphone",
        "Keychain",
        "Gpu",
        "Unknown",
    ];
    NAMES.iter().copied().find(|n| *n == name).unwrap_or("?")
}

/// `Unknown` (spec 2.23): one value of any type, checked with `is` or
/// `match` before it is used (`unknown.rs`).
pub const UNKNOWN: Ty = Ty::Builtin("Unknown", Vec::new());

impl Ty {
    /// Whether this is `Unknown` (spec 2.23).
    pub fn is_unknown(&self) -> bool {
        matches!(self, Ty::Builtin("Unknown", _))
    }
}
