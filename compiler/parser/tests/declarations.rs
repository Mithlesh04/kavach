// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Statements and declarations: source and the tree it must produce.

mod common;
use common::{check_all, tree};

#[test]
fn statements() {
    check_all(&[
        (
            "const x = 1\nlet y: Int = 2\ny += x",
            "(const x 1)\n(let y:Int 2)\n(+= y x)",
        ),
        (
            "const (code, message) = pair",
            "(const (tuple code message) pair)",
        ),
        ("const _ = add(1, 2)", "(const _ (call add 1 2))"),
        (
            "const [a, b = 0, _, ...rest] = xs",
            "(const (list a b=0 _ ...rest) xs)",
        ),
        // A dict pattern is written with braces (spec 1.12): with a
        // literal key it is a dict's; with names only, a record's or a
        // dict's, as the value's type says.
        (
            "const {\"asha\": a, host: server, port = 8080} = m",
            "(const (list (str \"asha\"):a host:server port:port=8080) m)",
        ),
        ("const {host: h} = m", "(const (record host:h) m)"),
        (
            "let { name, age: years, city = \"?\" } = user",
            "(let (record name:name age:years city:city=(str \"?\")) user)",
        ),
        ("user.age = 32", "(= (. user age) 32)"),
        (
            "for (i, n) in names.enumerate() {\n  print(n)\n}",
            "(for (tuple i n) (call (. names enumerate)) {(call print n)})",
        ),
        ("while n < 3 {\n  n += 1\n}", "(while (< n 3) {(+= n 1)})"),
        // Where a loop runs (spec 4.9): a label, then `on`.
        (
            "on cores for i in 0..n {\n  out[i] = i\n}",
            "(on cores) (for i (.. 0 n) {(= (index out i) i)})",
        ),
        (
            "rows: on threads(8) for p in paths {\n  out[0] = p\n}",
            "rows:(on threads 8) (for p paths {(= (index out 0) p)})",
        ),
        (
            "assert total(list) == 100",
            "(assert (== (call total list) 100))",
        ),
    ]);
}

#[test]
fn patterns() {
    check_all(&[(
        "match x {\n  0 => a\n  1..=9 => b\n  (0, y) => c\n  Circle(radius) => d\n  Rect(width: w, height: _) if w > 10 => e\n  Shape.Point => f\n  none => g\n  ok(v) => h\n  err(NotANumber(text)) => i\n  -1 => j\n}",
        "(match x (0 => a) ((..= 1 9) => b) ((tuple 0 y) => c) ((Circle radius) => d) ((Rect width:w height:_) if (> w 10) => e) (Shape.Point => f) (none => g) ((ok v) => h) ((err (NotANumber text)) => i) ((- 1) => j))",
    )]);
}

