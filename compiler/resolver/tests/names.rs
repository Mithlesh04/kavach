// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Name resolution: what each name refers to, and the errors for bad names.

use kavach_resolver::{DefKind, resolve};

fn line_of(src: &str, offset: usize) -> usize {
    src[..offset].matches('\n').count() + 1
}

/// Resolver errors for `src` as "line: message". Fails on syntax errors.
fn errors(src: &str) -> Vec<String> {
    let parsed = kavach_parser::parse(src);
    assert!(
        parsed.errors.is_empty(),
        "syntax errors in {src:?}: {:?}",
        parsed.errors
    );
    resolve(&parsed.file)
        .errors
        .iter()
        .map(|e| format!("{}: {}", line_of(src, e.span.start as usize), e.message))
        .collect()
}

/// What the `nth` (1-based) occurrence of `name` in `src` refers to, as
/// "kind@line" of its declaration.
fn refers(src: &str, name: &str, nth: usize) -> String {
    let parsed = kavach_parser::parse(src);
    let res = resolve(&parsed.file);
    let offset = src.match_indices(name).nth(nth - 1).expect("occurrence").0;
    match res.def_at(offset as u32) {
        Some(def) => {
            let line = def.span.map_or("builtin".to_string(), |s| {
                line_of(src, s.start as usize).to_string()
            });
            format!("{:?}@{line}", def.kind)
        }
        None => "unresolved".to_string(),
    }
}

#[test]
fn names_refer_to_the_right_declaration() {
    let src = "fn main() {\n  const x = 1\n  if true {\n    const x = 2\n    print(x)\n  }\n  print(x)\n}";
    assert_eq!(refers(src, "x)", 1), "Local { mutable: false }@4");
    assert_eq!(refers(src, "x)", 2), "Local { mutable: false }@2");
    assert_eq!(refers(src, "print", 1), "Builtin@builtin");

    let src = "fn main() {\n  print(later(1))\n}\nfn later(n: Int) -> Int {\n  n\n}";
    assert_eq!(refers(src, "later", 1), "Fn@4");
    assert_eq!(refers(src, "n\n", 1), "Param@4");

    let src = "type Status = Pending | Paid\nfn f(s: Status) -> Int {\n  match s {\n    Paid => 1\n    _ => 0\n  }\n}";
    assert!(refers(src, "Paid =>", 1).starts_with("Variant"));
    assert_eq!(refers(src, "Status)", 1), "Type@1");

    let src = "fn half(n: Int) -> Int\n  ensure result * 2 <= n\n{\n  n / 2\n}";
    assert_eq!(refers(src, "result", 1), "Result@builtin");

    let src = "type Account {\n  balance: Int\n  invariant balance >= 0\n}";
    assert_eq!(refers(src, "balance >=", 1), "Field@builtin");
}

#[test]
fn agent_rules_see_the_method_parameters() {
    let src = "capability Payments {\n  fn refund(order_id: Int, amount: Int)\n}\nagent Bot {\n  can Payments.refund\n  limit Payments.refund {\n    sum(amount) <= 100 per day\n  }\n  approve Payments.refund when amount > 5 by \"finance\"\n}";
    assert!(errors(src).is_empty(), "{:?}", errors(src));
    assert_eq!(refers(src, "amount) <=", 1), "Param@builtin");
    assert_eq!(refers(src, "sum", 1), "Builtin@builtin");
}

