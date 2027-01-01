// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The Kavach resolver: links every name in a file to its declaration
//! (spec 1.4, 1.5, 10.1) and checks the rules that only need names:
//! unknown names, duplicates, naming styles, and assignments to `let`
//! bindings and parameters.
//!
//! Field and method names (`order.total`) need types, so the type checker
//! resolves those.

mod agent_members;
mod any_of;
mod assignable;
mod builtin_names;
mod cap_keys;
pub use cap_keys::{cap_plain, cap_whole};
mod decls;
mod floor_division;
pub use decls::module_const;
mod known_names;
mod module_types;
mod modules;
mod naming;
pub use naming::{WithParts, pascal_case_fix, same_but_case, snake_case_fix, with_parts};
mod offered;
mod patterns;
mod plain_strings;
mod prelude;
pub use prelude::{APART, cap_covers};
mod refusals;
pub use refusals::resolve_program;
mod resolver;
mod select;
mod set_names;
mod std_names;
mod tag_names;
mod types;
mod unused;
mod unused_params;
pub use unused_params::fixed_signatures;
mod walk;

use kavach_ast::{Code, File, Span};
pub use modules::{MODULES_ARE, Module};
pub use prelude::{
    CAPABILITIES, FIXED_TYPES, FUNCTIONS as PRELUDE_FUNCTIONS, TYPES as PRELUDE_TYPES,
};
use std::collections::HashMap;

/// Index into [`Resolution::defs`].
pub type DefId = usize;

#[derive(Clone, Debug, PartialEq)]
pub struct Def {
    pub name: String,
    pub kind: DefKind,
    /// Where it is declared; `None` for built-ins.
    pub span: Option<Span>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DefKind {
    Fn,
    Type,
    /// A union variant, with the union it belongs to.
    Variant {
        of: DefId,
    },
    Interface,
    Capability,
    Agent,
    /// A name brought in by `use`.
    Import,
    GenericParam,
    Param,
    Local {
        mutable: bool,
    },
    /// A field name inside a record's `invariant`.
    Field,
    /// `result` inside `ensure` (spec 7.2).
    Result,
    /// Part of the prelude (spec 10.2) or a built-in capability (spec 8.1).
    Builtin,
    /// Another module, brought in with `use orders` (spec 10.2).
    Module,
    /// A tag for literals, `literal sql: Query check …` (spec 10.15).
    Literal,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    /// Its kind (spec 13.6), set where the message is made.
    pub code: Code,
    pub message: String,
    pub span: Span,
}

/// A method that is never called, unless the checker finds a call of it
/// (spec 10.1).
#[derive(Clone, Debug)]
pub struct UnusedMethod {
    /// Whether the program writes its name after some `.`: in code with
    /// errors, that may be the call.
    pub named: bool,
    pub warning: Diagnostic,
}

/// What a message says of a module constant something would change: a
/// `let` in its place couldn't be read by a function (spec 1.13).
pub const MODULE_CONST_CHANGED: &str = "a `const` of the module, so it can't change: keep what changes in a `let` of `main`, and pass it to the functions that use it (spec 1.13)";

#[derive(Clone, Debug, Default)]
pub struct Resolution {
    pub defs: Vec<Def>,
    /// Every resolved name use, keyed by the start offset of its token.
    pub uses: HashMap<u32, DefId>,
    /// Bare variant names found in several unions (`Open` in `Door` and
    /// `Shop`). The type checker picks one from context (spec 2.6).
    pub ambiguous: HashMap<u32, Vec<DefId>>,
    /// The names of an arm's later patterns, by where each starts, with
    /// what the first one declares: `Pay.Card(id) | Pay.Cash(id)` (spec 4.3).
    pub same_names: HashMap<u32, DefId>,
    pub errors: Vec<Diagnostic>,
    pub warnings: Vec<Diagnostic>,
    pub unused_methods: Vec<UnusedMethod>,
    /// The module each `DefKind::Module` definition names, by index into
    /// the modules given to [`resolve_modules`].
    pub module_defs: HashMap<DefId, usize>,
    /// The modules, in order; the first is the entry file.
    pub modules: Vec<Module>,
    /// Which module names which in a `use`, by index: the methods an
    /// `extend` adds are there where its module is used (spec 2.5).
    pub uses_module: std::collections::HashSet<(usize, usize)>,
    /// Each declared name in the wrong style (spec 1.5), by the span of
    /// the declaration's name, with its right spelling: `kavach fmt`
    /// renames it and its uses.
    pub name_fixes: Vec<(Span, String)>,
    /// The variant each `Shape.Circle` in an expression names, by where
    /// `Circle` starts: for renames and queries. `uses` has a pattern's.
    pub variant_uses: HashMap<u32, DefId>,
    /// Module constants (spec 1.13): a top-level `const` of one name,
    /// which every function of its module can read.
    pub module_consts: std::collections::HashSet<DefId>,
    /// Each variable, parameter, type parameter or module name that hides
    /// another meaning of its name, and the one it hides (spec 1.15).
    pub hides: HashMap<DefId, DefId>,
    /// The built-in types' names the program has types of its own for
    /// (`type Task`): messages call the others "built-in" (spec 1.15).
    pub own_types: std::collections::HashSet<String>,
    /// The names marked `pub` (spec 10.1), for `m.members()` (14.32).
    pub public: std::collections::HashSet<DefId>,
    /// The unions given `Denied` as a capability's errors, as
    /// `File::refusals` (spec 8.2).
    pub refusals: Vec<(u32, String)>,
    /// The types and functions of each name, in order, made on the first
    /// lookup: a standard library type is looked up for nearly every
    /// expression checked, and walking every definition each time made
    /// checking slow.
    named: std::sync::OnceLock<HashMap<String, Vec<DefId>>>,
    /// The keys of the capabilities another module's shares a name with
    /// (`cap_keys.rs`), made on first use.
    cap_keys: std::sync::OnceLock<HashMap<DefId, String>>,
}

impl Resolution {
    /// What the name written at each place declares, by where it starts.
    pub fn declared(&self) -> impl Iterator<Item = (u32, DefId)> + '_ {
        (self.defs.iter().enumerate())
            .filter_map(|(id, d)| d.span.map(|s| (s.start, id)))
            .chain(self.same_names.iter().map(|(at, id)| (*at, *id)))
    }

