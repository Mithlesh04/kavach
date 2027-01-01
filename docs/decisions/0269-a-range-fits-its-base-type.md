# 0269. A range's value fits where an Int is expected

- **Status:** Accepted (a maintainer, 2026-12-16)
- **Date:** 2026-12-15
- **Changes:** spec [2.1](../spec/02-types/01-built-in-types.md), [13.12](../spec/13-ai-tooling/README.md)

## Context

`Int<range: 1..=5>` is an `Int` that is always from 1 to 5 (decision [0137](0137-numbers-in-types.md)). Until now it was a type apart from `Int`, so this was an error:

```kavach
fn weight(stars: Int<range: 1..=5>) -> Int { stars }    // error: write `Int(stars)`
```

The conversion `Int(stars)` can't fail and can't change the number. An error that asks for a step with no effect teaches people to write conversions without thinking, next to the ones that do matter.

## Decision

1. **A value of a range type fits where its base type, `Int`, is expected**: returned, passed, assigned, or put in a field or a list item. It is the same number. Only the promise about it is dropped. A range is written on `Int` only today, so there is no other base type.
2. **Nothing else fits by itself.** An `Int` given as a range still needs its conversion, as it may not be in the range. A range doesn't become a `Float`, a `Decimal`, another size of whole number, or another range, even a wider one. A `[Int<range: 1..=5>]` is not a `[Int]`. A distinct type is unchanged.
3. **Never both ways.** An `inout` parameter gives its value back, and an `inout` `Int` may come back with any `Int` in it. So a range is refused there, alone or inside a list, a record or an optional. A review found this hole in the first version: a discount of `Int<range: 0..=100>` came back as 110.
4. **Operators stay strict.** `stars + count`, with `count` an `Int`, is an error both ways round. A result of two ranges is checked against the range, and a result of two `Int`s is not, so the code must say which it wants. The error gives the line: `Int(stars) + count`.
5. **Arithmetic is done in the range's type, then given.** With `const x: Int = stars + stars`, the sum panics when it passes 5, although `x` could hold it. This is the surprising case, so spec 2.1 shows it. The other choice, letting the place decide the arithmetic, would change an answer when a sum moves to its own line (decision [0268](0268-written-numbers-and-typed-variables.md)).
6. **A function's first line is what callers see.** When a function says `-> Int` and every value it returns has one range type, the editor offers to write that range in the result. It is an action on that line, not a message: the compiler has nothing below a warning, and a warning would stop a `--release` build. The compiler never works out a range for callers by itself, as then a change in the body would change the function's type.

## Consequences

- A range can be used inside a function without its callers hearing of it.
- `Int(stars)` is still allowed, and is needed beside an `Int` in an operator.
- The interpreter keeps a number's type in its value, so the checker tells it each place a range becomes an `Int`. Native code holds both the same way, so it does nothing there.

## Why this is safe

The value can't change, and nothing that was checked stops being checked: the range was checked when the value was made, and every sum in the range's type still is. Two rules of the language already work like this. A `String<max: n>` is a `String` wherever one is read (2.1). And a type with numbers goes where the type without them is (2.9): a `[Int]<max: 5>` fits a `[Int]`.

## Alternatives considered

- **Keep asking for `Int(stars)`.** It is safe, but it protects nothing.
- **Let a range meet an `Int` in an operator.** Then `stars + count` must choose between a checked result and an unchecked one with nothing in the code to say so.
- **Let a range fit a wider range, or a list of ranges fit a list of `Int`s.** Both look safe, and a `[String<max: 4>]` does fit a `[String]` today. They are left out because nobody asked for them yet, and a strict rule can be relaxed later without breaking code.
- **A warning that says to write the range in the result.** It would fail a release build for a matter of taste.
