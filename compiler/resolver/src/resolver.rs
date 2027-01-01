// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Scopes, definitions and lookups.

use crate::naming::{closest, mixed_scripts};
use crate::prelude;
use crate::{Def, DefId, DefKind, Diagnostic, Resolution};
use kavach_ast::{Arg, Code, Expr, ExprKind, FloorDivision, Ident, Span};
use std::collections::HashMap;

/// What another language's print becomes (spec 1.10, 13.6).
const PRINT: &str = "Kavach writes a line with `print(x)`: `console.log`, `println`, `printf`, `fmt.Println`, `System.out.println` and `Console.WriteLine` are other languages' (spec 1.10)";

pub(crate) struct Resolver {
    pub(crate) res: Resolution,
    /// How many `unsafe` blocks the code being resolved is inside: there an
    /// index target may be a `Ptr`, which the checker tells apart.
    pub(crate) in_unsafe: u32,
    /// Whether the body being resolved is an `inout self` method's, where
    /// `self` is a variable (spec 2.5).
    pub(crate) self_inout: bool,
    /// Whether the type being resolved is one a value is tested against,
    /// `x is T` or `s: T` in a `match`, where a variant may be written.
    pub(crate) testing: bool,
    /// Innermost last. Scope 0 is the prelude, scope 1 the module.
    pub(crate) scopes: Vec<HashMap<String, DefId>>,
    /// Names declared by `const`/`const` later in each open block, to explain
    /// "used before its `const`" instead of just "not defined".
    pub(crate) later: Vec<Vec<String>>,
    /// The names the entry file's top-level `let`s declare: variables of
    /// `main`, which functions can't read (spec 1.13).
    pub(crate) top_lets: std::collections::HashSet<String>,
    /// The names a top-level `const` or `let` takes apart (`const (a, b)
    /// = …`): also variables of `main` (spec 1.13).
    pub(crate) top_parts: std::collections::HashSet<String>,
    /// Every variant name and the variants that have it.
    pub(crate) variants: HashMap<String, Vec<DefId>>,
    /// The variants of each union type, by name.
    pub(crate) union_variants: HashMap<DefId, HashMap<String, DefId>>,
    /// Capability → method → parameter names, for agent `limit` and
    /// `approve` rules, which can use the method's parameters (spec 8.3).
    /// Each capability's methods' parameter names, by its declaration.
    pub(crate) capability_params: HashMap<DefId, HashMap<String, Vec<String>>>,
    /// While an agent's rule is resolved: the names it can use, written out
    /// for the message about a name it can't (spec 8.3).
    pub(crate) rule_names: Option<String>,
    /// The fields of the type whose methods are being resolved.
    pub(crate) own_fields: Vec<String>,
    pub(crate) modules: crate::modules::Modules,
    /// Each type's declaration (its name's start), and its parameters.
    pub(crate) type_ids: HashMap<u32, DefId>,
    pub(crate) type_params: HashMap<DefId, Vec<DefId>>,
    /// `extend<S> App<S>`: each name the extend gives, the type, and the
    /// place of the parameter it names, made the type's own at the end.
    pub(crate) extend_params: Vec<(DefId, DefId, usize)>,
    /// Where each module constant's name is written (spec 1.13).
    pub(crate) const_spans: std::collections::HashSet<u32>,
    /// While an arm's later pattern is resolved (`any_of.rs`).
    pub(crate) same_names: Option<crate::any_of::SameNames>,
    /// Where each untagged string in quotes starts (spec 1.7).
    pub(crate) plain_strings: Vec<u32>,
    /// Where each tag's name starts (spec 1.16).
    pub(crate) tag_names: Vec<u32>,
    /// The file's `7 // 2`s, those not yet met (spec 1.2).
    pub(crate) floor_divisions: Vec<FloorDivision>,
    /// Names a `for` or a `match` arm takes (spec 4.4): `const`, but not
    /// declared with `const`, so changing one gets its own advice.
    pub(crate) taken: std::collections::HashSet<DefId>,
    /// Where a name is read as a value, not called: a function named
    /// there is used as a value (spec 1.4), so its signature is fixed.
    pub(crate) values: std::collections::HashSet<u32>,
    /// Every name the program's own code writes after a `.`: the methods
    /// it may call (spec 10.1).
    pub(crate) members: std::collections::HashSet<String>,
    /// Where each parameter of a function with a body is named.
    pub(crate) param_spans: std::collections::HashSet<u32>,
    /// Whether the type being resolved is a test's fake of methods
    /// (decision 0317), whose signatures are copied from the capability.
    pub(crate) in_fake: bool,
}

