// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The layout of heap values: `Shape` and its fields and variants, by
//! `TypeId` in `Program::shapes`.

use crate::ir::Type;

/// The layout of a heap value.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Shape {
    Str,
    /// Raw data, one byte per byte (spec 2.13).
    Bytes,
    /// An object of the runtime's that ends something when its last holder
    /// ends: a TCP listener or connection (`Listener`, `Connection`, spec
    /// 14.10), or a `Tasks`, which ends its tasks (spec 9.2).
    Socket,
    /// A file read as a `for` loop goes, giving items of this type: its
    /// lines (text) or pieces (`Bytes`) (spec 14.3).
    Reader(Type),
    /// An exact base-10 number (spec 2.1).
    Decimal,
    /// A whole number of any size (spec 2.1). Made, negated, converted
    /// and computed with by the same runtime calls as `Decimal`.
    BigInt,
    /// An error of any type (`! Error`): the object knows its own type.
    Error,
    List(Type),
    /// Keys and values in insertion order (spec 2.2).
    Map(Type, Type),
    /// Values in insertion order, each once (spec 14.2). Stored like a map
    /// whose values are all `Unit`.
    Set(Type),
    /// One value that every copy shares (`Shared<T>`, spec 6.2).
    Shared(Type),
    /// A spawned task that gives a value of this type (`Task<T>`, spec
    /// 9.1). The object behind it is the runtime's.
    Task(Type),
    /// Either end of a channel of values of this type (`Sender<T>`,
    /// `Receiver<T>`, spec 9.4): both ends are the one channel object.
    Channel(Type),
    /// A compiled regular expression (spec 14.8).
    Regex,
    /// A function value: parameter types, return type, and the error it
    /// can fail with (spec 3.4): one that can fail returns its value and
    /// an error, as a failing function does. The object behind it is a
    /// `Closure`.
    Func(Vec<Type>, Type, Option<Type>),
    /// A closure object: the function's address, then the captured values.
    Closure(Vec<Type>),
    /// An interface value (spec 2.15, decision 0029): the concrete value,
    /// its type (as a slot, for printing, equality and freeing), then one
    /// closure per method, in the interface's declared order.
    Iface {
        name: String,
        methods: Vec<(String, Type)>,
    },
    /// `none` is a null pointer. A present value is the inner pointer
    /// itself, or a box when the inner type is not a `Ref`.
    Optional(Type),
    Tuple(Vec<Type>),
    Record {
        name: String,
        fields: Vec<FieldShape>,
        /// It implements `Drop` (6.1): never flat, each item waits for `drop`.
        drop: bool,
        /// It implements `Columns`: lists keep it by columns (spec 2.26).
        columns: bool,
    },
    Union {
        name: String,
        variants: Vec<VariantShape>,
    },
    /// A number in a type (spec 2.9), as a type argument of a generic
    /// record or function: `width: 3` in `Grid<Float, width: 3>`. No value
    /// has this type; a number parameter reads its number.
    Num(i64),
    /// A whole-number type with its own limits (spec 2.1): `Int<bits:
    /// 24>` (`bits` 24) or `Int<range: 1..=9>` (`bits` 0). No value has
    /// this type: such values are `I64`s, and `RtOp::IntWhole` reads the
    /// limits and the name for its checks from here.
    Whole {
        lo: i64,
        hi: i64,
        bits: u16,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct FieldShape {
    pub name: String,
    pub ty: Type,
    pub secret: bool,
    /// Its names in JSON when those aren't just `name` (spec 2.12), the
    /// first for writing.
    pub json: Vec<String>,
}

impl FieldShape {
    /// The name it is written under in JSON (spec 2.12).
    pub fn json_name(&self) -> &str {
        self.json.first().unwrap_or(&self.name)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct VariantShape {
    pub name: String,
    pub fields: Vec<FieldShape>,
    /// The value an enum variant carries, which JSON writes (spec 2.6).
    pub value: Option<VariantValue>,
}

/// The value an enum variant carries (spec 2.6): a whole number or a
/// text. Lowering makes it from the syntax tree's own.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum VariantValue {
    Int(i128),
    Text(String),
}
