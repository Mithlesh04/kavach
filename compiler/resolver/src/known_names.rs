// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Names everyone knows from JavaScript and Python that Kavach writes
//! another way (spec 13.6): `input()`, `parseInt(s)`, `Math.round(x)`,
//! `process.env`. Each is a `not-kavach` error that shows what to write,
//! with the program's own names. A program's own function or variable of
//! that name is the program's.

use crate::resolver::Resolver;
use kavach_ast::{Arg, Code, Expr, ExprKind, Ident, StrPart};

/// The functions of `std.math` that `Math` and Python have by the same
/// name.
const MATH: [&str; 11] = [
    "round", "floor", "ceil", "sqrt", "trunc", "sin", "cos", "tan", "exp", "cbrt", "hypot",
];

impl Resolver {
    /// A call of a name Kavach doesn't have: says what to write. Whether
    /// it did.
    pub(crate) fn known_function(&mut self, callee: &Expr, args: &[Arg]) -> bool {
        let (shown, fix) = match &callee.kind {
            ExprKind::Name(id) if self.unclaimed(id) => (id.name.clone(), function(&id.name, args)),
            ExprKind::Field { base, name, .. } => match &base.kind {
                ExprKind::Name(id) if self.unclaimed(id) => (
                    format!("{}.{}", id.name, name.name),
                    method(&id.name, &name.name, args),
                ),
                _ => return false,
            },
            _ => return false,
        };
        let Some(fix) = fix else { return false };
        let message = format!("Kavach has no `{shown}`: write {fix}");
        self.error(callee.span, Code::NotKavach, message);
        true
    }

    /// `process.env`, `this.name` and the like, not called. Whether it
    /// was one.
    pub(crate) fn known_field(&mut self, base: &Expr, name: &Ident) -> bool {
        let ExprKind::Name(id) = &base.kind else {
            return false;
        };
        if !self.unclaimed(id) {
            return false;
        }
        let fix = match (id.name.as_str(), name.name.as_str()) {
            ("this", field) => format!("`self.{field}`, in a method that takes `self` (spec 2.5)"),
            ("process", "env") | ("os", "environ") => "`env(\"PORT\")`, with the variable's name. It is a secret and may not be set: `reveal(env(\"PORT\") catch \"3000\")` gives its text (spec 10.13)".to_string(),
            ("process" | "sys", "argv") => {
                "`cli.args()`, with `use std.cli` (spec 14.6)".to_string()
            }
            ("Math", "PI") => "`math.pi`, with `use std.math` (spec 14.5)".to_string(),
            ("Math", "E") => "`math.e`, with `use std.math` (spec 14.5)".to_string(),
            _ => return false,
        };
        let message = format!("Kavach has no `{}.{}`: write {fix}", id.name, name.name);
        self.error(base.span, Code::NotKavach, message);
        true
    }

    /// Whether nothing here is named `id`, or only what JavaScript has
    /// under that name too: std.time's `Date`, `Json`'s `Object` and
    /// `Array`, and the interface `Number`.
    fn unclaimed(&self, id: &Ident) -> bool {
        let shared = matches!(id.name.as_str(), "Date" | "Object" | "Array" | "Number");
        let kavachs = |d: usize| {
            shared
                && self.res.defs[d].span.is_none_or(|s| {
                    (self.res.modules[self.res.module_at(s.start)].name).starts_with("std.")
                })
        };
        self.lookup(&id.name).is_none_or(kavachs)
            && !(self.later.iter().flatten()).any(|n| *n == id.name)
            && (self.variants.get(&id.name)).is_none_or(|ids| ids.iter().all(|d| kavachs(*d)))
    }
}

/// `e` as a message shows it, when it is a name, a field or a plain
/// literal.
fn shown(e: &Expr) -> Option<String> {
    Some(match &e.kind {
        ExprKind::Name(id) => id.name.clone(),
        ExprKind::SelfValue => "self".to_string(),
        ExprKind::Int(n) => n.to_string(),
        ExprKind::Float(text) => text.clone(),
        ExprKind::Str(parts) => match parts.as_slice() {
            [StrPart::Text(t)] if !t.contains(['"', '\\', '\n', '{', '}']) => format!("\"{t}\""),
            _ => return None,
        },
        ExprKind::Field {
            base,
            name,
            optional: false,
        } => format!("{}.{}", shown(base)?, name.name),
        _ => return None,
    })
}

/// Argument `i` as a message shows it, or `other`.
fn arg(args: &[Arg], i: usize, other: &str) -> String {
    (args.get(i).and_then(|a| shown(&a.value))).unwrap_or_else(|| other.to_string())
}