impl Resolver {
    pub(crate) fn new() -> Self {
        let mut r = Resolver {
            res: Resolution::default(),
            in_unsafe: 0,
            self_inout: false,
            scopes: vec![HashMap::new()],
            later: Vec::new(),
            testing: false,
            top_lets: Default::default(),
            top_parts: Default::default(),
            variants: HashMap::new(),
            union_variants: HashMap::new(),
            capability_params: HashMap::new(),
            rule_names: None,
            own_fields: Vec::new(),
            taken: Default::default(),
            modules: Default::default(),
            type_ids: HashMap::new(),
            type_params: HashMap::new(),
            extend_params: Vec::new(),
            const_spans: Default::default(),
            same_names: None,
            plain_strings: Vec::new(),
            tag_names: Vec::new(),
            floor_divisions: Vec::new(),
            values: Default::default(),
            members: Default::default(),
            param_spans: Default::default(),
            in_fake: false,
        };
        let builtins = prelude::TYPES
            .iter()
            .chain(prelude::CAPABILITIES)
            .chain(prelude::FUNCTIONS)
            .chain(prelude::STD_ONLY);
        for name in builtins {
            let id = r.add_def(name, DefKind::Builtin, None);
            r.scopes[0].insert(name.to_string(), id);
        }
        r.scopes.push(HashMap::new());
        r
    }

    /// Only the prelude, then an empty scope for a module's own names.
    pub(crate) fn reset_scopes(&mut self) {
        self.scopes.truncate(1);
        self.scopes.push(HashMap::new());
    }

    pub(crate) fn take_module_scope(&mut self) -> HashMap<String, DefId> {
        std::mem::take(&mut self.scopes[1])
    }

    pub(crate) fn set_module_scope(&mut self, scope: HashMap<String, DefId>) {
        self.scopes[1] = scope;
    }

    pub(crate) fn finish(mut self) -> Resolution {
        // `extend<S> App<S>`: `S` is `App`'s own parameter (spec 2.5).
        for (own, ty, i) in std::mem::take(&mut self.extend_params) {
            let Some(&param) = self.type_params.get(&ty).and_then(|ps| ps.get(i)) else {
                continue;
            };
            for d in self.res.uses.values_mut().filter(|d| **d == own) {
                *d = param;
            }
        }
        self.res.errors.sort_by_key(|e| e.span.start);
        self.res.warnings.sort_by_key(|e| e.span.start);
        self.res
    }

    pub(crate) fn add_def(&mut self, name: &str, kind: DefKind, span: Option<Span>) -> DefId {
        self.res.defs.push(Def {
            name: name.to_string(),
            kind,
            span,
        });
        self.res.defs.len() - 1
    }

    pub(crate) fn error(&mut self, span: Span, code: Code, message: impl Into<String>) {
        let error = Diagnostic {
            code,
            message: message.into(),
            span,
        };
        // A permission with a block of rules is in the tree once for `can`,
        // `limit` and each `approve` (spec 8.3): one mistake, one message.
        if !self.res.errors.contains(&error) {
            self.res.errors.push(error);
        }
    }

    /// What `name` names in the innermost scope.
    pub(crate) fn in_scope(&self, name: &str) -> Option<DefId> {
        self.scopes.last().and_then(|s| s.get(name)).copied()
    }

