// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Run-time values (spec 2); how they print is in `printed.rs`.

use crate::frozen::compared_fields;
use crate::map::MapValue;
use kavach_ast::{Expr, Span};
use kavach_checker::Prim;
use kavach_resolver::DefId;
use kavach_runtime_core::Decimal;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// What a socket value holds; a build without sockets has none (0170).
#[cfg(feature = "system")]
pub(crate) type SocketState = kavach_runtime_net::net::Shared;
#[cfg(not(feature = "system"))]
pub(crate) type SocketState = crate::left_out::NoSocket;

#[derive(Clone, Debug)]
pub enum Value<'a> {
    Unit,
    /// Every integer type, with the type it has (for overflow checks).
    Int(i128, Prim),
    Float(f64),
    /// IEEE single precision: rounded to 32 bits at every step (spec 2.1).
    Float32(f32),
    Decimal(Decimal),
    /// A `Decimal` too big or too precise for the form above (decision
    /// 0042). A value that fits that form is always held in it.
    BigDecimal(Rc<kavach_runtime_core::BigDecimal>),
    /// A whole number of any size (spec 2.1).
    BigInt(Rc<kavach_runtime_core::BigInt>),
    /// A whole number of a `bits` type wider than 64 (spec 2.1), with
    /// its type, as `Int` has (`crate::wide`).
    Wide(Rc<kavach_runtime_core::BigInt>, Prim),
    Bool(bool),
    Char(char),
    Str(Rc<String>),
    /// Raw data (spec 2.13).
    Bytes(Rc<Vec<u8>>),
    /// A file read as a `for` loop goes (spec 14.3).
    Reader(crate::files::Shared),
    /// A source read one item at a time (spec 2.22, `streams.rs`).
    Stream(crate::streams::Stream<'a>),
    /// A TCP listener or connection (spec 14.10).
    #[cfg_attr(not(feature = "system"), allow(dead_code))]
    Socket(std::sync::Arc<SocketState>),
    /// A connection to a generated test's fake server (spec 11.5).
    FakeConn(crate::fake_net::SharedConn),
    /// Shared until changed (copy-on-write, spec 6.1), so passing a list
    /// around never copies it.
    List(Rc<crate::items::Items<'a>>),
    /// Insertion-ordered (spec 2.2).
    /// Shared until changed, like lists.
    Map(Rc<MapValue<'a>>),
    /// A set: a map whose values are all `Unit` (spec 14.2).
    Set(Rc<MapValue<'a>>),
    /// A compiled regular expression (spec 14.8).
    Regex(Rc<kavach_runtime_core::regex::Pattern>),
    /// `time.every_ms(ms)`: rounds of a `for` loop (spec 14.4).
    Ticker(u64),
    /// A spawned task (spec 9.1).
    Task(std::sync::Arc<crate::tasks::TaskRef<'a>>),
    /// An owner of tasks (spec 9.2): copies are the one owner.
    Tasks(Rc<crate::task_owners::Owner<'a>>),
    /// An end of a channel (spec 9.4): its sender when `true`.
    /// A channel's end: `None` for the `Sender`, the receiver's share
    /// for the `Receiver` (spec 9.4).
    Channel(
        crate::channels::Channel<'a>,
        Option<Rc<crate::channels::Receiving<'a>>>,
    ),
    Tuple(Vec<Value<'a>>),
    /// The missing optional. A present optional is just its value.
    None,
    /// A record: its fields, type arguments and identity are shared
    /// until changed (copy-on-write, `fields.rs`), so copying one is cheap.
    Record {
        def: DefId,
        name: Rc<str>,
        fields: Rc<Fields<'a>>,
    },
    /// A union's variant, its fields held as a record's.
    Variant {
        union: DefId,
        name: Rc<str>,
        fields: Rc<Fields<'a>>,
    },
    Closure(Rc<Closure<'a>>),
    /// A named function, with the type arguments a generic one is used
    /// with (`prices.count(is_free)`).
    Func(DefId, Option<Rc<HashMap<DefId, kavach_checker::Ty>>>),
    /// A started agent (spec 8.8).
    Agent(Rc<crate::agents::Running<'a>>),
    Shared(Rc<RefCell<Value<'a>>>),
    /// Points to a `Shared` without keeping it alive (spec 6.2).
    Weak(std::rc::Weak<RefCell<Value<'a>>>),
    /// `start..end`, end excluded, and its numbers' type: behind an `Rc`,
    /// as a `Prim` is 24 bytes and every value is as large as this one.
    Range(Rc<(i128, i128, Prim)>),
    /// A built-in error, such as text `Int(text)` can't read.
    BuiltinError(Rc<str>),
    /// An error passed on with `context "…"` (spec 5.7).
    Context(Rc<str>, crate::error_values::Wrapped<'a>),
    /// A value of an inline union (spec 2.6): its member's tag
    /// (`kavach_checker::UnionFacts::members`) and the value.
    Member(u32, Rc<Value<'a>>),
    /// The two sides of a call that can fail, inside `match` (spec 5.4).
    Ok(Box<Value<'a>>),
    Err(Box<Value<'a>>),
}

/// The identity of a value of a type that implements `Drop` (spec 6.1):
/// its copies share it, and when the last one goes, the value, with the
/// fields it has then, waits in `queue` for its `drop` to run.
#[derive(Debug)]
pub struct Life<'a> {
    pub def: DefId,
    /// The record's name, or the variant's, for a union.
    pub name: Rc<str>,
    /// Whether it is a union's value, `def` the union.
    pub variant: bool,
    /// The type arguments it was made with (`type_args.rs`).
    pub args: crate::type_args::TypeArgs,
    pub fields: RefCell<Vec<Field<'a>>>,
    pub queue: Rc<crate::drops::Waiting<'a>>,
}

impl Drop for Life<'_> {
    fn drop(&mut self) {
        let (name, fields) = (Rc::clone(&self.name), self.fields.take());
        let args = self.args.clone();
        let value = match self.variant {
            true => Value::variant(self.def, name, fields, args, None),
            false => Value::record(self.def, name, fields, args, None),
        };
        self.queue.push(value);
    }
}

pub use crate::fields::{Field, Fields};

#[derive(Debug)]
pub struct Closure<'a> {
    pub params: Vec<Option<DefId>>,
    pub body: &'a Expr,
    /// A dot lambda (`.status == Paid`): its single parameter is `it`.
    pub dot: bool,
    pub(crate) captured: crate::vars::Vars<'a>,
    /// The type arguments of the generic function the lambda was made in:
    /// its body may name them (`json.schema<T>()`) wherever it is called.
    pub generics: HashMap<DefId, kavach_checker::Ty>,
    pub self_value: Option<Value<'a>>,
    /// Whether it keeps no values, no variable and no `self`: then it is
    /// the same function as any other made from its body (decision 0197).
    pub keeps_nothing: bool,
    /// The generation of the program it was made in (`kavach run --hot`).
    pub generation: usize,
}

/// Why evaluation stopped early.
#[derive(Debug)]
pub enum Flow<'a> {
    Return(Value<'a>),
    /// `break`, with the label it names, if any (spec 4.6).
    Break(Option<Rc<str>>),
    Continue(Option<Rc<str>>),
    /// `fail`: an error value travelling to the nearest handler (spec 5).
    Fail(Value<'a>),
    /// A bug (spec 5.6): stops the program.
    Panic(String, Span),
    /// `cli.exit(code)` (spec 14.6): ends the program with this exit code.
    Exit(i32),
    /// The task is cancelled (spec 9.6): every function it is in returns
    /// at once. Not an error: `catch` doesn't see it.
    Cancelled,
}

pub type Eval<'a> = Result<Value<'a>, Flow<'a>>;

impl PartialEq for Value<'_> {
    fn eq(&self, other: &Self) -> bool {
        use Value::*;
        match (self, other) {
            (Unit, Unit) | (None, None) => true,
            (Int(a, _), Int(b, _)) => a == b,
            (Float(a), Float(b)) => crate::map::same_float(*a, *b),
            (Float32(a), Float32(b)) => crate::map::same_float(f64::from(*a), f64::from(*b)),
            (Decimal(a), Decimal(b)) => a == b,
            (BigInt(a), BigInt(b)) | (Wide(a, _), Wide(b, _)) => a == b,
            // One form per value, so a big decimal never equals a small one.
            (BigDecimal(_), BigDecimal(_)) => crate::bigint::any_decimal(self)
                .zip(crate::bigint::any_decimal(other))
                .is_some_and(|(x, y)| x.compare(&y).is_eq()),
            (Bool(a), Bool(b)) => a == b,
            (Char(a), Char(b)) => a == b,
            // A value shared by both (a copy not yet changed) is equal to
            // itself without looking inside (decision 0039).
            (Str(a), Str(b)) => Rc::ptr_eq(a, b) || a == b,
            (BuiltinError(a), BuiltinError(b)) => Rc::ptr_eq(a, b) || a == b,
            (List(a), List(b)) => Rc::ptr_eq(a, b) || a == b,
            (Tuple(a), Tuple(b)) => a == b,
            (Map(a), Map(b)) => Rc::ptr_eq(a, b) || a == b,
            (Regex(a), Regex(b)) => a == b,
            (Ticker(a), Ticker(b)) => a == b,
            (Bytes(a), Bytes(b)) => Rc::ptr_eq(a, b) || a == b,
            (Reader(a), Reader(b)) => Rc::ptr_eq(a, b),
            (Stream(a), Stream(b)) => Rc::ptr_eq(a, b),
            (Socket(a), Socket(b)) => std::sync::Arc::ptr_eq(a, b),
            (FakeConn(a), FakeConn(b)) => Rc::ptr_eq(a, b),
            (Task(a), Task(b)) => std::sync::Arc::ptr_eq(a, b),
            (Tasks(a), Tasks(b)) => Rc::ptr_eq(a, b),
            (Channel(a, x), Channel(b, y)) => Rc::ptr_eq(a, b) && x.is_some() == y.is_some(),
            // Sets are equal when they hold the same values, in any order.
            (Set(a), Set(b)) => {
                Rc::ptr_eq(a, b)
                    || a.len() == b.len() && a.entries.iter().all(|(k, _)| b.get(k).is_some())
            }
            (
                Record {
                    def: d1,
                    fields: f1,
                    ..
                },
                Record {
                    def: d2,
                    fields: f2,
                    ..
                },
            ) => {
                d1 == d2
                    && (Rc::ptr_eq(f1, f2)
                        || crate::fields::same(compared_fields(*d1, f1), compared_fields(*d2, f2)))
            }
            (
                Variant {
                    union: u1,
                    name: n1,
                    fields: f1,
                    ..
                },
                Variant {
                    union: u2,
                    name: n2,
                    fields: f2,
                    ..
                },
            ) => u1 == u2 && n1 == n2 && (Rc::ptr_eq(f1, f2) || crate::fields::same(f1, f2)),
            (Shared(a), Shared(b)) => Rc::ptr_eq(a, b),
            (Weak(a), Weak(b)) => a.ptr_eq(b),
            (Range(a), Range(b)) => a.0 == b.0 && a.1 == b.1,
            (Context(_, a), b) | (b, Context(_, a)) => **a == *b,
            (Ok(a), Ok(b)) | (Err(a), Err(b)) => a == b,
            (Func(a, _), Func(b, _)) => a == b,
            // Only `std.memo` compares functions: the very same value, or
            // the same lambda keeping no values, as native code does
            // (decision 0197).
            (Closure(a), Closure(b)) => {
                let plain = a.keeps_nothing && b.keeps_nothing;
                Rc::ptr_eq(a, b)
                    || plain && std::ptr::eq(a.body, b.body) && a.generics == b.generics
            }
            (Member(s, a), Member(t, b)) => s == t && a == b,
            _ => false,
        }
    }
}

impl<'a> Value<'a> {
    /// A copy of the value, made here for a number or a `Bool`, which
    /// hold nothing to share: the common case, with no call.
    #[inline]
    pub(crate) fn copied(&self) -> Value<'a> {
        match self {
            Value::Float(f) => Value::Float(*f),
            Value::Int(n, p) => Value::Int(*n, *p),
            Value::Bool(b) => Value::Bool(*b),
            v => v.clone(),
        }
    }

    /// Lets go of the value, with no call for a number or a `Bool`,
    /// which hold nothing to let go of.
    #[inline]
    pub(crate) fn let_go(self) {
        match self {
            Value::Float(_) | Value::Int(..) | Value::Bool(_) => std::mem::forget(self),
            v => drop(v),
        }
    }

    /// A record of type `def` with these fields, type arguments and
    /// identity (`drops.rs`).
    pub(crate) fn record(
        def: DefId,
        name: Rc<str>,
        list: Vec<Field<'a>>,
        args: crate::type_args::TypeArgs,
        life: Option<Rc<Life<'a>>>,
    ) -> Self {
        let fields = Rc::new(Fields { list, args, life });
        Value::Record { def, name, fields }
    }

    /// Variant `name` of union `union`, as `record` makes a record.
    pub(crate) fn variant(
        union: DefId,
        name: Rc<str>,
        list: Vec<Field<'a>>,
        args: crate::type_args::TypeArgs,
        life: Option<Rc<Life<'a>>>,
    ) -> Self {
        let fields = Rc::new(Fields { list, args, life });
        Value::Variant {
            union,
            name,
            fields,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Field, Value};
    use crate::places::{Step, set};
    use kavach_checker::Prim;

    /// Every move of a value moves this many bytes: a record's fields
    /// live behind an `Rc` so that it stays this small.
    #[test]
    fn a_value_is_48_bytes() {
        assert_eq!(std::mem::size_of::<Value<'_>>(), 48);
    }

    /// A copy shares the fields until one of them changes, and never sees
    /// a later change of the other (spec 6.1).
    #[test]
    fn a_copy_of_a_record_keeps_its_fields() {
        let int = |n| Value::Int(n, Prim::Int);
        let mut point = Value::record(
            1,
            "Point".into(),
            vec![Field::plain("x", int(1))],
            None,
            None,
        );
        let copy = point.clone();
        assert_eq!(point, copy);
        set(&mut point, &[Step::Field("x")], int(2)).unwrap();
        assert_eq!(copy.display(), "Point(x: 1)");
        assert_eq!(point.display(), "Point(x: 2)");
    }
}