/// What to write for the call `name(args)` (spec 13.6).
fn function(name: &str, args: &[Arg]) -> Option<String> {
    let (x, list) = (arg(args, 0, "x"), arg(args, 0, "xs"));
    Some(match (name, args.len()) {
        ("input" | "prompt" | "read_line" | "readline" | "readLine" | "gets" | "scanf", _) => "`io.read_line()`, with `use std.io`: the next line typed, or `none` at the end of the input (spec 14.6)".to_string(),
        ("parseInt", 1..) => format!("`Int({x}) catch 0`, as text may hold no number (spec 2.1)"),
        ("parseFloat", 1) => format!("`Float({x}) catch 0.0`, as text may hold no number (spec 2.1)"),
        ("Number", 1) => format!("`Int({x}) catch 0`, or `Float({x}) catch 0.0`, as text may hold no number (spec 2.1)"),
        ("range", 1) => format!("`0..{}`, as in `for i in 0..{0}` (spec 4.4)", arg(args, 0, "n")),
        ("range", 2..) => {
            let (from, to) = (arg(args, 0, "a"), arg(args, 1, "b"));
            format!("`{from}..{to}`, as in `for i in {from}..{to}` (spec 4.4)")
        }
        ("sum", 1) => format!("`{list}.sum(x => x)` (spec 14.2)"),
        ("enumerate", 1) => format!("`for (i, x) in {list}.enumerate()` (spec 2.2)"),
        ("zip", 2) => format!(
            "`collections.zip({list}, {})`, with `use std.collections` (spec 14.9)",
            arg(args, 1, "ys")
        ),
        // Python's `map(f, xs)`.
        ("map" | "filter", 2) => format!(
            "`{}.{name}({})` (spec 14.2)",
            arg(args, 1, "xs"),
            arg(args, 0, "x => …")
        ),
        ("any" | "all", 1) => format!("`{list}.{name}(x => x)` (spec 14.2)"),
        ("isinstance", 2) => format!("`{x} is {}` (spec 2.15)", arg(args, 1, "T")),
        ("typeof" | "gettype" | "getType", 1) => {
            format!("`{x} is Int` to ask which type a union holds: any other value's type is known when the program is checked (spec 2.15)")
        }
        ("ord", 1) => "`Int('a')`, the number of a `Char` (spec 2.1)".to_string(),
        ("chr", 1) => format!("`Char({x})` (spec 2.1)"),
        ("isNaN", 1) => format!("`{x}.is_nan()` (spec 14.2)"),
        ("pow", 2) => format!("`{x} ** {}` (spec 1.8)", arg(args, 1, "y")),
        (math, 1..) if MATH.contains(&math) => math_call(math, args),
        ("random", 0) => "`random.float()`, with `use std.random` (spec 14.15)".to_string(),
        ("sleep", 1) => match args[0].value.kind {
            ExprKind::Int(n) => format!("`time.sleep({n}.seconds)`, or `{n}.ms` for milliseconds, with `use std.time` (spec 14.4)"),
            _ => "`time.sleep(500.ms)`, or `2.seconds`, with `use std.time` (spec 14.4)".to_string(),
        },
        ("setTimeout", _) => {
            let ms = arg(args, 1, "100");
            format!("`time.sleep({ms}.ms)`, and after it what to do then, with `use std.time`. `try time.after({ms}.ms, f).wait()` does the same in a task (spec 14.4)")
        }
        ("setInterval", _) => format!(
            "`for _ in time.every({}.ms) {{ … }}`, with `use std.time` (spec 14.4)",
            arg(args, 1, "100")
        ),
        ("fetch", 1..) => {
            let url = arg(args, 0, "url");
            format!("`try http.get({url})`, or `try http.get_json<T>({url})` for JSON read as a `T`, with `use std.http` (spec 14.11)")
        }
        ("open", 1..) => {
            let path = arg(args, 0, "path");
            format!("`try fs.read_text({path})`, or `try fs.write_text({path}, text)`, with `use std.fs` (spec 14.3)")
        }
        ("exit" | "quit", _) => format!(
            "`cli.exit({})`, with `use std.cli` (spec 14.6)",
            arg(args, 0, "0")
        ),
        ("channel" | "make_channel" | "mpsc_channel", _) => {
            "`const (sender, receiver) = Channel<Int>(capacity: 8)`, with the type it carries (spec 9.4)".to_string()
        }
        ("Mutex" | "RwLock" | "Lock" | "Arc" | "Atomic" | "AtomicInt", _) => format!(
            "`Shared({})`: every task sees one value, and `s.update(x => …)` changes it whole (spec 6.2)",
            arg(args, 0, "0")
        ),
        ("parallel_map" | "pmap", 2) => format!(
            "`{list}.parallel_map({})` (spec 9.3)",
            arg(args, 1, "f")
        ),
        ("Thread", _) => "`spawn work()`, which gives a task: `task.wait()` waits for it (spec 9.1)".to_string(),
        ("assert_eq" | "assertEqual" | "assertEquals" | "assert_equal", 2..) => {
            format!("`assert {x} == {}` (spec 11.8)", arg(args, 1, "y"))
        }
        ("HashMap" | "Map" | "OrderedDict" | "BTreeMap" | "TreeMap" | "Dictionary" | "dict" | "defaultdict", _) => {
            "a dict, as in `let d: {String: Int} = {:}` (spec 2.2)".to_string()
        }
        ("HashSet" | "TreeSet" | "BTreeSet" | "set", _) => "`Set.of(1, 2)` (spec 2.2)".to_string(),
        ("Vec" | "ArrayList" | "Array" | "LinkedList" | "Stack" | "Queue" | "deque" | "Deque" | "list", _) => {
            "a list, as in `let xs: [Int] = []`: `xs.push(x)` adds at the end, `xs.pop()` takes the last item and `xs.remove(0)` the first (spec 2.2)".to_string()
        }
        ("expect", 1) => format!("`assert {x} == …` (spec 11.8)"),
        ("alert", 1) => format!("`print({x})` (spec 1.10)"),
        _ => return None,
    })
}

