# 0293. A panic prints the calls that led to it

- **Status:** Proposed
- **Date:** 2026-12-16
- **Changes:** spec [5.6 and 5.8](../spec/05-errors.md#56-panics)

## Context

A panic printed one place: `at shop.kav:3`. When `price` is called from ten places, that line doesn't say which call passed the wrong value. An error passed on with `try` already lists its steps (5.8).

## Decision

1. `kavach run` prints, under a panic's place, one `  at <file>:<line>` line for each call that led there, innermost first: the form of the error trace.
2. Only places are printed, never a value: an argument may hold a secret (8.7).
3. Of more than 20 calls, the 10 innermost and the 10 outermost are shown, with the number left out between them.
4. The interpreter notes a call only when a panic leaves it, so a program that doesn't panic runs as fast as before.
5. Native code prints the panic's own place only, for now.

## Consequences

- `kavach run` prints more lines than native code for the same panic. The message and the first place are the same in both, and the exit code too.
- The list of functions in a crash report (14.30) doesn't change.

## Alternatives considered

- **The names of the functions too, as `at shop.kav:6, in total`:** longer lines, in another form than the error trace's, for a name that the line shown leads to.
- **The values of the arguments, as some Python tools show:** one of them may be a password.
- **Every call:** a stack overflow would print 45,000 lines.
- **Native code as well:** what it would take:
  - `kavach build` finds the functions on the stack already, for crash reports (14.30), with a table of each function's start. A line for each call needs a table of the place after every call too: one entry of about 8 bytes for each call in the program, left out of a program built without it (decision [0024](0024-pay-only-for-what-you-use.md)). It costs no time until a panic. A call that was inlined has no frame, so it would be missing.
  - `kavach run --native` has no such table yet. It could keep the calls as the error trace does, when a call returns by a panic, but a panic in the main task ends the program without unwinding.
