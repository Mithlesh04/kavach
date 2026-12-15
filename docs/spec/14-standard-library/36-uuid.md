# 14.36 std.uuid

A **`Uuid`** is a 128-bit identifier, as RFC 9562 defines it, written as 32 hexadecimal digits in five groups: `0190163d-8694-739b-aea5-966c26f8ad91`. Databases (PostgreSQL's `uuid`), web services and logs name things with them. `std.uuid` is written in Kavach (`stdlib/uuid/uuid.kav`), on `std.random` and the clock.

```kavach
use std.uuid

fn new_order_id() -> uuid.Uuid uses Random {
    uuid.v7()
}

const id = try uuid.parse("0190163D-8694-739B-AEA5-966C26F8AD91")
print(id)                  // 0190163d-8694-739b-aea5-966c26f8ad91
print(id.version())        // 7
```

| Function or method | Gives |
|---|---|
| `uuid.v4() -> Uuid` | A random UUID, version 4: 122 random bits. Needs `uses Random` |
| `uuid.v7() -> Uuid` | A UUID ordered by time, version 7: the milliseconds since 1970-01-01 UTC (`time.now_ms()`) in its first 48 bits, then 74 random bits. A clock before 1970, or past the year 10889, where 48 bits end, is a panic that names the time. Needs `uses Random`; reading the clock needs nothing (14.4) |
| `uuid.parse(text) -> Uuid ! UuidError` | The UUID `text` writes; fails with `Invalid(text)` for anything else |
| `u.version() -> Int` | Its version, the 4 bits RFC 9562 keeps for it: `4` for `v4`, `7` for `v7` |
| `print(u)`, `` `{u}` ``, `u.display()` | Its text: lower case, in groups of 8, 4, 4, 4 and 12 digits (`Display`, 1.11) |
| `a < b`, `xs.sort()` | Their order: the order of their bits, as unsigned numbers, which is also the order of their text (`Comparable`, 2.16) |

A `Uuid` is a record of two `Int`s, `high` and `low`: its first and its last 64 bits, each held as an `Int` holds 64 bits, so negative when the first of them is 1. `uuid.Uuid(high: 0, low: 0)` is the nil UUID, and `uuid.Uuid(high: -1, low: -1)` the max UUID. Two are equal when their bits are.

The rules:

- **Reading.** `uuid.parse` reads exactly 36 characters: hexadecimal digits in groups of 8, 4, 4, 4 and 12, with a `-` between them. Digits may be upper or lower case, as RFC 9562 says. Any version and variant is read, the nil and max UUIDs too, as PostgreSQL's `uuid` reads them. Braces, digits without the `-`s, spaces and anything else fail.
- **Writing** is always lower case, as RFC 9562 says, so text read and written back may differ only in case.
- **Version 7 sorts by time.** A `v7` made in a later millisecond sorts after one made earlier, as text, as bits and in a database's index. Two made in the same millisecond are in a random order: RFC 9562 allows that, and it needs nothing shared between tasks.
- **The randomness** is `std.random`'s (14.15): from the operating system's secure generator, from the seed inside `random.seeded(seed) { … }`, where `v4` gives the same UUIDs for one seed, and from the test run's seed under `kavach test` (11.5), so `v4` repeats there, and `v7` too on a frozen clock (14.4).

In JSON, a `Uuid` is its text, as `display()` writes it. Decoding reads the text as `uuid.parse` does, and other text is a problem expecting ``a UUID such as `0190163d-8694-739b-aea5-966c26f8ad91` `` (spec [2.12](../02-types/12-json.md)). Its schema is `{"type": "string", "format": "uuid"}`.

`std.uuid` is in the standard library, not a package (14's rule), because JSON holds a `Uuid` as text, which the runtime does for a few standard types only (2.12), and because the database packages, web servers and programs that pass ids between them should share one type.

Chosen 2026-12-08, for a maintainer's review: being in `std` for the reasons above; `v7` without a counter, so ids made in one millisecond are not in order (RFC 9562's method 1 would keep them in order, at the cost of a counter shared by every task); `parse` reading only the 36-character form; no 16-byte form (`u.bytes()`) until a binary protocol needs one.
