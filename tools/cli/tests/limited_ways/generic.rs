// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The ways of `limited_ways.rs` for whole numbers only: generic code that
//! does the arithmetic, and what a `Decimal` with places can't do yet.

use super::ways::{Way, way};

pub const GENERIC: &[Way] = &[
    way(
        "generic",
        "fn g$i<T: Number>(x: T, y: T) -> T { x $o y }",
        "g$i(a, b)",
    ),
    way(
        "generic, an operator's bound",
        "fn g$i<T: $B>(x: T, y: T) -> T { x $o y }",
        "g$i(a, b)",
    ),
    way(
        "generic, its type written",
        "fn g$i<T: Number>(x: T, y: T) -> T { x $o y }",
        "g$i<$N>(a, b)",
    ),
    way(
        "generic in a name",
        "fn g$i<T: Number>(x: T, y: T) -> T { x $o y }",
        "{ const f: fn($N, $N) -> $N = g$i\n f(a, b) }",
    ),
    way(
        "generic in a field",
        "fn g$i<T: Number>(x: T, y: T) -> T { x $o y }\ntype F$i { f: fn($N, $N) -> $N }",
        "{ const h = F$i(f: g$i)\n const f = h.f\n f(a, b) }",
    ),
    way(
        "generic in a list",
        "fn g$i<T: Number>(x: T, y: T) -> T { x $o y }",
        "{ const fs: [fn($N, $N) -> $N] = [g$i]\n fs[0](a, b) }",
    ),
    way(
        "generic given to generic",
        "fn g$i<T: Number>(x: T, y: T) -> T { x $o y }\nfn app$i<T>(f: fn(T, T) -> T, x: T, y: T) -> T { f(x, y) }",
        "app$i(g$i, a, b)",
    ),
    way(
        "generic called by generic",
        "fn g$i<T: Number>(x: T, y: T) -> T { x $o y }\nfn h$i<T: Number>(x: T, y: T) -> T { g$i(x, y) }",
        "h$i(a, b)",
    ),
    way(
        "generic, an optional",
        "fn g$i<T: Number>(x: T?, y: T) -> T { (x ?? y) $o y }",
        "g$i(a, b)",
    ),
    way(
        "generic, a list",
        "fn g$i<T: Number>(xs: [T], y: T) -> T { xs[0] $o y }",
        "g$i([a], b)",
    ),
    way(
        "generic, a dict",
        "fn g$i<T: Number>(m: {String: T}, y: T) -> T { (m[\"k\"] ?? y) $o y }",
        "g$i({\"k\": a}, b)",
    ),
    way(
        "generic, a tuple",
        "fn g$i<T: Number>(t: (T, T)) -> T { t.0 $o t.1 }",
        "g$i((a, b))",
    ),
    way(
        "generic, a lambda's type",
        "fn g$i<T: Number>(f: fn(Int) -> T, y: T) -> T { f(1) $o y }",
        "g$i(n => a, b)",
    ),
    way(
        "generic, its own lambda",
        "fn g$i<T: Number>(xs: [T], y: T) -> T { xs.map(x => x $o y)[0] }",
        "g$i([a], b)",
    ),
    way(
        "generic, a lambda given back",
        "fn g$i<T: Number>(x: T) -> fn(T) -> T { y => x $o y }",
        "g$i(a)(b)",
    ),
    way(
        "generic, inout",
        "fn g$i<T: Number>(inout x: T, y: T) { x $o= y }",
        "{ let x = a\n g$i(x, b)\n x }",
    ),
    way(
        "generic, a task",
        "fn g$i<T: Number>(x: T, y: T) -> T {\n const t = spawn { x $o y }\n t.wait() catch e => panic(`{e}`)\n}",
        "g$i(a, b)",
    ),
    way(
        "generic, a list changed",
        "fn g$i<T: Number>(x: T, y: T) -> T {\n let xs = [x]\n xs[0] $o= y\n xs[0]\n}",
        "g$i(a, b)",
    ),
    way(
        "generic, a dict changed",
        "fn g$i<T: Number>(x: T, y: T) -> T {\n let m = {\"k\": x}\n m[\"k\"] $o= y\n m[\"k\"] ?? x\n}",
        "g$i(a, b)",
    ),
    way(
        "generic, a group",
        "fn g$i<T: Number>(xs: [T], y: T) -> T { xs.group_by(x => 1).map_values(g => g.sum(x => x $o y))[1] ?? y }",
        "g$i([a], b)",
    ),
    way(
        "a generic type",
        "type B$i<T: Number> { n: T\n fn go(self, y: T) -> T { self.n $o y } }",
        "B$i(n: a).go(b)",
    ),
    way(
        "a generic type's field",
        "type B$i<T: Number> { n: T }",
        "B$i(n: a).n $o b",
    ),
    way(
        "a generic type's field, dot",
        "type B$i<T: Number> { n: T }",
        "[B$i(n: a)].map(.n $o b)[0]",
    ),
    way(
        "a generic type, its own dot",
        "type B$i<T: Number> { n: T }\nfn g$i<T: Number>(xs: [B$i<T>], y: T) -> T { xs.map(.n $o y)[0] }",
        "g$i([B$i(n: a)], b)",
    ),
    way(
        "a generic type's method called by another",
        "type B$i<T: Number> { n: T\n fn go(self, y: T) -> T { self.n $o y }\n fn on(self, y: T) -> T { self.go(y) } }",
        "B$i(n: a).on(b)",
    ),
    way(
        "a type's generic method",
        "type P$i { k: Int\n fn go<T: Number>(self, x: T, y: T) -> T { x $o y } }",
        "P$i(k: 1).go(a, b)",
    ),
    way(
        "a generic type's where",
        "type B$i<T> { n: T\n fn go(self, y: T) -> T where T: Number { self.n $o y } }",
        "B$i(n: a).go(b)",
    ),
    way(
        "a generic type extended",
        "type B$i<T: Number> { n: T }\nextend<T: Number> B$i<T> { fn go(self, y: T) -> T { self.n $o y } }",
        "B$i(n: a).go(b)",
    ),
    way(
        "a generic type made by itself",
        "type B$i<T: Number> { n: T\n fn make(x: T, y: T) -> B$i<T> { B$i(n: x $o y) } }",
        "B$i.make(a, b).n",
    ),
    way(
        "a generic union",
        "type U$i<T: Number> = One(n: T) | Two\nfn g$i<T: Number>(u: U$i<T>, y: T) -> T { match u { U$i.One(n) => n $o y\n U$i.Two => y } }",
        "g$i(U$i.One(n: a), b)",
    ),
    way(
        "a generic type's own operator",
        "type V$i<T: Number>: Add { n: T\n fn add(self, other: V$i<T>) -> V$i<T> { V$i(n: self.n $o other.n) } }",
        "(V$i(n: a) + V$i(n: b)).n",
    ),
    way(
        "a generic type through an interface",
        IFACE,
        "via$i(B$i(n: a, k: b))",
    ),
    way(
        "a list of interfaces",
        IFACE,
        "{ const xs: [I$i] = [B$i(n: a, k: b)]\n num$i(xs[0].go()) }",
    ),
    way(
        "an interface in a field",
        IFACE,
        "{ const h = H$i(x: B$i(n: a, k: b))\n num$i(h.x.go()) }",
    ),
    way("an interface's bound", IFACE, "bound$i(B$i(n: a, k: b))"),
    way(
        "an interface in a dict",
        IFACE,
        "{ const m: {String: I$i} = {\"k\": B$i(n: a, k: b)}\n num$i(m[\"k\"]?.go() ?? \"0\") }",
    ),
    way("an interface given back", IFACE, "num$i(back$i(a, b).go())"),
    way(
        "an interface with a type argument",
        "interface J$i<T> { fn go(self, y: T) -> T }\ntype B$i<T: Number>: J$i<T> { n: T\n fn go(self, y: T) -> T { self.n $o y } }\nfn via$i(x: J$i<$N>, y: $N) -> $N { x.go(y) }",
        "via$i(B$i(n: a), b)",
    ),
    way(
        "an interface in generic code",
        "interface J$i<T> { fn go(self, y: T) -> T }\ntype B$i<T: Number>: J$i<T> { n: T\n fn go(self, y: T) -> T { self.n $o y } }\nfn via$i<T>(x: J$i<T>, y: T) -> T { x.go(y) }",
        "via$i(B$i(n: a), b)",
    ),
    way(
        "a method added to every list",
        "extend<T> [T] { fn go$i(self, f: fn(T) -> T) -> T { f(self[0]) } }",
        "[a].go$i(x => x $o b)",
    ),
    way(
        "an interface from an if",
        "interface I$i { fn go(self) -> Int }\ntype B$i<T: Number>: I$i { n: T\n k: T\n fn go(self) -> Int { Int(self.n $o self.k) } }\ntype C$i: I$i { z: Int\n fn go(self) -> Int { self.z } }",
        "{ const x: I$i = if a == a { B$i(n: a, k: b) } else { C$i(z: 1) }\n $N(x.go()) }",
    ),
    way(
        "an interface from a match",
        "interface I$i { fn go(self) -> Int }\ntype B$i<T: Number>: I$i { n: T\n k: T\n fn go(self) -> Int { Int(self.n $o self.k) } }\nfn mk$i(a: $N, b: $N) -> I$i { match a { _ => B$i(n: a, k: b) } }",
        "$N(mk$i(a, b).go())",
    ),
    way(
        "an interface from a lambda",
        "interface I$i { fn go(self) -> Int }\ntype B$i<T: Number>: I$i { n: T\n k: T\n fn go(self) -> Int { Int(self.n $o self.k) } }\nfn th$i(f: fn(Int) -> I$i) -> Int { f(1).go() }",
        "$N(th$i(x => B$i(n: a, k: b)))",
    ),
    way(
        "an optional interface",
        "interface I$i { fn go(self) -> Int }\ntype B$i<T: Number>: I$i { n: T\n k: T\n fn go(self) -> Int { Int(self.n $o self.k) } }",
        "{ const x: I$i? = B$i(n: a, k: b)\n $N(x?.go() ?? 0) }",
    ),
    way(
        "an interface assigned",
        "interface I$i { fn go(self) -> Int }\ntype B$i<T: Number>: I$i { n: T\n k: T\n fn go(self) -> Int { Int(self.n $o self.k) } }",
        "{ const v = B$i(n: a, k: b)\n let x: I$i = v\n x = v\n $N(x.go()) }",
    ),
    way(
        "an interface pushed",
        "interface I$i { fn go(self) -> Int }\ntype B$i<T: Number>: I$i { n: T\n k: T\n fn go(self) -> Int { Int(self.n $o self.k) } }",
        "{ let xs: [I$i] = []\n xs.push(B$i(n: a, k: b))\n $N(xs[0].go()) }",
    ),
    way(
        "an interface made in generic code",
        "interface I$i { fn go(self) -> Int }\ntype B$i<T: Number>: I$i { n: T\n k: T\n fn go(self) -> Int { Int(self.n $o self.k) } }\nfn wr$i<T: Number>(x: T, y: T) -> I$i { B$i(n: x, k: y) }",
        "$N(wr$i(a, b).go())",
    ),
    way(
        "an interface in Shared",
        "interface I$i { fn go(self) -> Int }\ntype B$i<T: Number>: I$i { n: T\n k: T\n fn go(self) -> Int { Int(self.n $o self.k) } }",
        "{ const s: Shared<I$i> = Shared(B$i(n: a, k: b))\n $N(s.get().go()) }",
    ),
    way(
        "an interface given to a task",
        "interface I$i { fn go(self) -> Int }\ntype B$i<T: Number>: I$i { n: T\n k: T\n fn go(self) -> Int { Int(self.n $o self.k) } }\nfn via$i(x: I$i) -> Int { x.go() }",
        "{ const v = B$i(n: a, k: b)\n const t = spawn via$i(v)\n $N(t.wait() catch e => panic(`{e}`)) }",
    ),
    way(
        "an interface in a union",
        "interface I$i { fn go(self) -> Int }\ntype B$i<T: Number>: I$i { n: T\n k: T\n fn go(self) -> Int { Int(self.n $o self.k) } }\ntype W$i = One(x: I$i) | Two",
        "{ const w = if a == a { W$i.One(x: B$i(n: a, k: b)) } else { W$i.Two }\n match w { W$i.One(x) => $N(x.go()), W$i.Two => a } }",
    ),
    way(
        "an interface in a tuple",
        "interface I$i { fn go(self) -> Int }\ntype B$i<T: Number>: I$i { n: T\n k: T\n fn go(self) -> Int { Int(self.n $o self.k) } }",
        "{ const t: (I$i, Int) = (B$i(n: a, k: b), 1)\n $N(t.0.go()) }",
    ),
    way(
        "a generic compare",
        "type B$i<T: Number>: Comparable { n: T\n k: T\n fn compare(self, other: B$i<T>) -> Int { Int(self.n $o self.k) } }",
        "{ const x = B$i(n: a, k: b)\n if x < x { b } else { $N(x.compare(x)) } }",
    ),
    way(
        "a generic type in another",
        "type B$i<T: Number> { n: T\n fn go(self, y: T) -> T { self.n $o y } }\ntype A$i<T: Number> { b: B$i<T>\n fn go(self, y: T) -> T { self.b.go(y) } }",
        "A$i(b: B$i(n: a)).go(b)",
    ),
    way(
        "self in a lambda",
        "type B$i<T: Number> { n: T\n fn go(self, xs: [T]) -> T { xs.map(x => self.n $o x)[0] } }",
        "B$i(n: a).go([b])",
    ),
    way(
        "a lambda given to generic code",
        "fn ap$i<T: Number>(x: T, y: T, f: fn(T, T) -> T) -> T { f(x, y) }",
        "ap$i(a, b, (x, y) => x $o y)",
    ),
    way(
        "generic, Shared",
        "fn g$i<T: Number>(s: Shared<T>, y: T) -> T { s.update(x => x $o y) }",
        "g$i(Shared(a), b)",
    ),
    way(
        "generic, a channel",
        "fn g$i<T: Number>(x: T, y: T) -> T { const (send, receive) = Channel<T>(capacity: 1)\n send.put(x)\n (receive.try_take() ?? y) $o y }",
        "g$i(a, b)",
    ),
    way(
        "generic, parallel_map",
        "fn g$i<T: Number>(xs: [T], y: T) -> T { xs.parallel_map(x => x $o y)[0] }",
        "g$i([a], b)",
    ),
    way(
        "a generic union extended",
        "type U$i<T: Number> = One(n: T) | Two\nextend<T: Number> U$i<T> { fn go(self, y: T) -> T { match self { U$i.One(n) => n $o y, U$i.Two => y } } }",
        "U$i.One(n: a).go(b)",
    ),
    way(
        "an operator in generic code",
        "type V$i<T: Number>: Mul<T> { n: T\n fn mul(self, other: T) -> V$i<T> { V$i(n: self.n $o other) } }\nfn g$i<T: Number>(v: V$i<T>, y: T) -> T { (v * y).n }",
        "g$i(V$i(n: a), b)",
    ),
    way(
        "a distinct type",
        "type D$i = distinct $N",
        "D$i(a).value $o b",
    ),
    way("an arena", "", "{ let x = b\n arena { x = a $o b }\n x }"),
    way(
        "a generic type printed",
        "type B$i<T: Number>: Display { n: T\n k: T\n fn display(self) -> String { `{self.n $o self.k}` } }",
        "{ const s = `{B$i(n: a, k: b)}`\n $N(s) catch _ => a }",
    ),
    way(
        "a generic type sorted",
        "type B$i<T: Number>: Comparable { n: T\n k: T\n fn compare(self, other: B$i<T>) -> Int { const v = self.n $o other.k\n if v == v { 0 } else { 1 } } }",
        "{ const x = B$i(n: a, k: b)\n const s = [x, x].sort()\n const sum = BigInt(s[0].n) $o BigInt(s[1].k)\n $N(sum) catch _ => a }",
    ),
];

