# 14.7 std.test

`assert` (11.8) is part of the language. `std.test` has what generated tests need from a program, and the one rule of close floats, below:

- `Sample`, the interface of a type that makes its own generated values (11.3): `fn sample(gen: Gen) -> Self`.
- `Gen`, the random choices `sample` makes them from. `kavach test` seeds them, so a run can be repeated (11.9).

| Method | Gives |
|---|---|
| `gen.int(from, to)` | An `Int` from `from` to `to`, both included. `from` must not be above `to`, and `to - from` must fit an `Int`: anything else breaks its contract, a panic (7.1) |
| `gen.bool()` | `true` or `false` |
| `gen.pick(items)` | One of the items; the list must not be empty |
| `gen.word()` | A word of 1 to 8 lowercase letters |

```kavach
type Point: Sample {
    x: Int
    y: Int

    fn sample(gen: Gen) -> Point {
        Point(x: gen.int(-10, 10), y: gen.int(-10, 10))
    }
}
```

Like every standard type, `Sample` and `Gen` need no `use`.

## Close floats

Rounding makes most computed floats differ in their last bits (1.8), so tests compare them as **close**, never with `==`. This is the one definition of close in Kavach: `x.near(y)` (14.2), `KAVACH_GPU=check` (15) and every assertion below use it, with its defaults where they take none.

`a` and `b`, two `Float`s or two `Float32`s, are close when any of these holds:

- They are equal: `a == b`, so `0.0` and `-0.0` too.
- `|a - b| <= max(abs, rel * max(|a|, |b|))`, worked out in their own type, as `a - b` is, with `rel` and `abs` converted to it first.
- `ulps` is above 0 and they are at most `ulps` steps apart, a step being one float of their type to the next: `1.0` and the next `Float` above it are 1 step apart. Both zeros are one place, so `-1e-45` and `1e-45` (`Float32`) are 2 steps apart.

And never otherwise:

- `NaN` is close to nothing, not even to `NaN`. A `NaN` in a result is nearly always the bug a test is looking for; a test that expects one checks `x.is_nan()`.
- An infinity is close only to itself, whatever the tolerances: the largest `Float` is 1 step from `inf`, but not close to it.

| Tolerance | Default for `Float` | Default for `Float32` | Means |
|---|---|---|---|
| `rel: Float?` | `1e-9` | `1e-5` | A share of the larger size: about 7 digits of `Float`'s 16 may differ, and 2 of `Float32`'s 7 |
| `abs: Float?` | `1e-12` | `1e-6` | A gap allowed whatever the sizes, for results near 0: `math.sin(math.pi)` is about `1.2e-16`, not 0, and no share of 0 allows it |
| `ulps: Int` | `0` (off) | `0` (off) | Steps apart, for code that promises a bound in units in the last place (14.5) |

- The defaults are `near`'s, so `x.near(y)` and `test.is_close(x, y)` always agree. Giving one tolerance leaves the others at their defaults; `abs: 0.0` checks by share alone.
- `rel` and `abs` below 0 or `NaN`, or `ulps` below 0, break the functions' contract: a panic (7.1). The contract's part `require ulps >= 0` compares a parameter with a number, so an `ulps` below 0 written out is a compile error (7.7): `test.is_close(a, b, ulps: -1)`. So is a `rel` or `abs` below 0 written out, `test.is_close(a, b, rel: -0.1)`: every standard-library contract whose arguments are all known is checked while compiling (7.7).

| Function (`use std.test`) | Gives |
|---|---|
| `test.is_close<T: Floating>(a: T, b: T, rel:, abs:, ulps:) -> Bool` | Whether `a` and `b` are close |
| `test.assert_close<T: Floating>(a: T, b: T, rel:, abs:, ulps:) ! NotClose` | Nothing when they are close; otherwise fails with a `NotClose` naming both values, their difference and what was allowed |
| `test.assert_all_close<T: Floating>(a: [T], b: [T], rel:, abs:, ulps:) ! NotClose` | Nothing when the lists are as long and each item of `a` is close to `b`'s in the same place; otherwise a `NotClose` naming the lengths, or how many items aren't close and the first of them |
| `tensor.assert_close` | The same for tensors, which must have one shape (14.33) |

`NotClose` is a record with one field, `why: String`. In a test, `try` turns it into the test's failure (11.8), which shows it:

```kavach
use std.test

test "a tenth, three times" {
    try test.assert_close(Float32(0.1) * Float32(3.0), Float32(0.3))
    try test.assert_all_close([1.0, 2.0, 3.0], [1.0, 2.1, 3.0])
}
```

```
✗ test "a tenth, three times"
    failed with error NotClose(why: "1 of 3 items are not close; the first at [1], 2.0 and 2.1 are not close: they differ by 0.10000000000000009, more than the 2.1e-9 allowed (rel: 1e-9, abs: 1e-12)")
```

- The assertions fail with an error, not a panic, so a function's generated tests (11.2) take a `NotClose` as an expected result, and code outside tests can handle it: `test.assert_close(a, b) catch e => print(e.why)`.
- `std.test`'s functions are written in Kavach (`stdlib/test/test.kav`), the rule once, for `T: Floating`.
- Settled (a maintainer, 2026-12-06, as chosen 2026-12-05): the defaults are `near`'s, with `abs` of `1e-12` (`1e-6` for `Float32`) rather than 0, so results near 0 are close to 0; `NaN` is close to nothing, even `NaN`; the assertions fail with `NotClose` rather than panic, as a panic is a failure of their own generated tests; a step counts the two zeros as one place.
