# 0295. Text of one character is a Char where one is expected

- **Status:** Accepted (a maintainer, 2026-12-16)
- **Date:** 2026-12-16
- **Changes:** spec [2.1](../spec/02-types/01-built-in-types.md#21-built-in-types)

## Context

`s[0]` gives a `Char`, so `s[0] == "h"` was a compile error: the program had to write `'h'`. People who come from JavaScript or Python, and AI models, write `"h"` every time. The compiler knew what was meant, and said so.

## Decision

1. A string literal of exactly one character, with no `{…}` filled in, is a `Char` where a `Char` (or a `Char?`) is expected.
2. The checker decides it from what is written. The program then holds the `Char`, so both engines run `"h"` as `'h'`.
3. One character is one code point, as everywhere in Kavach (2.1). Text that looks like one character but is several is an error that lists them.
4. A value of type `String` doesn't fit, even a `const` that holds one character.

## Consequences

- `s[0] == "h"`, `s.pad_left(3, "0")`, `match c { "a" => … }` and `["a", "b"]` as a `[Char]` compile.
- `'h'` stays the way to write a `Char` where nothing expects one: `const c = 'h'`.
- `kavach fmt` leaves either form as it is written.

## Alternatives considered

- **Keep the error:** one way to write it, but a mistake nearly everyone makes, whose fix adds nothing.
- **A `Char` and a `String` that compare with each other:** `s[0] == name` would be quietly `false` for every name longer than one character, the mistake a type checker is for.
- **No `Char` type, only text of length 1, as JavaScript and Python have:** then `s[0]` allocates, and `c >= 'a'` and `Int(c)` need a check while the program runs.