#[test]
fn functions_and_signatures() {
    check_all(&[
        (
            "fn add(a: Int, b: Int) -> Int {\n  a + b\n}",
            "(fn add (a:Int b:Int) -> Int {(+ a b)})",
        ),
        (
            "fn greet(name: String, greeting: String = \"Hello\") {}",
            "(fn greet (name:String greeting:String=(str \"Hello\")) {})",
        ),
        (
            "fn first<T>(items: [T]) -> T? {}",
            "(fn first <T> (items:[T]) -> T? {})",
        ),
        // Numbers in types (spec 2.9): types positional, numbers named.
        (
            "fn dot<n: Int, k: Int = 2>(a: [Float]<len: n>, b: List<Float, max: 16>) -> {String: Int}<max: 100> {}",
            "(fn dot <n:Int k:Int=2> (a:[Float]<len:n> b:List<Float max:16>) -> {String: Int}<max:100> {})",
        ),
        (
            "fn key(g: Grid<Float, width: 4, height: 3>, b: Bytes<len: 32>, r: Ring<Float, max: 100>?) {}",
            "(fn key (g:Grid<Float width:4 height:3> b:Bytes<len:32> r:Ring<Float max:100>?) {})",
        ),
        (
            "fn bad(a: Grid<Float, 2, 3>) {}",
            "(fn bad (a:Grid<Float (unnamed 2) (unnamed 3)>) {})",
        ),
        (
            "pub fn withdraw(a: Account, amount: Decimal) -> Account ! BankError uses Payments\n    require amount > 0\n    ensure result.balance == a.balance - amount\n    example withdraw(acct, 10) fails Low(needed: 5)\n{\n}",
            "(pub fn withdraw (a:Account amount:Decimal) -> Account ! BankError uses Payments (require (> amount 0)) (ensure (== (. result balance) (- (. a balance) amount))) (example (call withdraw acct 10) fails (call Low needed:5)) {})",
        ),
        (
            "fn transfer(a: Int)   // name\n    -> (Int, Int)\n{\n}",
            "(fn transfer (a:Int) -> (Int Int) {})",
        ),
        (
            "fn op() -> fn(Int, Int) -> Int {}",
            "(fn op () -> fn(Int Int) -> Int {})",
        ),
        (
            "fn route<P, R, E>(f: fn(P) -> R ! E uses Db, n: Int) -> R ! E {}",
            "(fn route <P R E> (f:fn(P) -> R ! E uses (Db) n:Int) -> R ! E {})",
        ),
        (
            "fn run(f: fn() ! Oops uses (Net, Fs.read)) {}",
            "(fn run (f:fn() ! Oops uses (Net Fs.read)) {})",
        ),
        (
            "fn main() ! Error {\n  print(1)\n}",
            "(fn main () ! Error {(call print 1)})",
        ),
        // `hook` is a keyword only before `fn` (spec 3.11).
        (
            "pub hook fn use_count(start: Int) -> Int {\n  start\n}",
            "(pub hook fn use_count (start:Int) -> Int {start})",
        ),
        ("const hook = 1", "(const hook 1)"),
    ]);
}

#[test]
fn types() {
    check_all(&[
        (
            "type Status = Pending | Paid | Refunded",
            "(type Status = Pending Paid Refunded)",
        ),
        // Variants that carry values (spec 2.6).
        (
            "type Code = Ok = 200 | Low = -1",
            "(type Code = Ok=200 Low=-1)",
        ),
        (
            "type Region = UsEast = \"US East (N. Virginia)\" | Inch = `\"` | Plain = \"\"",
            "(type Region = UsEast=\"US East (N. Virginia)\" Inch=\"\"\" Plain=\"\")",
        ),
        (
            "type Shape = Circle(radius: Float) | Rect(w: Float, h: Float)",
            "(type Shape = (Circle radius:Float) (Rect w:Float h:Float))",
        ),
        // A variant's field may be `secret` (spec 2.11).
        (
            "type Payment = Cash | Card(holder: String, secret number: String)",
            "(type Payment = Cash (Card holder:String secret number:String))",
        ),
        (
            "type Account {\n  owner: String\n  balance: Decimal = 0\n  secret pin: String\n\n  invariant balance >= 0\n\n  fn empty(self) -> Bool { self.balance == 0 }\n}",
            "(type Account {owner:String balance:Decimal=0 secret pin:String (invariant (>= balance 0)) (fn empty (self) -> Bool {(== (. self balance) 0)})})",
        ),
        // One type in parentheses is that type; a `,` makes a tuple
        // (spec 2.7).
        (
            "type Button {\n  on_press: (fn() -> Int)?\n  late: fn() -> Int?\n  one: (Int,)\n  same: (Int)\n}",
            "(type Button {on_press:(fn() -> Int)? late:fn() -> Int? one:(Int) same:Int})",
        ),
        (
            "type Pair<A, B> {\n  left: A\n  right: B\n}",
            "(type Pair {left:A right:B})",
        ),
        (
            "type FakePayments: Payments {\n  fn refund(self) {}\n}",
            "(type FakePayments : Payments {(fn refund (self) {})})",
        ),
        (
            "interface Describe {\n  fn describe(self) -> String\n}",
            "(interface Describe (fn describe (self) -> String))",
        ),
        (
            "extend String {\n  fn shout(self) -> String { self }\n}",
            "(extend String (fn shout (self) -> String {self}))",
        ),
    ]);
}