    /// The built-in called `name`, if there is one.
    pub(crate) fn builtin(&self, name: &str) -> Option<DefId> {
        self.scopes[0].get(name).copied()
    }

    pub(crate) fn push(&mut self) {
        self.scopes.push(HashMap::new());
    }

    pub(crate) fn pop(&mut self) {
        self.scopes.pop();
    }

    pub(crate) fn push_later(&mut self, names: Vec<String>) {
        self.later.push(names);
    }

    pub(crate) fn pop_later(&mut self) {
        self.later.pop();
    }

    /// Declares `ident` in the innermost scope. Empty names come from
    /// syntax errors and are skipped.
    pub(crate) fn define(&mut self, ident: &Ident, kind: DefKind) -> Option<DefId> {
        if ident.name.is_empty() || ident.name == "_" {
            return None;
        }
        let earlier = self.scopes.last().unwrap().get(&ident.name).copied();
        if let Some(e) = earlier {
            let name = &ident.name;
            if kind == DefKind::Fn && self.res.defs[e].kind == DefKind::Fn {
                // `fn area(r)` and `fn area(w, h)`: calls keep the first.
                self.error(ident.span, Code::NotKavach, format!(
                    "Kavach has no overloading: a second function can't be named `{name}`; give it another name, or give the first a default argument (spec 3.2) or a union parameter (2.6)"
                ));
            } else {
                let message = format!("`{name}` is already declared in this scope");
                self.error(ident.span, Code::Duplicate, message);
            }
        }
        if let Some((a, b)) = mixed_scripts(&ident.name) {
            self.res.warnings.push(Diagnostic {
                code: Code::Check,
                message: format!(
                    "`{}` mixes {a} and {b} letters; look-alike letters can hide mistakes or attacks",
                    ident.name
                ),
                span: ident.span,
            });
        }
        if let Some(names) = self.later.last_mut()
            && let Some(i) = names.iter().position(|n| *n == ident.name)
        {
            names.remove(i);
        }
        // A name that hides one of an outer scope (`let math = 5` after
        // `use std.math`): errors about it say so (spec 1.15).
        let outer =
            (self.scopes.iter().rev().skip(1)).find_map(|scope| scope.get(&ident.name).copied());
        let id = self.add_def(&ident.name, kind, Some(ident.span));
        if let (
            DefKind::Local { .. } | DefKind::Param | DefKind::GenericParam | DefKind::Import,
            Some(o),
        ) = (kind, outer)
        {
            self.res.hides.insert(id, o);
        }
        if earlier.is_some_and(|e| kind == DefKind::Fn && self.res.defs[e].kind == DefKind::Fn) {
            return Some(id);
        }
        self.scopes
            .last_mut()
            .unwrap()
            .insert(ident.name.clone(), id);
        Some(id)
    }

    /// Adds a name to the innermost scope without duplicate checks
    /// (built-in names inside special scopes).
    pub(crate) fn define_quiet(&mut self, name: &str, kind: DefKind) {
        let outer = self.lookup(name);
        let id = self.add_def(name, kind, None);
        if let Some(o) = outer {
            self.res.hides.insert(id, o);
        }
        self.scopes.last_mut().unwrap().insert(name.to_string(), id);
    }

    pub(crate) fn lookup(&self, name: &str) -> Option<DefId> {
        self.scopes.iter().rev().find_map(|s| s.get(name).copied())
    }

    /// Resolves a name used as a value.
    pub(crate) fn use_name(&mut self, ident: &Ident) {
        if ident.name.is_empty() || self.two_meanings(ident) {
            return;
        }
        // A file's own variant named like a built-in type (`List`,
        // `Error`) is what the file means by that name. In every other
        // file, the standard library's too, it is the built-in one.
        let variants = self.variants.get(&ident.name).map(Vec::as_slice);
        let here = self.res.module_at(ident.span.start);
        let own = variants.into_iter().flatten().any(|&v| {
            let at = self.res.defs[v].span;
            at.is_some_and(|s| self.res.module_at(s.start) == here)
        });
        if let Some(id) = self.lookup(&ident.name)
            && (self.res.defs[id].kind != DefKind::Builtin || !own)
        {
            self.res.uses.insert(ident.span.start, id);
            return;
        }
        match variants {
            Some([id]) => {
                self.res.uses.insert(ident.span.start, *id);
            }
            Some(ids) if !ids.is_empty() => {
                self.res.ambiguous.insert(ident.span.start, ids.to_vec());
            }
            _ => self.unknown(ident, "is not defined"),
        }
    }

