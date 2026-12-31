# 11.3 Generated values

Every type gets a generator automatically. No code is needed.

| Type | Values always tried first, then random ones |
|---|---|
| `Int`, `Decimal` | `0`, `1`, `-1`, smallest, largest, values next to every number in a `require` |
| `Int8` … `UInt64`, `Int<bits: n>`, `UInt<bits: n>`, `Int<range: a..=b>` (2.1) | The same, each only when the type holds it: `Int<range: 1..=65535>` gets `1`, `65535` and values between, never `0` |
| `String` | `""`, one character, whitespace, non-Latin text (`"สวัสดี"`), very long |
| `[T]`, `Dict`, `Set` | empty, one item, many items, duplicates |
| `T?` | `none` and a value |
| Unions | every variant |
| Records | generated fields; values that break an `invariant` are never produced |
| `Json` (2.12) | every kind of value, as a union's variants; its lists and objects are small, and at most 3 deep |

In a function of several parameters, the random calls mix the two: each argument is, one time in four and on its own, one of the values tried first. So a `0` for one parameter meets many values of the others, and `fn share(total: Int, people: Int)` is tried with `share(37, 0)`.

`require` and `invariant` guide generation. Simple conditions (`amount > 0`, `items.len() <= 10`) are used to generate valid values directly instead of throwing invalid ones away.

When the default generator can't produce good data, a type can make its own values by implementing the `Sample` interface from `std.test` (14.7). Whenever `kavach test` needs a value of the type, it calls `sample` with a `Gen`: random choices, seeded like the rest of the run, so the run can be repeated (11.9).

```kavach
type Email: Sample {
    value: String
    invariant value.contains("@")

    fn sample(gen: Gen) -> Email {
        Email(value: `{gen.word()}@{gen.pick(["example.com", "test.io"])}`)
    }
}
```

A value from `sample` that breaks an invariant is not used, and `sample` is called again. So in the generated test of `sample` itself (11.2), a broken invariant is not a failure; any other panic is. A `Gen` is not the `Random` capability (8.1): its choices belong to the test run, not to the real world, so `sample` needs no `uses`.

If Kavach can't find any value that satisfies a `require` after its budget, it reports which condition it could not meet and suggests adding a `Sample` or an `example`.
