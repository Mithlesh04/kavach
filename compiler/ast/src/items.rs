// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Declarations: functions, types, interfaces, agents, `use` and tests.

use crate::{Block, Expr, Ident, Path, Span, Stmt, TypeExpr};

/// One `.kav` file.
#[derive(Clone, Debug, PartialEq)]
pub struct File {
    pub items: Vec<Item>,
    /// Where each untagged string in quotes starts, in order: the resolver
    /// warns when one looks like it wanted a template (spec 1.7).
    pub plain_strings: Vec<u32>,
    /// Each `7 // 2`, where the `//` may be meant to divide: the resolver
    /// warns (spec 1.2).
    pub floor_divisions: Vec<crate::FloorDivision>,
    /// The unions given the variant `Denied(reason: String)` as a
    /// capability's methods fail with them (spec 8.2): where each one's
    /// name starts, and that capability. Filled by the resolver.
    pub refusals: Vec<(u32, String)>,
    /// Where the name of each tag's function starts, in order: a tag
    /// names a function, never a variable or a module (spec 1.16).
    pub tag_names: Vec<u32>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub kind: ItemKind,
    /// `///` doc comments written just before the item.
    pub docs: Vec<String>,
    pub is_pub: bool,
    /// `pub(out)` (spec 10.1): other packages may use it too.
    pub is_out: bool,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ItemKind {
    Fn(FnDecl),
    Type(TypeDecl),
    Interface(InterfaceDecl),
    Extend(ExtendDecl),
    Capability(CapabilityDecl),
    Agent(AgentDecl),
    Use(UseDecl),
    Test(TestDecl),
    /// `literal sql: Query check check_sql language "sql"` (spec 10.15).
    Literal(LiteralDecl),
    /// A top-level statement in an entry file (spec 1.3).
    Stmt(Stmt),
}

/// A tag for literals: `name"…"` makes a `ty` holding the text, and
/// function `check` finds its problems when the program is compiled.
#[derive(Clone, Debug, PartialEq)]
pub struct LiteralDecl {
    pub name: Ident,
    pub ty: TypeExpr,
    pub check: Ident,
    /// `param p`: the function writing the n-th `{…}` of a tagged
    /// template in its text, as `$1`.
    pub param: Option<Ident>,
    /// `schema "db/schema.sql"`: the file whose text the checker gets
    /// too, as written, and where (spec 10.15).
    pub schema: Option<(String, Span)>,
    /// `schema? "…"`: a missing file reaches the checker as `""`.
    pub schema_optional: bool,
    /// What editors colour the inside as.
    pub language: Option<String>,
}

/// What a `gpu fn` is for (spec 15): a `map` and the like, a draw's
/// corners or pixels, or a kernel `gpu.run` runs (15.7).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GpuStage {
    #[default]
    Compute,
    Vertex,
    Fragment,
    Kernel,
}

/// `uses Net(host: "api.stripe.com", port: 443)` (spec 8.1): the only
/// host and port the function's addresses may have; `None` allows any.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NetScope {
    pub host: Option<String>,
    pub port: Option<u16>,
}

/// A function, method or agent handler, with its full signature (spec 3.5).
#[derive(Clone, Debug, PartialEq)]
pub struct FnDecl {
    pub name: Ident,
    pub generics: Vec<GenericParam>,
    pub params: Vec<Param>,
    /// `where T: Floating`: a method's bounds on its type's parameters,
    /// so it is there only for the types that meet them (spec 2.9).
    pub where_bounds: Vec<GenericParam>,
    /// `-> Type`; `None` means the function returns nothing (spec 3.1).
    pub ret: Option<TypeExpr>,
    /// `-> secret T`: its result is a secret (spec 8.7).
    pub ret_secret: bool,
    /// `audited fn`: `kavach audit` lists its calls (spec 10.15).
    pub is_audited: bool,
    /// `hook fn`: each call gets an id; called only in straight-line
    /// code (spec 3.11).
    pub is_hook: bool,
    /// `! ErrorType` (spec 5.1).
    pub errors: Option<TypeExpr>,
    /// `uses Net, Payments.refund` (spec 8.1).
    pub uses: Vec<Path>,
    /// The folder of `uses Fs("./data")`: file access is kept inside it.
    pub fs_scope: Option<String>,
    /// The program of `uses Process("git")`: only it may be run (14.23).
    pub process_scope: Option<String>,
    /// The host and port of `uses Net(host:, port:)` (spec 8.1).
    pub net_scope: Option<Box<NetScope>>,
    pub requires: Vec<Expr>,
    pub ensures: Vec<Expr>,
    pub examples: Vec<Example>,
    /// `None` for signatures in interfaces, capabilities and `extern`.
    pub body: Option<Block>,
    /// The C library of a function declared in `extern c "name" { … }`
    /// (spec 10.7); the parser gives each its own item.
    pub c_library: Option<String>,
    /// `...` after a C function's parameters: it takes more, as C's
    /// `printf` does (spec 10.7).
    pub c_variadic: bool,
    /// `const name: Ptr<T>` in `extern c "name" { … }` (spec 10.7): not
    /// a function but the address of the C variable `name`, of type
    /// `ret`.
    pub c_variable: bool,
    /// A function of `extern c library Name { … }` (spec 10.7), which
    /// the program loads while running: `Name.open`, or the block's
    /// function of this number, a method of the loaded library.
    pub c_loaded: Option<CLoaded>,
    /// `gpu fn`: may run on the GPU, so uses only what a GPU can (spec 15).
    pub is_gpu: bool,
    /// `gpu vertex fn` or `gpu fragment fn` (spec 15.3), or `gpu kernel
    /// fn` (15.7).
    pub gpu_stage: GpuStage,
    /// `gpu(n) fn`: its GPU work on device `n` (spec 15.6).
    pub gpu_device: Option<u64>,
    /// `unsafe gpu kernel fn` (spec 15.9): a kernel run in groups.
    pub is_unsafe: bool,
    /// `deprecated "…" fix …` on the line before (spec 12.6).
    pub deprecated: Option<Box<Deprecation>>,
}

