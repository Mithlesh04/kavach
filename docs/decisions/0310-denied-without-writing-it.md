# 0310. `Denied` without writing it

- **Status:** Accepted (a maintainer, 2026-12-16)
- **Date:** 2026-12-16
- **Changes:** spec [8.2](../spec/08-capabilities-and-agents/02-declaring-capabilities.md), which asked every capability method to declare an error union with `Denied(reason: String)`

## Context

Any capability call can be refused: by a `limit`, by a person, or because nothing implements the capability here. The caller must handle that. Until now the program had to write the refusal itself: each error union needed the variant `Denied(reason: String)`, and a method with no error of its own needed a union only for it. It was the same line in every capability, and a compile error for everyone who didn't know it.

## Decision

1. **A union that a capability's method fails with has the variant `Denied(reason: String)`.** The compiler adds it when the union doesn't write it. From then on it is a variant like any other: `match` must cover it, `try` passes it on, and the audit log, durable replays and generated tests see it.
2. **A method that declares no error fails with the built-in `CapabilityError`,** whose only variant is `Denied(reason: String)`. Its call still needs `try`, `catch` or `match`.
3. **The union must be of the capability's own package,** in any of its files. A union of the standard library or of another package gets nothing added, and is an error there unless it has the variant itself: its own `match`es can't know of a variant another package adds.

## Consequences

- A capability needs only its real errors, or none. An unhandled call is still a compile error, so the safety rule is the same.
- The variant is there everywhere the union is used, also where a function that calls no capability fails with it. A `match` there must cover it. The error says which capability it comes from.
- A union without fields that becomes a capability's error is no longer an enum (2.6).
- Programs that write `Denied(reason: String)` work as before.
- A program with such a capability has its names resolved twice, once to find the unions and once with the variant in them.

## Alternatives considered

- **`PaymentError | Denied` at the call,** an inline union with a built-in error `Denied`. A `match` can't name a member's variants there, so every caller would need a `match` in a `match`, and `try` in a function with `! PaymentError` would not compile. Code that handles the refusal would grow, not shrink.
- **A refusal as a panic.** The caller could forget it, which is the one thing the rule prevents.
- **Keeping the variant written by hand.** It shows the refusal to a reader of the union, but costs a line in every capability and teaches nothing the error message can't.
