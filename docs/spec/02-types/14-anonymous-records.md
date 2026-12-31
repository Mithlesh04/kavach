# 2.14 Anonymous records

A record value or record type can be written inline, with no declaration ([decision 0028](../../decisions/0028-anonymous-records.md)):

```kavach
const h = (on: add_tax, retries: 3)
print(h.retries)                     // 3
const t = h.on(100)                    // a function field, called (3.4)

fn minmax(xs: [Int]) -> (lo: Int, hi: Int) {
    (lo: xs.min() ?? 0, hi: xs.max() ?? 0)
}
const r = minmax([3, 1, 4])
print(r.lo)                          // named fields, not r.0
```

- `(on: f, retries: 3)` builds an anonymous record of type `(on: fn(Int) -> Int, retries: Int)`. Fields are read and (through a `let`) assigned like any record's, and `with` copies one with some fields changed (2.4): `(w: 2, h: 3) with { h: 5 }` is `(w: 2, h: 5)`, of the same type. A field it doesn't have, or a value of another type, is a compile error, as for a declared record.
- The same syntax works in parameter and return types: a tuple whose fields have names.
- A field may be one that may be left out, as in a declared record (2.4): `(id: Int, note?: String)`. A literal written where such a type is expected may leave it out, and it is `none`. `partial` (2.24) makes such types.
- Printed (1.11), in JSON and in its JSON Schema (2.12), an anonymous record's fields come in the order its type writes them, not by name: `(w: 2, h: 3)` prints `(w: 2, h: 3)` and is written `{"w":2,"h":3}`. A type made with `without` or `only` (2.24) keeps its record's order. Equality ignores the order, so each shape prints in one order: that of the first place in the program that writes it, a literal or a type (for a maintainer's review). When the program writes it nowhere, the standard library's signature that gives it says the order: `read_varint`'s `(value:, next:)` (2.13).
- One named field still makes a record: `(on: f)`. `()` stays nothing, and a parenthesized expression `(x)` has no field name.
- Anonymous record types match **structurally**: same field names and types, in any order. Declared `type`s stay **nominal** (2.4) and keep what anonymity can't give: methods, `invariant`s, `secret` fields, interfaces. The one exception: a type made from a record (2.24) keeps its `secret` fields secret, and is another type than one with the same fields and no secret.
- `type Handler = (on: fn(Int) -> Int)` declares an **alias**: the anonymous type under a name. Values flow freely between the alias and the written-out shape. Turning an alias into a nominal `type` is the one step where construction sites change.
- An alias names a type and makes no value: with `type Count = Shared<Int>`, `Count(2)` is a compile error that says to write `Shared<Int>(2)`.

Start loose, harden later: a shape can live as an anonymous record while a design settles, gain an alias when it is shared, and become a nominal `type` when it needs methods or invariants.
