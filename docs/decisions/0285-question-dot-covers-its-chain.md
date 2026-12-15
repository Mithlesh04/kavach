# 0285. `?.` covers the rest of its chain

- **Status:** Accepted (a maintainer accepted the recommendation on 2026-12-16)
- **Date:** 2026-12-16
- **Changes:** spec [2.7](../spec/02-types/07-optionals.md)

## Context

`user?.name.upper()` was an error: `?.` covered one step, so `.upper()` was called on a `String?`. A chain needed `?.` at each step, `user?.name?.upper()`, which says that `name` too may be missing when it can't be.

## Decision

1. What follows `?.` in its chain (fields, calls, indexes, slices) runs on the value inside. When there is none, the rest isn't worked out, and the whole is `none`.
2. The whole is one optional, as optionals don't nest.
3. The chain ends at an operator, at `with` and at `.unwrap()`: they read the optional it gives.
4. A method that changes its value stays a compile error anywhere in the chain, as it would change a copy.

## Consequences

- A second `?.` in a chain now means a second value that may be missing.
- No program changes its meaning: what this accepts was an error before.

## Alternatives considered

- **One step, as before:** every chain past one step repeats `?.`, and hides which parts may be missing.
- **`.unwrap()` inside the chain:** `x?.name.unwrap()` already unwrapped the whole chain, as Swift's `x?.name!` does.
