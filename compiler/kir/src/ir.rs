// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The KIR data types.

pub use crate::list_layout::{FLAT_MAX, columns, flat_width, item_bytes, packed_size, text_list};
pub use crate::rt_op::RtOp;
pub use crate::shape::{FieldShape, Shape, VariantShape, VariantValue};

/// How a value is stored in machine code. Heap values (text, lists,
/// records, unions, optionals) are `Ref`: a counted pointer to a run-time
/// object whose layout is described by `Program::shapes[id]`.
/// Scalar types in the order their run-time codes count; `Ref(id)` is
/// `100 + id`. The runtime and interface boxes (spec 2.15) share it.
pub const TYPE_CODES: [Type; 13] = [
    Type::I8,
    Type::I16,
    Type::I32,
    Type::I64,
    Type::U8,
    Type::U16,
    Type::U32,
    Type::U64,
    Type::F64,
    Type::Bool,
    Type::Unit,
    Type::Char,
    Type::F32,
];

pub fn type_code(t: Type) -> i64 {
    match t {
        Type::Ref(id) => 100 + id as i64,
        t => TYPE_CODES.iter().position(|x| *x == t).unwrap_or(3) as i64,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Type {
    I8,
    I16,
    I32,
    I64,
    U8,
    U16,
    U32,
    U64,
    F64,
    Bool,
    Char,
    Unit,
    Ref(TypeId),
    /// IEEE single precision (`Float32`, spec 2.1). In a heap slot, its
    /// 32 bits, zero-extended.
    F32,
}

impl Type {
    pub fn is_int(self) -> bool {
        self.is_signed() || matches!(self, Type::U8 | Type::U16 | Type::U32 | Type::U64)
    }

    pub fn is_signed(self) -> bool {
        matches!(self, Type::I8 | Type::I16 | Type::I32 | Type::I64)
    }

    /// `Float` or `Float32`.
    pub fn is_float(self) -> bool {
        matches!(self, Type::F64 | Type::F32)
    }

    pub fn is_ref(self) -> bool {
        matches!(self, Type::Ref(_))
    }

    pub fn bits(self) -> u32 {
        match self {
            Type::I8 | Type::U8 | Type::Bool => 8,
            Type::I16 | Type::U16 => 16,
            Type::I32 | Type::U32 | Type::Char | Type::F32 => 32,
            Type::Unit => 0,
            _ => 64,
        }
    }

    /// The Kavach name, for run-time messages ("doesn't fit in Int").
    pub fn kavach_name(self) -> &'static str {
        match self {
            Type::I8 => "Int8",
            Type::I16 => "Int16",
            Type::I32 => "Int32",
            Type::I64 => "Int",
            Type::U8 => "UInt8",
            Type::U16 => "UInt16",
            Type::U32 => "UInt32",
            Type::U64 => "UInt64",
            Type::F64 => "Float",
            Type::F32 => "Float32",
            Type::Bool => "Bool",
            Type::Char => "Char",
            Type::Unit => "nothing",
            Type::Ref(_) => "value",
        }
    }
}

pub type Local = u32;
pub type FuncId = u32;
pub type TypeId = u32;

/// What `RtOp::IntWhole` does, by its place here: the operators, `neg`
/// and `~`, `fits` (whether a number fits the type, `b` its type's
/// code), and the `wrapping_*` and `checked_*` methods (spec 5.6).
pub const WHOLE_OPS: [&str; 21] = [
    "+",
    "-",
    "*",
    "/",
    "%",
    "<<",
    ">>",
    "**",
    "&",
    "|",
    "^",
    "neg",
    "~",
    "fits",
    "wrapping_add",
    "wrapping_sub",
    "wrapping_mul",
    "checked_add",
    "checked_sub",
    "checked_mul",
    "checked_div",
];

pub struct Program {
    pub path: String,
    pub functions: Vec<Function>,
    /// `main`, or the top-level statements (spec 1.3).
    pub entry: FuncId,
    /// A library's exports: function, C name, `c_abi::export_descriptor` (0026, 0228).
    pub exports: Vec<(FuncId, String, String)>,
    /// The layout of every heap type, by `TypeId`.
    pub shapes: Vec<Shape>,
    /// Functions from this index on are `quiet` loop chunks (decision
    /// 0031): their checks return 1 instead of panicking.
    pub quiet_from: FuncId,
    /// Lines of loops that wait for the GPU each round, and why, for
    /// `kavach check` (decision 0067).
    pub notes: Vec<(u32, String)>,
    /// Built with `--tracy`: `main` starts Tracy's client first (spec
    /// 14.12, decision 0123).
    pub tracy: bool,
    /// Built with `--debug`, for a debugger: not optimized, with copies
    /// of text a debugger reads (spec 10.5, decision 0322).
    pub debug: bool,
    /// A native test program that `kavach test` gives scripted approvals
    /// (spec 11.8): `main` reads them first, so a test that leaves
    /// answers fails even when no request came. Other programs don't link
    /// that code.
    pub approvals: bool,
    /// Reaches a `spawn cores` (9.8): native code keeps a pool and stack limit per thread.
    pub cores: bool,
    /// The bytes of the embedded files (spec 10.16), which native code
    /// puts in read-only data: `RtOp::BytesData`'s operand is an index.
    pub blobs: Vec<std::sync::Arc<[u8]>>,
    /// What each line of inlined code stands for (`inlined.rs`).
    pub inlined: Vec<crate::inlined::Inlined>,
}

pub struct Function {
    pub name: String,
    pub params: Vec<Local>,
    pub ret: Type,
    /// The type of every local, by index.
    pub locals: Vec<Type>,
    /// The program's names of the locals that have one, for debuggers
    /// (spec 10.5): a parameter or a variable, its local, and whether it
    /// holds a secret (8.7), which a debugger never sees.
    pub names: Vec<(Local, String, bool)>,
    pub body: Block,
    pub line: u32,
    /// The function can fail (`! E`, spec 5): it also returns an error
    /// pointer, which is 0 on success.
    pub fails: bool,
    /// A C function (`extern c`, spec 10.7): its library. It has no body
    /// here; native code calls the C symbol `name`.
    pub external: Option<String>,
    /// A C function that takes more arguments after its own, as `...`
    /// says (spec 10.7): each call passes them as their types are.
    pub variadic: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Block {
    pub stmts: Vec<Stmt>,
    /// The block's value, if it has one.
    pub value: Option<Box<Expr>>,
}

#[derive(Clone, Debug)]
pub enum Stmt {
    Let(Local, Expr),
    Expr(Expr),
    While {
        cond: Expr,
        body: Block,
    },
    /// `for var in start..end` (or `..=` when `inclusive`).
    ForRange {
        var: Local,
        start: Expr,
        end: Expr,
        inclusive: bool,
        body: Block,
    },
    /// `for var in list`, where `list` is a local holding the list and
    /// `index` counts from 0 (for `enumerate`).
    ForEach {
        var: Local,
        index: Local,
        list: Local,
        body: Block,
    },
    /// Calls something that can fail, keeping its value and its error
    /// (0 when it succeeded) in two locals.
    LetResult {
        value: Local,
        error: Local,
        call: Expr,
    },
    Return(Option<Expr>),
    Break,
    Continue,
    Print(Vec<PrintPart>),
    /// Panics with `message` when `cond` is false: contracts and `assert`.
    Check {
        cond: Expr,
        message: String,
        line: u32,
    },
}

#[derive(Clone, Debug)]
pub enum PrintPart {
    Text(String),
    Value(Expr),
}

#[derive(Clone, Debug)]
pub struct Expr {
    pub kind: ExprKind,
    pub ty: Type,
    /// For run-time messages ("at file.kav:12"). 0 for a call the
    /// compiler made, as around a function used as a value: the list of
    /// the calls that led to a panic leaves it out (spec 5.6).
    pub line: u32,
}

impl Expr {
    /// Whether this calls a function or the runtime.
    pub fn is_call(&self) -> bool {
        matches!(
            self.kind,
            ExprKind::Call(..) | ExprKind::CallValue(..) | ExprKind::Rt(..)
        )
    }
}

#[derive(Clone, Debug)]
pub enum ExprKind {
    Int(i128),
    Float(f64),
    Bool(bool),
    Char(char),
    Str(String),
    /// A `Decimal` or `BigInt` literal, as written: the type tells which.
    Decimal(String),
    /// Text made from the printed form of each part (string interpolation).
    Format(Vec<Expr>),
    Local(Local),
    /// The last read of a heap variable: its value is handed over and the
    /// variable emptied, so it needn't be shared (`moves.rs`).
    Move(Local),
    /// Assignment, as an expression of type `Unit`.
    Assign(Local, Box<Expr>),
    Unary(UnOp, Box<Expr>),
    Binary(BinOp, Box<Expr>, Box<Expr>),
    /// Integer arithmetic that the range pass (`ranges.rs`) proved can
    /// never fail, so it needs no check.
    Fast(FastOp, Box<Expr>, Box<Expr>),
    And(Box<Expr>, Box<Expr>),
    Or(Box<Expr>, Box<Expr>),
    Call(FuncId, Vec<Expr>),
    /// A function value: function `func` (whose first parameter is the
    /// closure), with `captures` stored in a closure object of type `env`.
    /// With an `env` of `Unit` and no captures, it is the bare address of
    /// `func`, an `I64` that C calls back (spec 10.7).
    Closure {
        func: FuncId,
        env: Type,
        captures: Vec<Expr>,
    },
    /// Calls a function value with these arguments.
    CallValue(Box<Expr>, Vec<Expr>),
    If(Box<Expr>, Block, Block),
    Block(Block),
    /// Runs the first block; if a check in it fails (a panic), runs the
    /// second instead. The second is the code as written, which then
    /// fails where the program says; the first does the same work faster
    /// and sets only its own locals (`fuse.rs`).
    Fallback(Block, Block),
    /// Converts a number to `ty` (spec 2.1), panicking if it doesn't fit.
    /// `false` means the value is proven to fit (`ranges.rs`), so no
    /// check is emitted.
    Convert(Box<Expr>, bool),
    Panic(String),
    /// The missing optional.
    None,
    /// Wraps a value as a present optional of type `ty`.
    Some(Box<Expr>),
    IsSome(Box<Expr>),
    /// The value inside an optional; panics on `none`.
    Unwrap(Box<Expr>),
    /// A record (`variant` 0) or a union variant, with every field in order.
    Record {
        variant: u32,
        fields: Vec<Expr>,
    },
    GetField(Box<Expr>, u32),
    /// A copy of a record with one field changed (copy-on-write).
    SetField(Box<Expr>, u32, Box<Expr>),
    /// Whether a union value is the variant at this index.
    HasVariant(Box<Expr>, u32),
    List(Vec<Expr>),
    /// A map literal: keys and values in order.
    Map(Vec<(Expr, Expr)>),
    Tuple(Vec<Expr>),
    /// `list[i]`, or element `i` of a tuple; panics when out of range.
    Index(Box<Expr>, Box<Expr>),
    /// `list[i]` where a check before proved `i` in range, so it needs no
    /// check of its own (made by `jam.rs`).
    InRange(Box<Expr>, Box<Expr>),
    /// A built-in method of text, lists, maps, `Shared` or integers, with
    /// up to three operands, or four for an op whose runtime takes its
    /// result's type from its first (`RtOp::BuilderReplace`): the fourth
    /// goes where the type's code would.
    Rt(RtOp, Vec<Expr>),
    /// `Int(text)` and friends: can fail, so only inside `LetResult`.
    Parse(Box<Expr>),
    /// Returns from the function with this error (spec 5.1).
    Fail(Box<Expr>),
    /// An error with text added in front (`try … context "…"`, spec 5.7).
    Context(Box<Expr>, Box<Expr>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FastOp {
    Add,
    Sub,
    Mul,
    /// `a % b` where `0 <= a < 2 * b`: one compare and one subtract.
    RemOnce,
    /// `a / b` and `a % b` where `a >= 0` and `b > 0`: unsigned division,
    /// which is shorter than signed division by a constant.
    DivPositive,
    RemPositive,
    /// The same when both are also below 2³²: 32-bit division, which is
    /// faster, and which vector units have.
    DivSmall,
    RemSmall,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnOp {
    Neg,
    Not,
    BitNot,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    BitAnd,
    BitOr,
    BitXor,
    Shl,
    Shr,
}

impl BinOp {
    pub fn symbol(self) -> &'static str {
        match self {
            BinOp::Add => "+",
            BinOp::Sub => "-",
            BinOp::Mul => "*",
            BinOp::Div => "/",
            BinOp::Rem => "%",
            BinOp::Eq => "==",
            BinOp::Ne => "!=",
            BinOp::Lt => "<",
            BinOp::Le => "<=",
            BinOp::Gt => ">",
            BinOp::Ge => ">=",
            BinOp::BitAnd => "&",
            BinOp::BitOr => "|",
            BinOp::BitXor => "^",
            BinOp::Shl => "<<",
            BinOp::Shr => ">>",
        }
    }
}
