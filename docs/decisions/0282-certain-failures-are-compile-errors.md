# 0282. A certain failure is a compile error, everywhere

- **Status:** Accepted (a maintainer decided on 2026-12-16)
- **Date:** 2026-12-16
- **Changes:** spec [7.7](../spec/07-contracts.md#77-a-call-that-always-breaks-a-contract), [1.8](../spec/01-basics/08-operators.md#18-operators), [2.1](../spec/02-types/01-built-in-types.md), [2.2](../spec/02-types/02-collections.md)

## Context

Arithmetic, an index and a contract that always fail from known values were compile errors (`always-fails`). Other certain panics were found only when the line ran: known text too long for its `String<max: n>`, a record whose known fields break its `invariant`, an index past a `let` list, and calls of the standard library with some arguments known.

## Decision

1. **A failure that is certain from known values is a compile error everywhere**, with the code `always-fails` and the message the run would give.
2. **Known values** are those of 1.8, and now also text (literals, templates of known values, `+`) and the length of a list held in a `let`, counting its pushes and removals.
3. **Only what is certain.** It is an error only when every way to reach the line fails there. What a test names is not known in the code the test decides about, a `const` as well as a `let`.
4. **Under `try` or `catch`**, a failure that becomes an error value is no compile error.
5. Whatever a contract calls is worked out by the development interpreter once the program is checked, with a step limit, as for the standard library's `require`s.

## Consequences

- A program that reached such a line only in a branch that never ran, with a `const` the branch's test names, now compiles.
- A test of a panic passes the value through a parameter.
- Still found only while running: a key missing from a known dict, an invariant that reads `self`, and a contract that reads a part of a value that isn't known whole, such as the length of a list with an unknown item. Built on 2026-12-16: those three are compile errors too (1.8, 7.7).

## Alternatives considered

- **A warning:** the line can't work, so there is nothing to allow.
- **Running whole functions while compiling:** it would find more, at a cost in build time nobody could predict.
