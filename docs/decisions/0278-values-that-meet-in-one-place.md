# 0278. Values that meet in one place

- **Status:** Accepted (a maintainer, 2026-12-16)
- **Date:** 2026-12-16
- **Changes:** spec [2.2](../spec/02-types/02-collections.md), [2.7](../spec/02-types/07-optionals.md), [2.9](../spec/02-types/09-generics.md)

## Context

Values meet in one place, and need one type there, in a list literal's items, a dict literal's values and the branches of an `if` or `match`. Spec 2.7 said that a branch that gives `T` and one that gives `none` make a `T?`. It said nothing of items and values, so `for raw in ["a", "b", none]` was an error, as was `{"a": 1, "b": none}`.

The second question was the number a collection's own type has (2.9). `if c { Bytes([1]) } else { Bytes([1, 2]) }` was an error, `Bytes<len: 1>` beside `Bytes<len: 2>`, though nobody wrote those numbers. So was `[("a", Bytes([1])), ("b", Bytes([1, 2]))]`, while `[Bytes([1]), Bytes([1, 2])]` was a plain list of `Bytes`.

## Decision

1. **`none` among items or values.** In a list or dict literal with no type written, a `none` beside `T`s makes each a `T?`, as branches do. Only `none` joins: values of two types stay an error, whole numbers beside floats too.
2. **A collection's own number that differs.** Where values meet whose types differ only in a collection's own number (`Bytes<len: n>`, `[T]<max: n>`, `String<max: n>`), in items, values, branches, or the same place inside their tuples, records and collections, the result has no number there. An equal number is kept.
3. A number type's numbers are part of the type: `Int<range: …>`, `Int<bits: n>` and `Decimal<digits: n, places: m>` that differ stay an error.

## Consequences

- One rule for `none` in every place values meet. Nothing is lost, as code that uses the items still has to handle `none`.
- An item's own number is never kept for the list: `[Bytes([1])]` is a `[Bytes]`, as before, so a longer one may be pushed to it later.
- A `none` deeper inside, as in `[[1], [none]]`, doesn't join, as it doesn't in branches: the type is written.

## Alternatives considered

- **Keep both errors, and say so in the spec:** the message names the type to write, but the code says nothing it didn't already say.
- **Join values of different types into an inline union:** it would hide a mistyped item. The union is written where it is meant (2.6).
