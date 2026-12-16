// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Expressions: each case is source and the tree it must produce.

mod common;
use common::check_all;

#[test]
fn precedence_follows_spec_1_8() {
    check_all(&[
        ("1 + 2 * 3", "(+ 1 (* 2 3))"),
        ("(1 + 2) * 3", "(* (+ 1 2) 3)"),
        ("not a and b", "(and (not a) b)"),
        ("a or b and c", "(or a (and b c))"),
        ("a == b and c < d", "(and (== a b) (< c d))"),
        ("b == a == c", "(chain b == a == c)"),
        ("0 <= i < n + 1 and ok", "(and (chain 0 <= i < (+ n 1)) ok)"),
        ("(a == b) == c", "(== (== a b) c)"),
        ("2 ** 3 ** 2", "(** 2 (** 3 2))"),
        (
            "123456789012345678901234567890",
            "123456789012345678901234567890",
        ),
        ("-2 ** 2", "(- (** 2 2))"),
        ("a * b ** 2", "(* a (** b 2))"),
        ("2 ** -n", "(** 2 (- n))"),
        ("x ?? 1 + 1", "(?? x (+ 1 1))"),
        ("0..n + 1", "(.. 0 (+ n 1))"),
        ("a | b ^ c & d", "(| a (^ b (& c d)))"),
        ("1 << 2 + 3", "(<< 1 (+ 2 3))"),
        ("-x * y", "(* (- x) y)"),
        // The minus belongs to a literal that a method follows.
        ("-7.abs()", "(call (. (- 7) abs))"),
        ("-x.abs()", "(- (call (. x abs)))"),
        ("a - b - c", "(- (- a b) c)"),
    ]);
}

#[test]
fn literals_and_collections() {
    check_all(&[
        ("[1, 2, 3]", "(list 1 2 3)"),
        ("[]", "(list )"),
        (
            "{\"asha\": 31, \"ravi\": 27}",
            "(map ((str \"asha\") 31) ((str \"ravi\") 27))",
        ),
        ("{:}", "(map )"),
        // A dict's type in type arguments (decision 0130).
        (
            "json.decode<{String: [Int]}>(text)",
            "(call (. json decode)<{String: [Int]}> text)",
        ),
        // A plain name is that text; a key in brackets is a value (0129).
        (
            "{name: 1, [key]: 2, 3: 4}",
            "(map ((str \"name\") 1) (key 2) (3 4))",
        ),
        ("(200, \"OK\")", "(tuple 200 (str \"OK\"))"),
        ("(x)", "x"),
        ("'क'\ntrue\nnone\nself\n2.5", "'क'\ntrue\nnone\nself\n2.5"),
    ]);
}

#[test]
fn strings_with_interpolation() {
    check_all(&[
        ("`Hi {user.name}!`", "(str \"Hi \" (. user name) \"!\")"),
        ("`{a + b}`", "(str (+ a b))"),
        // Text in quotes fills nothing in (decision 0131).
        ("\"Hi {user.name}!\"", "(str \"Hi {user.name}!\")"),
    ]);
}

#[test]
fn calls_fields_and_indexing() {
    check_all(&[
        (
            "greet(\"Asha\", greeting: \"Hi\")",
            "(call greet (str \"Asha\") greeting:(str \"Hi\"))",
        ),
        (
            "orders.filter(.status == Paid).sum(.amount)",
            "(call (. (call (. orders filter) (dot-fn (== (. it status) Paid))) sum) (dot-fn (. it amount)))",
        ),
        ("user?.name", "(?. user name)"),
        ("names[0]", "(index names 0)"),
        // Spec 2.19: `#k`, slices with each part optional, and commas.
        ("xs[#1]", "(index xs (from-end 1))"),
        ("xs[#n + 1]", "(index xs (from-end (+ n 1)))"),
        ("xs[1:3]", "(index xs (part 1 3 _))"),
        ("xs[::-1]", "(index xs (part _ _ (- 1)))"),
        ("xs[#2:]", "(index xs (part (from-end 2) _ _))"),
        ("xs[:#1]", "(index xs (part _ (from-end 1) _))"),
        ("xs[:]", "(index xs (part _ _ _))"),
        ("m[1, 2]", "(index m (dims 1 2))"),
        ("m[0:2, #1]", "(index m (dims (part 0 2 _) (from-end 1)))"),
        ("result.0.balance", "(. (. result 0) balance)"),
        (
            "ask<RefundDecision>(prompt)",
            "(call ask<RefundDecision> prompt)",
        ),
        // A type's function with its numbers (spec 2.2, 2.9).
        (
            "List<Float, len: n>.filled(0.0) + zeros<n: 4>()",
            "(+ (call (. List filled)<Float len:n> 0.0) (call zeros<n:4>))",
        ),
        (
            "json.decode<[Rates]>(body)",
            "(call (. json decode)<[Rates]> body)",
        ),
        ("a < b", "(< a b)"),
        (
            "Channel<Map<K, List<V>>>(capacity: 1)",
            "(call Channel<Map<K List<V>>> capacity:1)",
        ),
        (
            "asha with { age: asha.age + 1 }",
            "(with asha age:(+ (. asha age) 1))",
        ),
    ]);
}

#[test]
fn lambdas() {
    check_all(&[
        ("x => x * 2", "(fn (x) (* x 2))"),
        ("(a, b) => a + b", "(fn (a b) (+ a b))"),
        (
            "items.map(n => n + 1)",
            "(call (. items map) (fn (n) (+ n 1)))",
        ),
        ("f(x => {\n  a\n  b\n})", "(call f (fn (x) {a b}))"),
    ]);
}

