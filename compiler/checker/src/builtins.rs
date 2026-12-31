// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Prelude functions (spec 10.2); the methods of built-in types are in
//! `builtin_methods.rs`.

use crate::checker::Checker;
use crate::ty::{Prim, Ty};
use kavach_ast::{Arg, Code, Span, TypeExpr};

pub(crate) struct MethodSig {
    pub(crate) params: Vec<Ty>,
    pub(crate) ret: Ty,
    /// Parameters after `params` that have a default, given by name.
    pub(crate) named: Vec<(&'static str, Ty)>,
}

/// The capability each impure prelude function needs (spec 8.1).
const IMPURE: &[(&str, &str)] = &[
    ("print", "Console"),
    ("ask", "Ai"),
    ("env", "Env"),
    ("random_bits", "Random"),
    ("random_ints", "Random"),
];

impl Checker<'_> {
    pub(crate) fn builtin_call(
        &mut self,
        name: &str,
        generics: &[TypeExpr],
        args: &[Arg],
        span: Span,
        expected: Option<&Ty>,
    ) -> Ty {
        if let Some((_, cap)) = IMPURE.iter().find(|(f, _)| *f == name) {
            self.note_cap(cap, span);
        }
        if let (true, Some((_, cap))) = (self.in_contract, IMPURE.iter().find(|(f, _)| *f == name))
        {
            self.error(span, Code::Contract, format!("a contract can't call `{name}`: it uses {cap}, and contracts must be pure (spec 7.5)"));
        }
        if let Some(t) = self.sized_call(name, generics, args, span, expected) {
            return t;
        }
        if let Some(t) = self.int_type_call(name, generics, args, span) {
            return t;
        }
        if let Some(t) = self.decimal_type_call(name, generics, args, span) {
            return t;
        }
        if let Some(t) = self.string_type_call(name, generics, args, span) {
            return t;
        }
        let string = Ty::Prim(Prim::String);
        let one = |c: &mut Self, ty: Option<Ty>| -> Ty {
            if args.len() != 1 {
                c.error(
                    span,
                    Code::Arguments,
                    format!("`{name}` takes one argument"),
                );
            }
            match (args.first(), ty) {
                (Some(a), Some(t)) => c.check_expect(&a.value, &t),
                (Some(a), None) => c.value(&a.value, None),
                (None, _) => Ty::Error,
            }
        };
        match name {
            // `sum(amount)` in a `limit` rule: a total of the same type.
            "sum" => one(self, None),
            "print" | "debug" => self.print_args(name, args),
            "panic" => {
                one(self, Some(string.clone()));
                if let Some(a) = args.first() {
                    self.check_secret(&a.value, name);
                }
                Ty::Never
            }
            "ask" => self.ask_type(generics, args, span, false),
            // Its value is a secret (spec 10.13): keys come this way.
            "env" => {
                self.secret.insert((span.start, span.end));
                one(self, Some(string.clone()));
                Ty::Result(Box::new(string), Box::new(self.error_ty()))
            }
            "reveal" => one(self, None),
            // Files read when the program is compiled (spec 10.16).
            "embed" | "embed_text" | "embed_dir" => self.embed_call(name, args, span),
            // A hook's id (spec 3.11); `hooks.rs` checks where.
            "site_id" => {
                if !args.is_empty() {
                    self.error(
                        span,
                        Code::Arguments,
                        "`site_id()` takes no arguments (spec 3.11)",
                    );
                }
                Ty::Prim(Prim::Int)
            }
            // `const s: Shared<Node?> = Shared(node)`: the wanted type's.
            "Shared" => {
                let want = match expected.map(|t| self.inf.shallow(t)) {
                    // `Shared<Int?>(none)`.
                    _ if !generics.is_empty() => Some(self.written_type(generics, 0)),
                    Some(Ty::Builtin("Shared", args)) => args.first().cloned(),
                    _ => None,
                };
                let t = match (one(self, want.clone()), args) {
                    // `Shared(Bytes([]))` may hold others: nobody wrote
                    // its length as a type.
                    (Ty::Sized(base, ..), [a]) if crate::lambdas::written_bytes(&a.value) => *base,
                    (t, _) => t,
                };
                Ty::Builtin("Shared", vec![want.unwrap_or(t)])
            }
            // `Channel<T>(capacity: n)`: its two ends (spec 9.4).
            "Channel" => {
                let t = match generics.first() {
                    Some(g) => self.lower(g, None),
                    None => {
                        self.error(
                            span,
                            Code::Check,
                            "write the type of the values: `Channel<T>(capacity: n)`",
                        );
                        Ty::Error
                    }
                };
                let named = |a: &Arg, name: &str| a.name.as_ref().is_some_and(|n| n.name == name);
                let capacity = args.iter().find(|a| named(a, "capacity"));
                // `one_sender: true` (spec 9.4): one task puts.
                let sender = args.iter().find(|a| named(a, "one_sender"));
                if let Some(b) = sender {
                    self.check_expect(&b.value, &Ty::Prim(Prim::Bool));
                }
                match capacity {
                    Some(a) if args.len() == 1 + usize::from(sender.is_some()) => {
                        self.check_expect(&a.value, &Ty::Prim(Prim::Int));
                        // Written, or a `const` set to one (spec 9.4).
                        if let Some(n) = self.const_num(&a.value).filter(|n| *n < 1) {
                            self.error(
                                a.value.span,
                                Code::Literal,
                                format!(
                                    "a channel's capacity must be at least 1, not {n} (spec 9.4)"
                                ),
                            );
                        }
                    }
                    _ => self.error(
                        span,
                        Code::Arguments,
                        "a channel takes its capacity, and may take `one_sender`: `Channel<T>(capacity: n)`",
                    ),
                }
                Ty::Tuple(vec![
                    Ty::Builtin("Sender", vec![t.clone()]),
                    Ty::Builtin("Receiver", vec![t]),
                ])
            }
            // An owner of tasks, with none yet (spec 9.2, decision 0320).
            "Tasks" => {
                if !args.is_empty() || !generics.is_empty() {
                    self.error(
                        span,
                        Code::Arguments,
                        "`Tasks()` takes nothing: write `Tasks()`",
                    );
                }
                Ty::Builtin("Tasks", Vec::new())
            }
            "alloc" => {
                self.need_unsafe("`alloc`", span);
                one(self, Some(Ty::Prim(Prim::Int)));
                match expected.map(|t| self.inf.shallow(t)) {
                    Some(t @ Ty::Builtin("Ptr", _)) if generics.is_empty() => t,
                    _ => Ty::Builtin("Ptr", vec![self.written_type(generics, 0)]),
                }
            }
            "free" => {
                self.need_unsafe("`free`", span);
                let to = self.fresh();
                one(self, Some(Ty::Builtin("Ptr", vec![to])));
                Ty::Unit
            }
            // `std.log`'s way out (spec 14.12): a level, a line, and the
            // event (its type and module choose its lowest level), written
            // as `kavach.toml` says. Programs log typed events instead.
            "log_write" => {
                self.note_loud();
                let module = &self.res.modules[self.res.module_at(span.start)].name;
                if !module.starts_with("std.") {
                    self.error(
                        span,
                        Code::WrongPlace, "`log_write` is for `std.log`: log an event with `log.info(event)` (spec 14.12)",
                    );
                }
                let int = Ty::Prim(Prim::Int);
                match args {
                    [level, line, event] => {
                        self.check_expect(&level.value, &int);
                        self.check_expect(&line.value, &string);
                        self.value(&event.value, None);
                    }
                    _ => self.error(
                        span,
                        Code::Arguments,
                        "`log_write` takes a level, a line and the event",
                    ),
                }
                Ty::Unit
            }
            // `std.test`'s source of `Gen` choices (spec 14.7): a number
            // from 0 to `span`, from the test run's seeded generator.
            "test_random" => {
                let module = &self.res.modules[self.res.module_at(span.start)].name;
                if !module.starts_with("std.") {
                    self.error(
                        span,
                        Code::WrongPlace,
                        "`test_random` is for `std.test`: make values from a `Gen` (spec 14.7)",
                    );
                }
                let int = Ty::Prim(Prim::Int);
                match args {
                    [n] => {
                        self.check_expect(&n.value, &int);
                    }
                    _ => self.error(
                        span,
                        Code::Arguments,
                        "`test_random` takes the largest number it may give",
                    ),
                }
                int
            }
            // `std.random`'s source of 64 random bits (spec 14.15).
            "random_bits" => {
                let module = &self.res.modules[self.res.module_at(span.start)].name;
                if !module.starts_with("std.") {
                    self.error(
                        span,
                        Code::WrongPlace, "`random_bits` is for `std.random`: use `random.int(from, until)` and the others (spec 14.15)",
                    );
                }
                if !args.is_empty() {
                    self.error(span, Code::Arguments, "`random_bits` takes no arguments");
                }
                Ty::Prim(Prim::Int)
            }
            // `tensor.random_int`'s numbers, many at once (spec 14.33).
            "random_ints" => {
                let module = &self.res.modules[self.res.module_at(span.start)].name;
                if !module.starts_with("std.") {
                    self.error(
                        span,
                        Code::WrongPlace, "`random_ints` is for `std.tensor`: use `tensor.random_int(shape, from, until)` (spec 14.33)",
                    );
                }
                let int = Ty::Prim(Prim::Int);
                match args {
                    [n, from, until] => {
                        for a in [n, from, until] {
                            self.check_expect(&a.value, &int);
                        }
                    }
                    _ => self.error(
                        span,
                        Code::Arguments,
                        "`random_ints` takes how many, `from` and `until`",
                    ),
                }
                Ty::List(Box::new(int))
            }
            // `std.tensor`'s memory, asked for at once (spec 5.10): an
            // empty list with room for `n` items, or a `MemoryError`.
            "room_for" => {
                let module = &self.res.modules[self.res.module_at(span.start)].name;
                if !module.starts_with("std.") {
                    self.error(
                        span,
                        Code::WrongPlace, "`room_for` is for `std.tensor`: make a tensor with `tensor.zeros(shape)` and the others (spec 14.33)",
                    );
                }
                match args {
                    [n] => {
                        self.check_expect(&n.value, &Ty::Prim(Prim::Int));
                    }
                    _ => self.error(span, Code::Arguments, "`room_for` takes how many items"),
                }
                let item = match expected.map(|t| self.inf.resolve(t)) {
                    Some(Ty::List(item)) => *item,
                    _ => self.inf.fresh(crate::infer::VarKind::Any),
                };
                let error = Ty::Builtin("MemoryError", Vec::new());
                Ty::Result(Box::new(Ty::List(Box::new(item))), Box::new(error))
            }
            // `try Tensor<T, dims: 2>(t)`'s error, which `std.tensor` makes.
            "SizeError"
                if self.res.modules[self.res.module_at(span.start)]
                    .name
                    .starts_with("std.") =>
            {
                one(self, Some(Ty::Prim(Prim::String)));
                Ty::Builtin("SizeError", Vec::new())
            }
            // `Bytes([104, 105])`: bytes from a list of `UInt8` (spec 2.13).
            "Bytes" => {
                one(self, Some(Ty::List(Box::new(Ty::Prim(Prim::UInt8)))));
                self.bytes_of_literal(args)
            }
            // `TextBuilder()`, `TextBuilder(text)` (spec 2.18).
            "TextBuilder" => {
                if !args.is_empty() {
                    let found = one(self, None);
                    let found = self.inf.resolve(&found);
                    let string = Ty::Prim(Prim::String);
                    if !crate::text_views::is_text(&found)
                        && !self.fits(&found, &string, crate::fits::Flow::Value(&args[0].value))
                    {
                        self.mismatch(&args[0].value, &string, &found);
                    }
                }
                Ty::Builtin("TextBuilder", Vec::new())
            }
            // `Error("disk full")`: an error that is only a message (spec 5.5).
            "Error" => {
                one(self, Some(Ty::Prim(Prim::String)));
                self.error_ty()
            }
            _ => match Prim::from_name(name) {
                // `Float(n)`, `Int(text)`: conversions (spec 2.1).
                Some(p) => self.convert(p, args, span),
                None => {
                    for a in args {
                        self.value(&a.value, None);
                    }
                    let how = match name {
                        "Set" => {
                            ": make a set with `Set.of(1, 2, 3)`, or `Set.capacity(n)` and `add`"
                        }
                        "Dict" => ": make a dict with `{\"a\": 1}`, or `Dict.capacity(n)`",
                        _ => "",
                    };
                    self.error(
                        span,
                        Code::TypeMismatch,
                        format!("`{name}` can't be called like a function{how} (spec 2.2)"),
                    );
                    Ty::Error
                }
            },
        }
    }