    /// Resolves a name used as a type.
    pub(crate) fn use_type(&mut self, ident: &Ident) {
        if ident.name.is_empty() || self.copied(ident.span) {
            return;
        }
        match self.lookup(&ident.name) {
            Some(id) => {
                let kind = self.res.defs[id].kind;
                if matches!(
                    kind,
                    DefKind::Fn | DefKind::Local { .. } | DefKind::Param | DefKind::Field
                ) {
                    self.error(
                        ident.span,
                        Code::Check,
                        format!("`{}` is a value, not a type", ident.name),
                    );
                }
                self.res.uses.insert(ident.span.start, id);
            }
            None if self.bare_variant_type(ident) => {}
            None => self.unknown(ident, "is not a known type"),
        }
    }

    /// `ident` is not a name here: the message says `what`, and has `code`,
    /// unless the name is a habit from another language or is known later.
    pub(crate) fn unknown(&mut self, ident: &Ident, what: &str) {
        if self.ambiguous_std_type(ident) {
            return;
        }
        let name = &ident.name;
        // Another language's print: `println(x)`, `console.log(x)`.
        if matches!(name.as_str(), "println" | "printf" | "console" | "fmt") {
            return self.error(ident.span, Code::NotKavach, PRINT.to_string());
        }
        if matches!(
            name.as_str(),
            "null" | "nil" | "undefined" | "None" | "NULL"
        ) {
            return self.error(ident.span, Code::NotKavach, format!(
                "Kavach has no `{name}`: a value that may be missing has an optional type (`String?`), and the missing value is `none` (spec 2.7)"
            ));
        }
        if name == "Some" {
            return self.error(ident.span, Code::NotKavach, "Kavach has no `Some`: an optional's value is written as it is, `const n: Int? = 5`, and read with `if let x = n { … }` (spec 2.7)");
        }
        if matches!(name.as_str(), "Ok" | "Err") {
            return self.error(ident.span, Code::NotKavach, format!("Kavach has no `{name}`: a function that can fail, `-> Int ! Error`, gives its value as it is and fails with `fail`; its caller writes `catch` (spec 5)"));
        }
        if self.own_fields.contains(name) {
            return self.error(ident.span, Code::UnknownName, format!(
                "`{name}` is a field of this type: write `self.{name}`, in a method that takes `self` (spec 2.5)"
            ));
        }
        // Taken away from Kavach (spec 12.7, 13.6).
        if name == "Matrix" {
            let gone = "`Matrix` is gone: a matrix is a `Tensor<T, dims: 2>`, from `use std.tensor` (spec 2.17)";
            return self.error(ident.span, Code::NotKavach, gone);
        }
        let known_later = if self.later.iter().any(|names| names.contains(name)) {
            Some(format!(
                "`{name}` is used before its `let`: move the declaration above this line"
            ))
        } else if name == "_" {
            Some("`_` throws a value away, so it can't be read: give the value a name, such as `_t` (spec 1.4)".to_string())
        } else if self.top_lets.contains(name) {
            Some(format!(
                "`{name}` is a `let` of the program's top-level code, a variable of `main` that functions can't read: make it a `const`, or pass it as an argument (spec 1.13)"
            ))
        } else if self.top_parts.contains(name) {
            Some(format!(
                "`{name}` is taken apart by the program's top-level code, a variable of `main` that functions can't read: pass it as an argument (spec 1.13)"
            ))
        } else {
            self.rule_names
                .as_ref()
                .map(|can| format!("`{name}` {what}: {can}"))
                .or_else(|| {
                    self.missing_use(name)
                        .map(|line| format!("`{name}` {what}: {line}"))
                })
        };
        let message = match known_later {
            Some(message) => message,
            None => match self.suggest(name) {
                Some(s) => format!("`{name}` {what}; did you mean `{s}`?"),
                None => format!("`{name}` {what}"),
            },
        };
        self.error(ident.span, Code::UnknownName, message);
    }