#[test]
fn control_flow_expressions() {
    check_all(&[
        ("if a { 1 } else { 2 }", "(if a {1} {2})"),
        (
            "if a { 1 } else if b { 2 } else { 3 }",
            "(if a {1} (if b {2} {3}))",
        ),
        ("if let u = find(7) { u }", "(if-let u (call find 7) {u})"),
        (
            "match s {\n  Paid => 1\n  _ => 2\n}",
            "(match s (Paid => 1) (_ => 2))",
        ),
        ("{\n  const x = 21\n  x * 2\n}", "{(const x 21) (* x 2)}"),
        // `provide` is a word only before a name and `=` (spec 3.12).
        (
            "provide Theme = Theme(dark: true) { render() }",
            "(provide Theme (call Theme dark:true) {(call render)})",
        ),
        ("provide(1)", "(call provide 1)"),
        ("provide + 1", "(+ provide 1)"),
        // `select` is a word only before `{`, `after` only at an arm's
        // start (spec 9.10).
        (
            "select {
  Taken.Item(n) = a.take() => n
  b.put(f(x)) => 0,
  after 5.seconds => 1
  else => 2
}",
            "(select ((Taken.Item n) = (call (. a take)) => n) ((call (. b put) (call f x)) => 0) (after (. 5 seconds) => 1) (else => 2))",
        ),
        (
            "select {
  after = r.take() => after
  after.take() => 0
}",
            "(select (after = (call (. r take)) => after) ((call (. after take)) => 0))",
        ),
        ("select(1)", "(call select 1)"),
        ("select + 1", "(+ select 1)"),
    ]);
}

#[test]
fn errors_and_effects() {
    check_all(&[
        ("try load()", "(try (call load))"),
        (
            "try read(p) context \"loading\"",
            "(try (call read p) context (str \"loading\"))",
        ),
        ("parse(x) catch 0", "(catch (call parse x) 0)"),
        (
            "parse(x) catch e => {\n  0\n}",
            "(catch (call parse x) e => {0})",
        ),
        (
            "Int(t) catch _ => fail Bad(text: t)",
            "(catch (call Int t) _ => (fail (call Bad text:t)))",
        ),
        // The last `catch` handles `b`'s error (spec 5.3, decision 0307).
        (
            "a() catch b() catch 0",
            "(catch (call a) (catch (call b) 0))",
        ),
        (
            "a() catch e => b() catch f => c() catch 0",
            "(catch (call a) e => (catch (call b) f => (catch (call c) 0)))",
        ),
        (
            "a() ?? 1 catch b() + 1 catch 0",
            "(catch (?? (call a) 1) (catch (+ (call b) 1) 0))",
        ),
        (
            "try a() catch b() catch fail c",
            "(catch (try (call a)) (catch (call b) (fail c)))",
        ),
        (
            "(a() catch b()) catch 0",
            "(catch (catch (call a) (call b)) 0)",
        ),
        ("spawn fetch(id)", "(spawn (call fetch id))"),
        // How the task runs (spec 9.8): a word only before a name or a
        // block, so `spawn thread()` still calls `thread`.
        ("spawn thread fetch(id)", "(spawn thread (call fetch id))"),
        ("spawn cores fetch(id)", "(spawn cores (call fetch id))"),
        ("spawn thread()", "(spawn (call thread))"),
        ("spawn cores.run()", "(spawn (call (. cores run)))"),
        (
            "spawn process convert(f)",
            "(spawn process (call convert f))",
        ),
        ("spawn process()", "(spawn (call process))"),
        // A time limit (spec 9.6).
        (
            "spawn cores search(b) within 5.seconds",
            "(spawn cores (call search b) within (. 5 seconds))",
        ),
        ("arena { 1 }", "(arena {1})"),
    ]);
}

#[test]
fn var_is_a_method_name_after_a_dot() {
    check_all(&[
        ("t.var()", "(call (. t var))"),
        ("t.var(correction: 0)", "(call (. t var) correction:0)"),
    ]);
}

/// `x is T` (spec 2.15): a type check at the comparisons' level, so
/// `and` joins two; `is` stays a name elsewhere (1.6).
#[test]
fn is_checks_a_type() {
    check_all(&[
        ("x is String and ok", "(and (is x String) ok)"),
        ("shape is Shape.Circle", "(is shape Shape.Circle)"),
        ("is + 1", "(+ is 1)"),
        (
            "match x {
  s: String => 1
  _: Int => 2
}",
            "(match x (s:String => 1) (_:Int => 2))",
        ),
    ]);
}

/// `if` and `for` items in a list literal (spec 2.2): an item `if` with
/// no `else` gets `no-item`, and the last line of an item body is an
/// item again. A plain `if` with `else` keeps the plain list.
#[test]
fn if_and_for_items_in_a_list() {
    check_all(&[
        (
            "[a, if c { b }, for x in xs { f(x) }]",
            "(list-of a (if c {b} no-item) (items-for x xs {(call f x)}))",
        ),
        ("[if c { a } else { b }]", "(list (if c {a} {b}))"),
        (
            "[if let u = user { u } else if d { e }]",
            "(list-of (if-let u user {u} (if d {e} no-item)))",
        ),
        (
            "[for r in rows { for c in r { c } }]",
            "(list-of (items-for r rows {(items-for c r {c})}))",
        ),
        (
            "[for r in rows {\n  const n = r * 2\n  if n > 2 { n }\n}]",
            "(list-of (items-for r rows {(const n (* r 2)) (if (> n 2) {n} no-item)}))",
        ),
    ]);
}
