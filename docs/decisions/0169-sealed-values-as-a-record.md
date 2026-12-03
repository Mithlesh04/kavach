# 0169. A sealed value is a hidden record, not the pair `(value, key)`

- **Status:** Accepted (a maintainer's choice, 2026-12-04)
- **Date:** 2026-12-04
- **Amends:** [0141](0141-freeze.md), whose "a sealed value is the value with its key beside it" was the pair `(value, key)` while running
- **Changes:** spec [2.20](../spec/02-types/20-frozen-values.md#sealed-with-a-key); `compiler/checker` (`infer.rs`), `compiler/driver` (`frozen.rs`), `compiler/interp`, `compiler/lower`, `compiler/kir`, `runtime/native`

## Context

Spec 2.20 says a frozen value prints, compares and encodes as its `T`. Decision 0141 held a sealed value as the pair `(value, key)` while running. Where the code read the value, the compiler read the pair's first part, so the rule held there. Everywhere else the pair showed, in the interpreter and in native code alike:

- in generic code: `fn show<T>(x: T)` printed `([1, 2], Key(n: 1))`, and `a == b` there compared the keys too;
- inside other values: a record's field, a list's item or an optional printed the pair, and `[s] == [t]` was `false` for equal values sealed with different keys;
- in JSON: `json.stringify(s)` wrote `[[1,2],{"n":1}]`.

So the key leaked through `print` and JSON, which is what sealing is meant to stop.

## Decision

A maintainer chose (2026-12-04) option 1 of spec 2.20's open question "Where a sealed value shows its key":

- While running, a sealed value is a hidden built-in record `Sealed<T, K>` holding the value and then its key. No program can name it.
- `print`, text, `==`, the ordering operators, hashing and JSON of it use only the value, everywhere: in generic code, inside other values and in JSON.
- `unfreeze(key: …)` is the only thing that reads the key.

How it is built:

- The checker gives code generation the type `Sealed<T, K>` where it gave the tuple `(T, K)`.
- `x.freeze(key: k)` makes the record and `f.unfreeze(key: k)` checks its key, in the interpreter and in native code. Where a sealed value is read as its value, the driver reads the record's `value` field.
- The interpreter's printing, equality, ordering, hashing and JSON treat the record as its value. So do the native runtime's, which knows the record by a name no declared type can have, as it knows an inline union (spec 2.6). Lists never store it flat, so the flat-list paths need no case of their own.

Left out:

- A sealed value still holds its key while running, so a debugger, or a durable agent's journal, which copies values whole, holds the key too.
- `std.reflect` and other places that describe a type, not a value, are unchanged.

## Consequences

- Printing, comparing and encoding a sealed value never shows its key, in either engine.
- Two values sealed with different keys are equal when their values are equal, also as dict keys and set items.
- The interpreter and the native runtime each have one more case in printing, equality, ordering, hashing and JSON.

## Alternatives considered

- **The pair stays, and code generation gets a separate type for sealed values** (option 2). It works like this one, but more code would have to handle the new type.
- **The spec changes instead** (option 3): a sealed value shows its key in generic code, inside other values and in JSON. This lets the key out through `print` and JSON.