#[test]
fn errors_explain_the_fix() {
    let cases: &[(&str, &[&str])] = &[
        (
            "fn main() {\n  const total = 1\n  print(totl)\n}",
            &["3: `totl` is not defined; did you mean `total`?"],
        ),
        (
            "fn main() {\n  print(count)\n  const count = 1\n}",
            &["2: `count` is used before its `let`: move the declaration above this line"],
        ),
        (
            "fn main() {\n  const a = 1\n  const a = 2\n}",
            &["3: `a` is already declared in this scope"],
        ),
        (
            "fn main() {\n  const n = 1\n  n = 2\n}",
            &["3: `n` is a `const`, so it can't change: declare it with `let`"],
        ),
        ("fn main() {\n  let n = 1\n  n += 2\n}", &[]),
        (
            "let total = 5\nfn show() {\n  print(total)\n}\nshow()",
            &[
                "3: `total` is a `let` of the program's top-level code, a variable of `main` that functions can't read: make it a `const`, or pass it as an argument (spec 1.13)",
            ],
        ),
        // A name a top-level `const` takes apart is a variable of `main` too.
        (
            "const (low, high) = (1, 9)\nfn width() -> Int {\n  high * 2\n}\nprint(width() + low)",
            &[
                "3: `high` is taken apart by the program's top-level code, a variable of `main` that functions can't read: pass it as an argument (spec 1.13)",
            ],
        ),
        // A value's name is never suggested for a type's, nor a type's
        // for a value's (spec 1.5): no "did you mean `Mul`?".
        ("fn main() {\n  print(sum)\n}", &["2: `sum` is not defined"]),
        // Two edits in a short name make another word: no "did you mean
        // `ask`?" for `last`.
        (
            "fn main() {\n  print(last)\n}",
            &["2: `last` is not defined"],
        ),
        (
            "fn main() {\n  const (_, b) = (1, 2)\n  print(_)\n  print(b)\n}",
            &[
                "3: `_` throws a value away, so it can't be read: give the value a name, such as `_t` (spec 1.4)",
            ],
        ),
        (
            "fn main() {\n  for x in [1, 2] {\n    x = x * 2\n  }\n}",
            &[
                "3: `x` is a name a `for` or `match` takes, so it can't change: work out the new value in a `let` of its own (spec 4.4)",
            ],
        ),
        (
            "fn f(size: Int) {\n  size = 2\n}",
            &["2: `size` is a parameter, so it can't change: copy it into a `let` first"],
        ),
        (
            "type U {\n  age: Int\n}\nfn main() {\n  const u = U(age: 1)\n  u.age = 2\n}",
            &["6: `u` is a `const`, so it can't change: declare it with `let`"],
        ),
        (
            "fn main() {\n  const orderCount = 1\n}",
            &["2: variables use snake_case: write `order_count`"],
        ),
        (
            "fn getTotal() {}",
            &["1: functions use snake_case: write `get_total`"],
        ),
        (
            "type order_status = Open | closed",
            &[
                "1: types use PascalCase: write `OrderStatus`",
                "1: variants use PascalCase: write `Closed`",
            ],
        ),
        (
            "fn f(x: Strng) {}",
            &["1: `Strng` is not a known type; did you mean `String`?"],
        ),
        (
            "fn f() {}\nfn f() {}",
            &[
                "2: Kavach has no overloading: a second function can't be named `f`; give it another name, or give the first a default argument (spec 3.2) or a union parameter (2.6)",
            ],
        ),
        (
            "fn f(s: Int) -> Int {\n  match s {\n    Missing => 1\n  }\n}",
            &["3: `Missing` is not a variant of any type"],
        ),
        (
            "type T = A | B\nfn f(t: T) -> Int {\n  match t {\n    T.C => 1\n    _ => 0\n  }\n}",
            &["4: `T` has no variant `C`"],
        ),
    ];
    let failures: Vec<String> = cases
        .iter()
        .filter_map(|(src, want)| {
            let got = errors(src);
            (got != *want).then(|| format!("source: {src:?}\n  want: {want:?}\n   got: {got:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}

#[test]
fn ambiguous_variants_are_left_to_the_type_checker() {
    let src =
        "type Door = Open | Closed\ntype Shop = Open | Shut\nfn main() {\n  const d = Open\n}";
    let parsed = kavach_parser::parse(src);
    let res = resolve(&parsed.file);
    assert!(res.errors.is_empty());
    let offset = src.rfind("Open").unwrap() as u32;
    assert_eq!(res.ambiguous[&offset].len(), 2);
}

#[test]
fn mixed_scripts_are_a_warning() {
    // The second letter is a Cyrillic `а` that looks like a Latin `a`.
    let src = "fn main() {\n  const pаy = 1\n  const नाम = 2\n  print(pаy + नाम)\n}";
    let parsed = kavach_parser::parse(src);
    let res = resolve(&parsed.file);
    assert!(res.errors.is_empty());
    assert_eq!(res.warnings.len(), 1, "{:?}", res.warnings);
    assert!(res.warnings[0].message.contains("Latin and Cyrillic"));
    assert!(matches!(
        res.defs.iter().find(|d| d.name == "नाम").map(|d| d.kind),
        Some(DefKind::Local { .. })
    ));
}

#[test]
fn unused_names_are_a_warning() {
    // `rest`, `never` and `i` are never read; `_kept` says so on purpose,
    // and `used`, `head` and `count` are used.
    let src = "fn main() {
  const used = 1
  const never = 2
  const [head, ...rest] = [1]
  const _kept = 3
  let count = 0
  count += 1
  for i in 0..2 {
    print(used + head)
  }
}";
    let parsed = kavach_parser::parse(src);
    let res = resolve(&parsed.file);
    assert!(res.errors.is_empty(), "{:?}", res.errors);
    let mut named: Vec<&str> = res
        .warnings
        .iter()
        .filter_map(|w| w.message.strip_prefix('`')?.split('`').next())
        .collect();
    named.sort_unstable();
    assert_eq!(named, ["i", "never", "rest"], "{:?}", res.warnings);
}

#[test]
fn a_type_meant_by_a_union_of_one_variant_is_no_unused_name() {
    // `P` is a union (spec 2.6), which its uses are told; `Other` is
    // named by nothing.
    let src = "type Point { x: Int }
type Other { x: Int }
type P = Point
fn main() {
  print(P(x: 3).x)
}";
    let parsed = kavach_parser::parse(src);
    let res = resolve(&parsed.file);
    let messages: Vec<&str> = res.warnings.iter().map(|w| w.message.as_str()).collect();
    assert_eq!(messages.len(), 1, "{messages:?}");
    assert!(
        messages[0].starts_with("`Other` is never used"),
        "{messages:?}"
    );
}

/// `parts` (module name, source) parsed together as one program, the
/// first the entry file, and resolved.
fn resolve_parts(parts: &[(&str, &str)]) -> (String, kavach_resolver::Resolution) {
    let (mut src, mut modules) = (String::new(), Vec::new());
    for (name, text) in parts {
        let start = src.len() as u32;
        src.push_str(text);
        modules.push(kavach_resolver::Module {
            name: name.to_string(),
            start,
            end: src.len() as u32,
            package: String::new(),
            library: name.starts_with("std."),
            root: false,
        });
    }
    let parsed = kavach_parser::parse(&src);
    assert!(parsed.errors.is_empty(), "{:?}", parsed.errors);
    let res = kavach_resolver::resolve_modules(&parsed.file, &modules);
    (src, res)
}

/// A type name two standard modules have is the one from the module the
/// program uses, not one a used module uses itself; with both used, the
/// name alone is an error naming both (spec 14.1).
#[test]
fn a_standard_type_name_is_the_used_modules() {
    let a = "pub type Thing {\n    pub s: String\n}\n";
    let b = "use std.a\n\npub type Thing {\n    pub n: Int\n}\n";
    let program = |uses: &str| format!("{uses}\n\nfn f(t: Thing) -> Int {{\n    0\n}}\n");
    let one = program("use std.b");
    let (src, res) = resolve_parts(&[("main", &one), ("std.a", a), ("std.b", b)]);
    let at = src.find("Thing)").expect("the parameter's type") as u32;
    let def = res.def_at(at).and_then(|d| d.span).expect("resolved");
    assert_eq!(res.modules[res.module_at(def.start)].name, "std.b");
    let both = program("use std.a\nuse std.b");
    let (_, res) = resolve_parts(&[("main", &both), ("std.a", a), ("std.b", b)]);
    let errors: Vec<&str> = res.errors.iter().map(|e| e.message.as_str()).collect();
    assert_eq!(
        errors,
        [
            "`Thing` is a type of `std.a` and `std.b`: write it through its module, as `a.Thing` or `b.Thing` (spec 14.1)"
        ]
    );
}

/// A type in a part of a module (`std.system.parts`), offered by the
/// module too, is named by the module a program uses (spec 14.1), never
/// by the part: the error names `std.c`, not `std.c.parts`.
#[test]
fn a_part_s_type_is_named_by_its_module() {
    let a = "pub type Thing {\n    pub s: String\n}\n";
    let c = "pub use std.c.parts.{Thing}\n\npub fn made() -> Int {\n    0\n}\n";
    let parts = "pub type Thing {\n    pub n: Int\n}\n";
    let program = |uses: &str| format!("{uses}\n\nfn f(t: Thing) -> Int {{\n    0\n}}\n");
    let run = |uses: &str| {
        let text = program(uses);
        let all = [
            ("main", text.as_str()),
            ("std.a", a),
            ("std.c", c),
            ("std.c.parts", parts),
        ];
        let (src, res) = resolve_parts(&all);
        let errors: Vec<String> = res.errors.iter().map(|e| e.message.clone()).collect();
        let at = src.find("Thing)").expect("the parameter's type") as u32;
        let def = res.def_at(at).and_then(|d| d.span);
        let module = def.map(|d| res.modules[res.module_at(d.start)].name.clone());
        (errors, module)
    };
    let (errors, module) = run("use std.c");
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(module.as_deref(), Some("std.c.parts"));
    let want = "`Thing` is a type of `std.a` and `std.c`: write it through its module, as `a.Thing` or `c.Thing` (spec 14.1)";
    assert_eq!(run("").0, [want]);
    assert_eq!(run("use std.a\nuse std.c").0, [want]);
}

/// A type named through a module that has no such type is an error, and
/// one the runtime provides or another part offers is not (spec 10.2).
#[test]
fn a_type_named_through_a_module_is_one_it_has() {
    let a = "pub type Thing {\n    pub n: Int\n}\n\npub type Kind = Big | Small\n\npub fn made() -> Int {\n    0\n}\n";
    let run = |ty: &str| {
        let text = format!("use std.a\n\nfn f(t: {ty}) -> Int {{\n    0\n}}\n");
        let (_, res) = resolve_parts(&[("main", text.as_str()), ("std.a", a)]);
        let errors: Vec<String> = res.errors.iter().map(|e| e.message.clone()).collect();
        errors.join("\n")
    };
    for (ty, want) in [
        ("a.Thing", ""),
        ("[a.Kind]", ""),
        ("a.Regex", ""),
        (
            "a.Thin",
            "module `std.a` has no type `Thin`; did you mean `Thing`?",
        ),
        ("{String: a.Order}", "module `std.a` has no type `Order`"),
        ("a.made", "`made` is a value, not a type"),
        ("a.Kind.Bg", "`a.Kind` has no variant `Bg`"),
        (
            "a.Kind.Big",
            "`a.Kind.Big` is a variant, not a type: write `a.Kind only Big` (spec 2.24)",
        ),
    ] {
        assert_eq!(run(ty), want, "{ty}");
    }
}
