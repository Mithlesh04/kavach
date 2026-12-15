# 0281. Leaving after `??`

- **Status:** Accepted (a maintainer decided on 2026-12-16)
- **Date:** 2026-12-16
- **Changes:** spec [2.7](../spec/02-types/07-optionals.md), [4.6](../spec/04-control-flow.md#46-break-and-continue)

## Context

The right side of `??` could be a value or `panic("…")`. A function that has nothing to do without the value had to write `if let` around the rest of its body, or test for `none` and then unwrap. A `catch` handler could already leave with `return`, `break`, `continue` or `fail` (5.3).

## Decision

1. The right side of `??` may be `return`, `return value`, `break`, `continue` (with a label too) or `fail E`.
2. The whole expression then has the type inside the optional: the code after it runs only when there is a value.
3. Each keeps the meaning it has as a statement in the same place: in a lambda or a spawned block, `return` leaves that lambda or block.
4. A `return` of the wrong type is reported at the value it gives.
5. `catch` stays as it is: its handler could already leave in these ways.
6. A `break` or `continue` with no loop around it is a compile error. The spec now says so.

## Consequences

- Early exits read in one line, and the rest of the function isn't nested.
- A function can leave in the middle of an expression: `(a ?? return 0) + b`. What was worked out before it is let go, as with `try`.

## Alternatives considered

- **`guard let x = y else { … }`, as in Swift:** a new statement for what one operator can say.
- **`?` after the value, as in Rust:** it leaves with `none` only, and Kavach's `try` already covers errors.