#[test]
fn modules_and_tests() {
    check_all(&[
        ("use orders", "(use orders)"),
        (
            "use billing.invoice.{Invoice, create}",
            "(use billing.invoice {Invoice create})",
        ),
        (
            "use std.collections.Set as HashSet",
            "(use std.collections.Set as HashSet)",
        ),
        (
            "test \"adds\" {\n  assert 1 + 1 == 2\n}",
            "(test (str \"adds\") {(assert (== (+ 1 1) 2))})",
        ),
        (
            "test \"refund\" approvals: [yes, no] {\n}",
            "(test (str \"refund\") (approvals yes no) {})",
        ),
        (
            "test \"refund\" with pay.Payments.refund = (o, a) => a, shop.Payments = Till() {\n}",
            "(test (str \"refund\") (with pay.Payments.refund shop.Payments) {})",
        ),
    ]);
}

#[test]
fn capabilities_and_agents() {
    check_all(&[
        (
            "capability Email {\n  fn send(to: String) ! EmailError\n}",
            "(capability Email (fn send (to:String) ! EmailError))",
        ),
        (
            "agent Bot {\n  can Ai, Payments.refund\n  limit Payments.refund {\n    amount <= 10_000\n    sum(amount) <= 50_000 per day\n  }\n  approve Payments.refund when amount > 5_000 by \"finance\"\n  on request(order: Order) ! Error {\n    print(order)\n  }\n}",
            "(agent Bot (can Ai Payments.refund) (limit Payments.refund (<= amount 10000) ((<= (call sum amount) 50000) per day)) (approve Payments.refund (> amount 5000) (str \"finance\")) (on request (order:Order) ! Error {(call print order)}))",
        ),
        // A request's deadline (decision 0072).
        (
            "agent Bot {\n  approve Payments.refund when amount > 5_000 by \"finance\" within 2.days\n}",
            "(agent Bot (approve Payments.refund (> amount 5000) (str \"finance\") (within (. 2 days))))",
        ),
    ]);
}

/// A line that starts with `|` goes on with a union, and a `|` may come
/// before its first variant (spec 2.6).
#[test]
fn unions_over_lines() {
    let one = tree("type E = A | B(n: Int) | C\nconst x = 1");
    for src in [
        "type E = A\n  | B(n: Int)\n  | C\nconst x = 1",
        "type E =\n  | A\n  | B(\n    n: Int,\n  )\n\n  // why\n  | C\nconst x = 1",
        "type E =\n  /// one\n  | A // a\n  /// two\n  /// more\n  | B(n: Int) |\n  /// three\n  C\n\nconst x = 1",
    ] {
        assert_eq!(tree(src), one, "{src}");
    }
    // Types make an inline union, and the next declaration keeps its docs.
    let src = "type Item =\n  | [Int]\n  | String\n/// Adds.\nfn add() {\n}";
    assert_eq!(tree("type Item = [Int] | String\nfn add() {\n}"), tree(src));
    assert_eq!(kavach_parser::parse(src).file.items[1].docs, ["Adds."]);
}

/// `can` with a block of rules (spec 8.3) is the `can`, `limit` and
/// `approve` it stands for.
#[test]
fn a_permissions_rules_go_in_its_can() {
    check_all(&[
        (
            "agent Bot {\n  can Payments.refund {\n    amount <= 10\n    approve when amount > 5 by \"finance\"\n    sum(amount) <= 50 per day\n    approve when amount > 8 by \"director\" within 2.days\n  }\n}",
            "(agent Bot (can Payments.refund) (limit Payments.refund (<= amount 10) ((<= (call sum amount) 50) per day)) (approve Payments.refund (> amount 5) (str \"finance\")) (approve Payments.refund (> amount 8) (str \"director\") (within (. 2 days))))",
        ),
        (
            "agent Bot {\n  can Ai { count <= 10 per day }\n  can Email.send, Fs.read\n  can Web.get {\n  }\n}",
            "(agent Bot (can Ai) (limit Ai ((<= count 10) per day)) (can Email.send Fs.read) (can Web.get))",
        ),
        // `approve` is a parameter's name too.
        (
            "agent Bot {\n  can Desk.close {\n    approve or count <= 5\n  }\n}",
            "(agent Bot (can Desk.close) (limit Desk.close (or approve (<= count 5))))",
        ),
    ]);
}

