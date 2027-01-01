# 0280. Taking items out of a list, and putting one in

- **Status:** Accepted (a maintainer decided on 2026-12-16, point 8 the same evening)
- **Date:** 2026-12-16
- **Changes:** spec [2.2](../spec/02-types/02-collections.md), [14.2](../spec/14-standard-library/02-built-in-methods.md#142-methods-of-built-in-types), [13.6](../spec/13-ai-tooling/README.md)

## Context

A list could grow and shrink only at its end (`push`, `pop`). Taking an item out of the middle took two slices and a `+`, which copies the list, and a program from Python or JavaScript looked for `del xs[i]` or `splice`. Spec 2.2 already named `remove` as refused on a list of fixed length.

## Decision

1. **`xs.remove(at) -> T`** takes out the item at a position and gives it back.
2. **`xs.insert(at, item)`** puts an item before a position; at the length, it adds it at the end.
3. **`xs.remove_many(places) -> [T]`** takes out the items at a list or a range of positions, and gives them back in the order of `places`. The positions all mean the list as it was before the call. Every position is checked first: one out of range or given twice panics, and the list doesn't change.
4. **A position, never a value.** `xs.remove(x)` with an `x` that isn't a whole number is a compile error that says to find the position first, or to use `filter`.
5. **A position out of range panics** as `xs[i]` does, one below 0 too; certain from known values, it is a compile error.
6. Otherwise they follow `push` and `pop`: they need a `let`, change the list in place when nothing else holds it, keep a limit, and are refused on a list of fixed length.
7. **No `xs.remove(1, 3)`.** Its error names both things it may mean: `remove_many([1, 3])` and `remove_many(1..4)`.
8. **`pop`, `remove` and `remove_many` may stand alone on a line**, an exception to "a result must be used" (3.7), as `Shared.update` is. The change to the list is the point, and the item given back is an extra. Without it, a newcomer who wants an item gone would have to write `const _ = xs.remove(0)`. No other built-in method gets it: each of the others that changes something gives a result whose loss hides a mistake (the table in 14.2).

## Consequences

- An index in the middle costs time that grows with the items after it. `remove_many` is one pass, so taking out many items doesn't cost a shift for each.
- A range given to `remove_many` is read as the list of its numbers, as a range a list method is called on is (2.2). No other built-in method takes a list or a range.
- Not built yet on a board (10.19). Built on 2026-12-16, for lists with a limit.
- A program can no longer add a method named `insert` or `remove` to lists with `extend` (2.5).

## Alternatives considered

- **`remove(value)`, as in Python:** on a list of numbers, `xs.remove(3)` would read as a position to some and a value to others. A position is what every other list method means by a number.
- **`remove` giving an optional, as `pop` does:** `pop` on an empty list is a common way to end a loop. A position out of range is a mistake, as it is for `xs[i]`.
- **`splice(at, count, items)`:** one method for three jobs, with numbers that are easy to mix up.
- **A second form, `remove(1, 3)`:** it reads as two positions to some and as a position and a count to others.
- **`const _ = xs.remove(0)` to throw the item away (point 8):** the rule stays without an exception, but the usual way to delete an item reads as noise.
