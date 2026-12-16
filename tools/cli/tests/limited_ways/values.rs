// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The ways of `limited_ways.rs` for every limited type.

use super::ways::{Way, way};

pub const VALUES: &[Way] = &[
    way("plain", "", "a $o b"),
    way("method", "", "a.$m(b)"),
    way("dot", "type L$i { n: $N }", "[L$i(n: a)].map(.n $o b)[0]"),
    way(
        "dot method",
        "type L$i { n: $N }",
        "[L$i(n: a)].map(.n.$m(b))[0]",
    ),
    way(
        "dot of two fields",
        "type L$i { n: $N\n k: $N }",
        "[L$i(n: a, k: b)].map(.n $o .k)[0]",
    ),
    way(
        "dot in a sum",
        "type L$i { n: $N }",
        "$C([L$i(n: a)].sum(.n $o b))",
    ),
    way(
        "dot as a key",
        "type L$i { n: $N }",
        "[L$i(n: a)].group_by(.n $o b).to_list()[0].0",
    ),
    way(
        "dot given to a function",
        "type L$i { n: $N }\nfn pick$i(x: L$i, f: fn(L$i) -> $N) -> $N { f(x) }",
        "pick$i(L$i(n: a), .n $o b)",
    ),
    way(
        "dot in on cores",
        "type L$i { n: $N }",
        "{ const xs = [L$i(n: a)]\n const t = on cores xs.sum(.n $o b)\n $C(t) }",
    ),
    way(
        "dot in parallel_map",
        "type L$i { n: $N }",
        "[L$i(n: a)].parallel_map(.n $o b)[0]",
    ),
    way(
        "dot over a set",
        "type L$i { n: $N }",
        "Set.of(L$i(n: a)).map(.n $o b).to_list()[0]",
    ),
    way(
        "dot in map_values",
        "type L$i { n: $N }",
        "{\"k\": L$i(n: a)}.map_values(.n $o b)[\"k\"] ?? a",
    ),
    way(
        "dot over a table",
        "type L$i { n: $N }",
        "table.of([L$i(n: a)]).map(.n $o b)[0]",
    ),
    way("lambda", "", "[a].map(x => x $o b)[0]"),
    way(
        "lambda with a block",
        "",
        "[a].map(x => {\n const y = x $o b\n y\n })[0]",
    ),
    way(
        "lambda in a name",
        "",
        "{ const f = (x: $N, y: $N) => x $o y\n f(a, b) }",
    ),
    way(
        "lambda with a type",
        "",
        "{ const f: fn($N, $N) -> $N = (x, y) => x $o y\n f(a, b) }",
    ),
    way("flat_map", "", "[a].flat_map(x => [x $o b])[0]"),
    way(
        "steps joined",
        "",
        "[a].map(x => x $o b).filter(x => x == x).map(x => x)[0]",
    ),
    way(
        "map in place",
        "",
        "{ let xs = [a]\n xs = xs.map(x => x $o b)\n xs[0] }",
    ),
    way(
        "map over a set",
        "",
        "Set.of(a).map(x => x $o b).to_list()[0]",
    ),
    way(
        "map_values",
        "",
        "{\"k\": a}.map_values(x => x $o b)[\"k\"] ?? a",
    ),
    way(
        "a group's item",
        "",
        "[a].group_by(x => 1).map_values(g => g[0] $o b)[1] ?? a",
    ),
    way(
        "a join's row",
        "",
        "[a].inner_join([b], x => 1, y => 1, (x, y) => x $o y)[0]",
    ),
    way("a field", "type L$i { n: $N }", "L$i(n: a).n $o b"),
    way(
        "a field changed",
        "type L$i { n: $N }",
        "{ let r = L$i(n: a)\n r.n $o= b\n r.n }",
    ),
    way(
        "a field in a list",
        "type L$i { n: $N }",
        "{ let r = [L$i(n: a)]\n r[0].n $o= b\n r[0].n }",
    ),
    way(
        "with",
        "type L$i { n: $N }",
        "(L$i(n: b) with { n: a $o b }).n",
    ),
    way(
        "a method of a type",
        "type L$i { n: $N\n fn go(self, y: $N) -> $N { self.n $o y } }",
        "L$i(n: a).go(b)",
    ),
    way("a variable changed", "", "{ let x = a\n x $o= b\n x }"),
    way("a list's item", "", "[a][0] $o [b][0]"),
    way(
        "a list's item changed",
        "",
        "{ let xs = [a]\n xs[0] $o= b\n xs[0] }",
    ),
    way(
        "a dict's item changed",
        "",
        "{ let m = {\"k\": a}\n m[\"k\"] $o= b\n m[\"k\"] ?? a }",
    ),
    way("a tuple", "", "{ const t = (a, b)\n t.0 $o t.1 }"),
    way(
        "a tuple taken apart",
        "",
        "{ const (x, y) = (a, b)\n x $o y }",
    ),
    way(
        "a tuple assigned",
        "",
        "{ let x = a\n let y = b\n (x, y) = (x $o y, x)\n x }",
    ),
    way(
        "an anonymous record",
        "",
        "{ const r = (n: a, k: b)\n r.n $o r.k }",
    ),
    way("an optional", "", "{ const x: $N? = a\n (x ?? b) $o b }"),
    way(
        "if let",
        "",
        "{ const x: $N? = a\n if let y = x { y $o b } else { b } }",
    ),
    way("a match", "", "match b { y => a $o y }"),
    way(
        "a union",
        "type U$i = One(n: $N) | Two",
        "{ const u = if a == a { U$i.One(n: a) } else { U$i.Two }\n match u { U$i.One(n) => n $o b\n U$i.Two => a } }",
    ),
    way("pop", "", "{ let xs = [a]\n (xs.pop() ?? b) $o b }"),
    way("the smallest", "", "([a].min() ?? b) $o b"),
    way("a loop", "", "{ let x = a\n for y in [b] { x $o= y }\n x }"),
    way(
        "a default argument",
        "fn d$i(x: $N, y: $N, z: $N = x $o y) -> $N { z }",
        "d$i(a, b)",
    ),
    way(
        "inout",
        "fn c$i(inout x: $N, y: $N) { x $o= y }",
        "{ let x = a\n c$i(x, b)\n x }",
    ),
    way(
        "a function that can fail",
        "fn can$i(x: $N, y: $N) -> $N ! Error {\n if x != x { fail \"no\" }\n x $o y\n}",
        "can$i(a, b) catch b",
    ),
    way(
        "a lambda given back",
        "fn m$i(x: $N) -> fn($N) -> $N { y => x $o y }",
        "m$i(a)(b)",
    ),
    way(
        "Shared",
        "",
        "{ const s = Shared(a)\n s.update(x => x $o b) }",
    ),
    way(
        "a task",
        "",
        "{ const t = spawn { a $o b }\n t.wait() catch e => panic(`{e}`) }",
    ),
    way(
        "a task's call",
        "fn w$i(x: $N, y: $N) -> $N { x $o y }",
        "{ const t = spawn w$i(a, b)\n t.wait() catch e => panic(`{e}`) }",
    ),
    way(
        "a thread",
        "",
        "{ const t = spawn thread { a $o b }\n t.wait() catch e => panic(`{e}`) }",
    ),
    way("parallel_map", "", "[a].parallel_map(x => x $o b)[0]"),
    way(
        "a channel",
        "",
        "{ const (send, receive) = Channel<$N>(capacity: 1)\n send.put(a)\n send.close()\n let x = b\n for y in receive { x = y $o b }\n x }",
    ),
    way(
        "a stream",
        "",
        "{ const s: Stream<$N> = [a]\n s.map(x => x $o b).to_list()[0] }",
    ),
    way(
        "an interface",
        "interface I$i { fn go(self, y: $N) -> $N }\ntype C$i: I$i { n: $N\n fn go(self, y: $N) -> $N { self.n $o y } }\nfn via$i(x: I$i, y: $N) -> $N { x.go(y) }",
        "via$i(C$i(n: a), b)",
    ),
    way(
        "a type's own operator",
        "type V$i: Add { n: $N\n fn add(self, other: V$i) -> V$i { V$i(n: self.n $o other.n) } }",
        "(V$i(n: a) + V$i(n: b)).n",
    ),
    way(
        "a table's column",
        "type L$i { n: $N }",
        "table.of([L$i(n: a)])[\"n\"][0] $o b",
    ),
    way(
        "a table's row",
        "type L$i { n: $N }",
        "table.of([L$i(n: a)]).map(r => L$i(n: r.n $o b))[0].n",
    ),
    way(
        "json and back",
        "",
        "(json.decode<[$N]>(json.stringify([a])) catch _ => [b])[0] $o b",
    ),
    way(
        "generic code that only passes it on",
        "fn same$i<T>(x: T) -> T { x }",
        "same$i(a) $o b",
    ),
    way(
        "a lambda in generic code",
        "fn app$i<T, U>(x: T, f: fn(T) -> U) -> U { f(x) }",
        "app$i(a, x => x $o b)",
    ),
    way(
        "a row made of a table",
        "type L$i { n: $N }",
        "table.of([L$i(n: a)]).map(r => (n: r.n $o b)).rows()[0].n",
    ),
    way(
        "pivot",
        "",
        "([a].pivot(x => 1, x => 2, g => g[0] $o b)[1] ?? {:})[2] ?? a",
    ),
    way("max_by", "", "([a].max_by(x => x $o b) ?? b) $o b"),
    way("sort_by", "", "[a].sort_by(x => x $o b)[0] $o b"),
    way("unique_by", "", "[a].unique_by(x => x $o b)[0] $o b"),
    way(
        "a field in Shared",
        "type L$i { n: $N }",
        "{ const s = Shared(L$i(n: a))\n const _ = s.update(r => r with { n: r.n $o b })\n s.get().n }",
    ),
    way(
        "update_with",
        "",
        "{ const s = Shared(a)\n s.update_with(x => (x, x $o b)) }",
    ),
    way(
        "map on cores",
        "",
        "{ const xs = [a]\n const ys = on cores xs.map(x => x $o b)\n ys[0] }",
    ),
    way("a for in a list", "", "[for x in [a] { x $o b }][0]"),
    way(
        "?.",
        "type L$i { n: $N }",
        "{ const x: L$i? = L$i(n: a)\n (x?.n ?? b) $o b }",
    ),
    way(
        "an optional field",
        "type L$i { n: $N? }",
        "{ let x = L$i(n: a)\n x.n = (x.n ?? b) $o b\n x.n ?? a }",
    ),
    way(
        "an optional field changed",
        "type L$i { n: $N? }",
        "{ let x = L$i(n: a)\n x.n $o= b\n x.n ?? a }",
    ),
    way(
        "a matched result",
        "fn can$i(x: $N) -> $N ! Error { if x != x { fail \"no\" }\n x }",
        "match can$i(a) { ok(v) => v $o b, err(_) => b }",
    ),
    way(
        "an inline union",
        "",
        "{ const u: $N|String = a\n if u is $N { u $o b } else { b } }",
    ),
    way(
        "an Unknown",
        "",
        "{ const u: Unknown = a\n if u is $N { u $o b } else { b } }",
    ),
    way(
        "a while",
        "",
        "{ let x = a\n let i = 0\n while i < 1 { x $o= b\n i += 1 }\n x }",
    ),
    way(
        "a ring",
        "",
        "{ let r: Ring<$N, max: 2> = Ring()\n r.push(a)\n (r.first() ?? b) $o b }",
    ),
    way(
        "a dict's record",
        "type L$i { n: $N }",
        "{ let m = {\"k\": L$i(n: a)}\n m[\"k\"] = L$i(n: (m[\"k\"]?.n ?? b) $o b)\n m[\"k\"]?.n ?? b }",
    ),
    way(
        "a list in a dict",
        "type L$i { n: $N }",
        "{ let m = {\"k\": [a]}\n m[\"k\"] = (m[\"k\"] ?? []).map(x => x $o b)\n (m[\"k\"] ?? [])[0] }",
    ),
    way(
        "a tuple's field changed",
        "",
        "{ let t = (a, 1)\n t.0 $o= b\n t.0 }",
    ),
    way(
        "a lambda in a field",
        "type L$i { n: $N }\ntype H$i { f: fn(L$i) -> $N }",
        "{ const h = H$i(f: x => x.n $o b)\n const f = h.f\n f(L$i(n: a)) }",
    ),
    way(
        "a provided value",
        "type T$i { n: $N }\nfn rd$i(y: $N) -> $N { (T$i.current()?.n ?? y) $o y }",
        "{ let x = b\n provide T$i = T$i(n: a) { x = rd$i(b) }\n x }",
    ),
    way("enumerate", "", "[a].enumerate().map(p => p.1 $o b)[0]"),
    way(
        "try_take",
        "",
        "{ const (send, receive) = Channel<$N>(capacity: 1)\n send.put(a)\n (receive.try_take() ?? b) $o b }",
    ),
    way(
        "take",
        "",
        "{ const (send, receive) = Channel<$N>(capacity: 1)\n send.put(a)\n match receive.take() { Taken.Item(v) => v $o b, Taken.Closed => b } }",
    ),
];