/// For `+`: generic code that adds up a list of `a` and `b`.
pub const GENERIC_SUMS: &[Way] = &[
    way(
        "generic, a sum",
        "fn g$i<T: Number>(xs: [T]) -> T { xs.sum(x => x) }",
        "g$i([a, b])",
    ),
    way(
        "generic, a group's sum",
        "fn g$i<T: Number>(xs: [T]) -> T { xs.group_by(x => 1).map_values(g => g.sum(x => x))[1] ?? xs[0] }",
        "g$i([a, b])",
    ),
    way(
        "a table's sum",
        "type L$i { n: $N }",
        "$C(table.of([L$i(n: a), L$i(n: b)]).sum(.n))",
    ),
    way(
        "a table's group's sum",
        "type L$i { k: Int\n n: $N }",
        "$C(table.of([L$i(k: 1, n: a), L$i(k: 1, n: b)]).group_by(.k).map_values(g => g.sum(.n))[1] ?? 0)",
    ),
];

/// A generic type behind an interface that doesn't show its numbers.
const IFACE: &str = "interface I$i { fn go(self) -> String }
type B$i<T: Number>: I$i { n: T\n k: T\n fn go(self) -> String { String(self.n $o self.k) } }
type H$i { x: I$i }
fn num$i(s: String) -> $N { $N(s) catch _ => 0 }
fn via$i(x: I$i) -> $N { num$i(x.go()) }
fn bound$i<X: I$i>(x: X) -> $N { num$i(x.go()) }
fn back$i(a: $N, b: $N) -> I$i { B$i(n: a, k: b) }";