impl FnDecl {
    /// `fn add(inout self, x: Int)`: a method that changes the value it is
    /// called on (spec 2.5).
    pub fn self_inout(&self) -> bool {
        (self.params.first()).is_some_and(|p| p.is_inout && p.name.name == "self")
    }
}

/// What a function of a library loaded while running is (spec 10.7).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CLoaded {
    /// `Name.open(path)`: loads the library and finds its functions.
    Open,
    /// The block's function of this number.
    Function(usize),
}

/// `deprecated "use refund_order instead" fix refund_order(order)`.
#[derive(Clone, Debug, PartialEq)]
pub struct Deprecation {
    pub message: String,
    /// What a call becomes; the function's parameters stand for its
    /// arguments.
    pub fix: Option<Expr>,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GenericParam {
    pub name: Ident,
    /// `T: Comparable` bounds.
    pub bounds: Vec<TypeExpr>,
    /// `size: Int = 64`: a number parameter's default (spec 2.9).
    pub default: Option<Expr>,
}

impl GenericParam {
    /// Whether this is a number parameter, `width: Int` (spec 2.9),
    /// rather than a type parameter.
    pub fn is_number(&self) -> bool {
        matches!(self.bounds.as_slice(), [b] if matches!(&b.kind,
            crate::TypeKind::Named { path, args }
                if args.is_empty() && path.segments.len() == 1 && path.segments[0].name == "Int"))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Param {
    pub name: Ident,
    /// Always written, except for `self`.
    pub ty: Option<TypeExpr>,
    pub default: Option<Expr>,
    /// `secret card: String`: it may receive a secret (spec 8.7).
    pub is_secret: bool,
    /// `inout n: Int`: the caller's variable comes in, and its last value
    /// goes back (spec 3.9).
    pub is_inout: bool,
}

/// `example call == value` or `example call fails Error` (spec 7.6).
#[derive(Clone, Debug, PartialEq)]
pub struct Example {
    pub expr: Expr,
    pub fails: Option<Expr>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TypeDecl {
    pub name: Ident,
    pub generics: Vec<GenericParam>,
    /// Interfaces or capabilities after `:`.
    pub implements: Vec<TypeExpr>,
    pub body: TypeBody,
}

#[derive(Clone, Debug, PartialEq)]
pub enum TypeBody {
    Record(RecordBody),
    Union(Vec<Variant>),
    /// `type Handler = (on: fn(Int) -> Int)`: an alias of an anonymous
    /// record type (spec 2.14).
    Alias(TypeExpr),
}

#[derive(Clone, Debug, PartialEq)]
pub struct RecordBody {
    pub fields: Vec<Field>,
    pub methods: Vec<Item>,
    pub invariants: Vec<Expr>,
    /// `type NetId = distinct Int` (spec 2.21): a record whose one field,
    /// `value`, is what it holds, made as that value alone.
    pub distinct: bool,
    /// `union Name { … }` in `extern c` (spec 10.7): C's union, whose
    /// fields all start at the same place.
    pub c_union: bool,
    /// `json camel` (spec 2.12): the fields with no JSON name written get
    /// the camelCase one, in `json`, from the driver.
    pub json_camel: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Field {
    pub name: Ident,
    pub ty: TypeExpr,
    /// Its names in JSON when those aren't just its own (spec 2.12), the
    /// first for writing: written, `kind: String as "type" | "kind"`, or
    /// from `json camel` on its record, at the field's name.
    pub json: Vec<Ident>,
    pub default: Option<Expr>,
    pub is_pub: bool,
    /// `pub(read)` (spec 10.1): other modules read it, only its type's
    /// module changes it.
    pub is_read: bool,
    pub is_secret: bool,
    pub docs: Vec<String>,
}

impl Field {
    /// The name it is written under in JSON (spec 2.12).
    pub fn json_name(&self) -> &str {
        self.json_names()[0].name.as_str()
    }

    /// Every name it has in JSON (spec 2.12), the first for writing.
    pub fn json_names(&self) -> &[Ident] {
        match &self.json[..] {
            [] => std::slice::from_ref(&self.name),
            names => names,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Variant {
    pub name: Ident,
    pub fields: Vec<Field>,
    /// An enum variant's value: `NotFound = 404`, `Get = "GET"` (spec 2.6).
    pub value: Option<VariantValue>,
}

/// The value an enum variant carries (spec 2.6): a whole number or a text.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum VariantValue {
    Int(i128),
    Text(String),
}

impl VariantValue {
    /// The value as it is written in a message: `404`, `"GET"`.
    pub fn shown(&self) -> String {
        match self {
            VariantValue::Int(n) => n.to_string(),
            VariantValue::Text(t) => format!("\"{t}\""),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct InterfaceDecl {
    pub name: Ident,
    pub generics: Vec<GenericParam>,
    pub methods: Vec<Item>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ExtendDecl {
    /// `extend<S> App<S>`: names for the type's own parameters (spec 2.5).
    pub generics: Vec<GenericParam>,
    pub target: TypeExpr,
    pub implements: Vec<TypeExpr>,
    pub methods: Vec<Item>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CapabilityDecl {
    pub name: Ident,
    pub methods: Vec<Item>,
}

impl CapabilityDecl {
    /// Whether its methods have bodies, so it is its own implementation
    /// (spec 8.2). The parser made sure all of them have one, or none.
    pub fn has_bodies(&self) -> bool {
        (self.methods.iter()).any(|m| matches!(&m.kind, ItemKind::Fn(f) if f.body.is_some()))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AgentDecl {
    pub name: Ident,
    pub members: Vec<AgentMember>,
}

/// The parts of an agent (spec 8.3).
#[derive(Clone, Debug, PartialEq)]
pub enum AgentMember {
    Can(Vec<Path>),
    Limit {
        target: Path,
        rules: Vec<LimitRule>,
    },
    Approve {
        target: Path,
        when: Expr,
        by: Expr,
        /// How long a request may wait (`within 2.days`): a `Duration`;
        /// without it, 7 days (decision 0072).
        within: Option<Expr>,
    },
    On(FnDecl),
    /// `model careful`: the `Model` its `ask`s use (spec 8.3, decision
    /// 0056).
    Model(Expr),
    /// `settings standard()`: its `AgentSettings` (spec 8.5, decision 0060).
    Settings(Expr),
}

/// `sum(amount) <= 50_000 per day`
#[derive(Clone, Debug, PartialEq)]
pub struct LimitRule {
    pub expr: Expr,
    pub per: Option<Ident>,
}

/// `use billing.invoice.{Invoice, create}` or `use std.collections.Set as HashSet`.
#[derive(Clone, Debug, PartialEq)]
pub struct UseDecl {
    pub path: Path,
    pub names: Vec<Ident>,
    pub alias: Option<Ident>,
}

/// `test "name" uses Net with Payments = FakePayments() { … }` (spec 11.8).
#[derive(Clone, Debug, PartialEq)]
pub struct TestDecl {
    pub name: Expr,
    pub uses: Vec<Path>,
    /// Each capability and its implementation. `with Payments.refund =
    /// (order_id, amount) => …`, a fake of one method, comes from the
    /// parser as the name `Payments.refund`; before names are resolved,
    /// the driver writes a type for it (decision 0317).
    pub with: Vec<(Ident, Expr)>,
    /// `approvals: [yes, no]`: the answers to the agents' approval
    /// requests, in order (`true` for `yes`); `None` without the clause.
    pub approvals: Option<Vec<bool>>,
    pub body: Block,
}

/// What the name of a type the driver writes for a test's fakes of
/// methods starts with (decision 0317): `KavachFakePayments0`.
pub const METHOD_FAKE: &str = "KavachFake";

/// Whether `name` is that of such a type.
pub fn is_method_fake(name: &str) -> bool {
    name.starts_with(METHOD_FAKE)
}

/// Why a call of `call` (`Payments.charge`) panics in a test that fakes
/// other methods of its capability but not this one (decision 0317).
pub fn not_faked(call: &str) -> String {
    format!("`{call}` has no fake in this test: give it one, `with {call} = …` (spec 11.8)")
}