    /// The built-in type or interface `t` names by itself, such as `Drop`
    /// in `type File: Drop`; `None` when it is one the program declares.
    pub fn builtin_named<'t>(&self, t: &'t kavach_ast::TypeExpr) -> Option<&'t str> {
        let kavach_ast::TypeKind::Named { path, .. } = &t.kind else {
            return None;
        };
        let [name] = path.segments.as_slice() else {
            return None;
        };
        self.def_at(name.span.start)
            .is_none_or(|d| d.kind == DefKind::Builtin)
            .then_some(name.name.as_str())
    }

    /// The line that says why `union` has a variant `Denied` nobody wrote
    /// (spec 8.2), for a message about its variants; empty for others.
    pub fn refusal_note(&self, union: DefId) -> String {
        let name = &self.defs[union].name;
        let at = self.defs[union].span.map(|s| s.start);
        match self.refusals.iter().find(|(start, _)| Some(*start) == at) {
            Some((_, cap)) => format!(
                "\nhelp: `{name}` is the error of the capability `{cap}`, whose calls can be refused by a limit or a person, so it also has the variant `Denied(reason: String)` (spec 8.2)"
            ),
            None => String::new(),
        }
    }

    /// The module the source at `offset` belongs to.
    pub fn module_at(&self, offset: u32) -> usize {
        self.modules
            .iter()
            .position(|m| offset >= m.start && offset < m.end)
            .unwrap_or(0)
    }
}

impl Resolution {
    /// The type `name` declared by the standard library module `module`
    /// that every program has, such as `Json` in `std.json` (spec 2.12).
    pub fn builtin_type(&self, module: &str, name: &str) -> Option<DefId> {
        let m = self.modules.iter().find(|m| m.name == module)?;
        self.declared_in(m, name, DefKind::Type)
    }

    /// The function `name` declared by the standard library module
    /// `module`, such as `wire` in `std.ai` (spec 8.4).
    pub fn builtin_fn(&self, module: &str, name: &str) -> Option<DefId> {
        let m = self.modules.iter().find(|m| m.name == module)?;
        self.declared_in(m, name, DefKind::Fn)
    }

    /// A type declared by any standard library module written in Kavach
    /// (`Json`, `FsError`).
    pub fn std_type(&self, name: &str) -> Option<DefId> {
        self.modules
            .iter()
            .filter(|m| m.name.starts_with("std."))
            .find_map(|m| self.declared_in(m, name, DefKind::Type))
    }

    /// The first type or function `name` of `kind` declared in module `m`.
    fn declared_in(&self, m: &Module, name: &str, kind: DefKind) -> Option<DefId> {
        let named = self.named.get_or_init(|| {
            let mut named: HashMap<String, Vec<DefId>> = HashMap::new();
            for (id, d) in self.defs.iter().enumerate() {
                if matches!(d.kind, DefKind::Type | DefKind::Fn) {
                    named.entry(d.name.clone()).or_default().push(id);
                }
            }
            named
        });
        named.get(name)?.iter().copied().find(|&id| {
            let d = &self.defs[id];
            d.kind == kind
                && d.span
                    .is_some_and(|s| s.start >= m.start && s.start < m.end)
        })
    }

    /// What the name starting at `offset` refers to.
    pub fn def_at(&self, offset: u32) -> Option<&Def> {
        self.uses.get(&offset).map(|&id| &self.defs[id])
    }
}

/// Resolves all names in one file.
pub fn resolve(file: &File) -> Resolution {
    let whole = Module {
        name: "main".into(),
        start: 0,
        end: u32::MAX,
        package: String::new(),
        library: false,
        root: false,
    };
    resolve_modules(file, &[whole])
}

/// Resolves the files of a project, parsed together: `modules` says where
/// each one is. The first module is the entry file (spec 10.3).
pub fn resolve_modules(file: &File, modules: &[Module]) -> Resolution {
    resolver::Resolver::new().run_modules(file, modules)
}