/// `pub(out)` (spec 10.1): offered to other packages, and `pub` too.
#[test]
fn pub_out_marks_what_a_library_offers() {
    let parsed = kavach_parser::parse("pub(out) fn a() {\n}\npub fn b() {\n}\nfn c() {\n}\n");
    assert!(parsed.errors.is_empty(), "{:?}", parsed.errors);
    let marks: Vec<(bool, bool)> = (parsed.file.items.iter())
        .map(|i| (i.is_pub, i.is_out))
        .collect();
    assert_eq!(marks, [(true, true), (true, false), (false, false)]);
}

/// `pub(read)` before a field (spec 10.1): read by other modules too.
#[test]
fn pub_read_marks_a_field_others_only_read() {
    let parsed =
        kavach_parser::parse("type A {\n    pub(read) n: Int\n    pub m: Int\n    k: Int\n}\n");
    assert!(parsed.errors.is_empty(), "{:?}", parsed.errors);
    let kavach_ast::ItemKind::Type(t) = &parsed.file.items[0].kind else {
        panic!("a type");
    };
    let kavach_ast::TypeBody::Record(r) = &t.body else {
        panic!("a record");
    };
    let marks: Vec<(bool, bool)> = r.fields.iter().map(|f| (f.is_pub, f.is_read)).collect();
    assert_eq!(marks, [(true, true), (true, false), (false, false)]);
}

/// A tag with `param`, `schema` or `schema?`, and a tagged template whose
/// `{…}` are its parameters (spec 10.15).
#[test]
fn tags_and_tagged_templates() {
    check_all(&[
        (
            "literal sql: Query check check_sql param pg_param language \"sql\"",
            "(literal sql Query check check_sql param pg_param language \"sql\")",
        ),
        (
            "literal sql: Query check check_sql schema \"db/schema.sql\" language \"sql\"",
            "(literal sql Query check check_sql schema \"db/schema.sql\" language \"sql\")",
        ),
        (
            "literal sql: Query check check_sql schema? \"db/schema.sql\"",
            "(literal sql Query check check_sql schema? \"db/schema.sql\")",
        ),
        (
            "literal sql: Query check c param p\nconst q = sql`a = {x} and b = {y}`",
            "(literal sql Query check c param p)\n(const q (tagged sql (str \"a = \" x \" and b = \" y)))",
        ),
        // Under a tag without `param`, braces are text.
        (
            "literal css: Style check c\nconst s = css`a {x}`",
            "(literal css Style check c)\n(const s (tagged css (str \"a {x}\")))",
        ),
    ]);
}

/// Inline unions (spec 2.6): `|` between types, `none` among them, a
/// `type` line whose members only types can be, and arms `s: String`.
#[test]
fn inline_unions() {
    check_all(&[
        (
            "const a: [String | Int] = xs",
            "(const a:[(union String Int)] xs)",
        ),
        (
            "const b: String | Int | none = none",
            "(const b:(union String Int none) none)",
        ),
        (
            "type Item = String | [Int]",
            "(type Item = (union String [Int]))",
        ),
        (
            "type Status = Pending | Paid",
            "(type Status = Pending Paid)",
        ),
    ]);
}

/// Types made from other types (spec 2.24): every name up to the end, one
/// name where a `,` ends the type, and all of them in parentheses.
#[test]
fn made_types() {
    check_all(&[
        (
            "type P = User without password, token",
            "(type P = (User without password token))",
        ),
        (
            "fn f(u: User only id, n: Int) {}",
            "(fn f (u:(User only id) n:Int) {})",
        ),
        (
            "fn f(u: (User without a, b)) {}",
            "(fn f (u:(User without a b)) {})",
        ),
        ("const without = only", "(const without only)"),
    ]);
}