    /// `Console.WriteLine(x)` or `System.out.println(x)`, where the
    /// program has no `Console` or `System` of its own: another language's
    /// print, refused (spec 1.10, 13.6). Whether it was one.
    pub(crate) fn other_print(&mut self, base: &Expr, name: &Ident) -> bool {
        let built_in = |r: &Self, id: &Ident| {
            r.lookup(&id.name)
                .is_none_or(|d| r.res.defs[d].span.is_none())
        };
        let found = match &base.kind {
            ExprKind::Name(id) if id.name == "Console" && built_in(self, id) => {
                matches!(name.name.as_str(), "WriteLine" | "Write")
            }
            ExprKind::Field {
                base: inner,
                name: out,
                ..
            } if out.name == "out" => {
                matches!(&inner.kind, ExprKind::Name(id) if id.name == "System" && built_in(self, id))
                    && matches!(name.name.as_str(), "println" | "print" | "printf")
            }
            _ => false,
        };
        if found {
            self.error(base.span, Code::NotKavach, PRINT.to_string());
        }
        found || self.known_field(base, name)
    }

    /// `len(xs)`, Python's way, for what Kavach writes as a method or a
    /// conversion: says how to write it. Whether it did.
    pub(crate) fn method_as_function(&mut self, callee: &Expr, args: &[Arg]) -> bool {
        if self.known_function(callee, args) {
            return true;
        }
        let ExprKind::Name(ident) = &callee.kind else {
            return false;
        };
        let name = ident.name.as_str();
        if args.is_empty() || self.lookup(name).is_some() || self.variants.contains_key(name) {
            return false;
        }
        let first = match &args[0].value.kind {
            ExprKind::Name(a) => a.name.clone(),
            _ => "x".to_string(),
        };
        let other = match args.get(1).map(|a| &a.value.kind) {
            Some(ExprKind::Name(a)) => a.name.clone(),
            _ => "y".to_string(),
        };
        let fix = match name {
            "len" | "length" | "size" => format!("`{first}.len()`"),
            "sorted" => format!("`{first}.sort()`, a sorted copy"),
            "reversed" => format!("`{first}[::-1]`, a reversed copy"),
            "append" if args.len() == 2 => format!("`{first}.push({other})`"),
            "abs" => format!("`{first}.abs()`"),
            "min" | "max" if args.len() == 2 => format!("`{first}.{name}({other})`"),
            "min" | "max" => format!("`{first}.{name}()`, which is `none` for an empty list"),
            "str" | "string" => return self.conversion(ident, "String", &first),
            "int" => return self.conversion(ident, "Int", &first),
            "float" => return self.conversion(ident, "Float", &first),
            _ => return false,
        };
        self.error(
            ident.span,
            Code::NotKavach,
            format!("Kavach has no `{name}` function: it is a method, so write {fix}"),
        );
        true
    }

    fn conversion(&mut self, ident: &Ident, ty: &str, first: &str) -> bool {
        let name = &ident.name;
        self.error(
            ident.span,
            Code::NotKavach,
            format!("Kavach has no `{name}` function: write `{ty}({first})` (spec 2.1)"),
        );
        true
    }

    /// The visible name closest to `name`, if it is close enough to be a
    /// typo.
    pub(crate) fn suggest(&self, name: &str) -> Option<String> {
        let candidates = self
            .scopes
            .iter()
            .flat_map(|s| s.keys())
            .chain(self.variants.keys());
        closest(name, candidates)
    }
}
