# 0307. `catch` groups to the right

- **Status:** Accepted
- **Date:** 2026-12-16
- **Changes:** spec [5.3](../spec/05-errors.md#53-catch-handle-the-error-here), [1.8](../spec/01-basics/08-operators.md)

## Context

A program that has a second thing to try, and a value to fall back on, writes:

```kavach
const n = primary() catch backup() catch 0
```

People read it as a list: try `primary`, then `backup`, then use `0`. Kavach read it as `(primary() catch backup()) catch 0`. There nothing handled `backup`'s error, and the last `catch` never had anything to do. So the line was an error when `backup` can fail, and a warning when it can't. No program could use that reading.

## Decision

`a catch b catch c` is `a catch (b catch c)`. If `a` fails, `b` is tried; if `b` fails, `c` is the value. A `catch` handles the error of what stands right before it, up to the `catch` before that.

The rest of 5.3 stays as it is: `b` and `c` each give the type `a` gives, or leave.

## Consequences

- The line above does what it says, with no parentheses.
- It groups as `a ?? b ?? c` does (1.8), where the first value present wins.
- `a() catch e => b() catch 0` already read this way, as a handler with a name runs to the end of the expression. Both forms now agree.
- No program that worked changes its meaning: parentheses say the same as before, and without them the second `catch` did nothing.

## Alternatives considered

- **Keep grouping to the left, and say in the error to add parentheses.** Rejected: the only useful reading is the other one, so the compiler would ask for something it already knows.
- **Let the last `catch` handle both `a` and `b`,** as one handler for the whole line. Rejected: `a`'s error is handled already, by `b`.
- **A list of things to try** (`first_of(a, b, 0)`). Rejected: a new form for what two `catch`es say.