/// For `+`: the ways to add up a list of `a` and `b`. `$C` converts the
/// total, a plain `Int` for most whole numbers (spec 14.2), to the type.
pub const SUMS: &[Way] = &[
    way("a sum", "", "$C([a, b].sum(x => x))"),
    way(
        "a sum of fields",
        "type L$i { n: $N }",
        "$C([L$i(n: a), L$i(n: b)].sum(.n))",
    ),
    way(
        "a sum of a part",
        "",
        "$C([a, b, b].filter(x => x == x)[:2].sum(x => x))",
    ),
    way("a sum of results", "", "$C([a, b].map(x => x).sum(x => x))"),
    way(
        "a sum on cores",
        "",
        "{ const xs = [a, b]\n const t = on cores xs.sum(x => x)\n $C(t) }",
    ),
    way(
        "a stream's sum",
        "",
        "{ const s: Stream<$N> = [a, b]\n $C(s.sum(x => x)) }",
    ),
    way(
        "a group's sum",
        "",
        "$C([a, b].group_by(x => 1).map_values(g => g.sum(x => x))[1] ?? 0)",
    ),
    way(
        "a group's sum of fields",
        "type L$i { k: Int\n n: $N }",
        "$C([L$i(k: 1, n: a), L$i(k: 1, n: b)].group_by(.k).map_values(g => g.sum(.n))[1] ?? 0)",
    ),
    way(
        "a pivot's sum",
        "",
        "$C(([a, b].pivot(x => 1, x => 2, g => g.sum(x => x))[1] ?? {:})[2] ?? 0)",
    ),
    way(
        "an empty sum",
        "",
        "$C([a].filter(x => x != x).sum(x => x) + [a, b].sum(x => x))",
    ),
];