/// What to write for the call `base.name(args)` (spec 13.6).
fn method(base: &str, name: &str, args: &[Arg]) -> Option<String> {
    let (x, list) = (arg(args, 0, "x"), arg(args, 0, "xs"));
    Some(match (base, name, args.len()) {
        ("Math", "max" | "min", 2) => format!("`{x}.{name}({})` (spec 14.2)", arg(args, 1, "y")),
        ("Math", "max" | "min", _) => format!("`xs.{name}()`, which is `none` for an empty list (spec 14.2)"),
        ("Math", "abs", 1) => format!("`{x}.abs()` (spec 14.2)"),
        ("Math", "random", _) => return function("random", args),
        ("Math", "pow", 2) => return function("pow", args),
        ("Math", math, 1..) if MATH.contains(&math) => math_call(math, args),
        ("JSON", "parse", 1) => format!("`try json.parse({})`, or `try json.decode<T>({0})` for a `T`, with `use std.json` (spec 2.12)", arg(args, 0, "text")),
        ("JSON", "stringify", 1..) => format!("`json.stringify({x})`, with `use std.json` (spec 2.12)"),
        ("Object", "keys" | "values", 1) => format!("`{}.{name}()` (spec 14.2)", arg(args, 0, "d")),
        ("Object", "entries", 1) => format!("`for (k, v) in {}` (spec 4.4)", arg(args, 0, "d")),
        ("Promise", "all" | "allSettled", _) => "`xs.parallel_map(x => load(x))`, which runs the function on every item at once and waits for them all (spec 9.3)".to_string(),
        ("Date", "now", 0) => "`time.now_ms()`, with `use std.time` (spec 14.4)".to_string(),
        ("Number", "parseInt" | "parseFloat", 1) => return function(name, args),
        ("process" | "sys", "exit", _) => return function("exit", args),
        ("os", "getenv", 1..) => format!(
            "`env({})`, which fails when it isn't set (spec 10.13)",
            arg(args, 0, "\"PORT\"")
        ),
        ("thread" | "threading" | "Thread" | "asyncio" | "tokio", "spawn" | "Thread" | "start" | "create_task", _) => {
            "`spawn work()`, which gives a task: `task.wait()` waits for it (spec 9.1)".to_string()
        }
        ("asyncio", "sleep", _) => return function("sleep", args),
        ("asyncio", "gather", _) => return method("Promise", "all", args),
        ("Array", "from", 1) => format!("`{list}.to_list()` (spec 14.2)"),
        _ => return None,
    })
}

/// `math.round(x, 2)`, with the call's own arguments.
fn math_call(name: &str, args: &[Arg]) -> String {
    let args: Vec<String> = (0..args.len()).map(|i| arg(args, i, "x")).collect();
    format!(
        "`math.{name}({})`, with `use std.math` (spec 14.5)",
        args.join(", ")
    )
}