    pub(crate) fn error_ty(&self) -> Ty {
        Ty::Builtin("Error", Vec::new())
    }

    /// `print(a, b, …, sep: s, end: e)` and `debug(…)` (spec 1.10): any
    /// number of values, then `sep:` and `end:`, both `String`s, by name.
    /// No secret goes into any of them (spec 8.7).
    fn print_args(&mut self, name: &str, args: &[Arg]) -> Ty {
        let mut given: Vec<&str> = Vec::new();
        for a in args {
            // Native code leaves `debug`'s arguments out (spec 1.10).
            if name == "debug" {
                self.open_debug_arg(a.value.span);
            }
            match &a.name {
                // A value after `sep:` is the parser's error already.
                None => {
                    let t = self.value(&a.value, None);
                    let t = self.some_value(&a.value, t, "use");
                    self.stream_misuse(&a.value, &t, "print");
                }
                Some(n) if n.name == "sep" || n.name == "end" => {
                    if given.contains(&n.name.as_str()) {
                        self.error(
                            n.span,
                            Code::Duplicate,
                            format!("`{}` is given twice", n.name),
                        );
                    }
                    given.push(&n.name);
                    self.check_expect(&a.value, &Ty::Prim(Prim::String));
                }
                Some(n) => {
                    self.error(
                        n.span,
                        Code::Arguments, format!(
                            "`{name}` has no parameter `{}`: it takes values, then `sep:` and `end:` (spec 1.10)",
                            n.name
                        ),
                    );
                    self.value(&a.value, None);
                }
            }
            if name == "debug" {
                self.close_debug_arg();
            }
            self.check_secret(&a.value, name);
        }
        Ty::Unit
    }
}
