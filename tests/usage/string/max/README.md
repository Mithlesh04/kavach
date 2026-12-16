# string.max

`String<max: n>`: text of at most `n` bytes of UTF-8, `n` from 0 to 4,294,967,294, written as a literal, a constant or a number parameter (2.9). It is a `String` wherever one is read, and has a `String`'s methods. Any `String` may be given to one, with `=` or `+=`, as an argument, a field or a result: text longer than `n` bytes panics, `text of 16 bytes doesn't fit String<max: 12>`, and a text literal longer than `n` bytes is a compile error. `is_full()` says whether it holds `n` bytes. A `let` with no written type drops the limit; a `const` keeps it. A `String<max: n>` goes where a `String<max: m>` is, checked unless `n` is at most `m`. Spec [2.1](../../../../docs/spec/02-types/01-built-in-types.md), on a board [10.19](../../../../docs/spec/10-modules-and-packages/19-boards.md).

Conformance: [a-text-literal-longer-than-max-is-an-error](../../../conformance/02-types/a-text-literal-longer-than-max-is-an-error.kav), [text-given-to-a-limited-parameter-is-checked](../../../conformance/02-types/text-given-to-a-limited-parameter-is-checked.kav), [text-past-its-max-panics](../../../conformance/02-types/text-past-its-max-panics.kav), [text-with-a-limit-is-a-string-where-read](../../../conformance/02-types/text-with-a-limit-is-a-string-where-read.kav), [text-with-a-limit-is-full-at-max-bytes](../../../conformance/02-types/text-with-a-limit-is-full-at-max-bytes.kav). Their programs, the spec's own examples, are not copied here.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-append-and-print](basic-append-and-print.kav) | basic | positive | `+=` adds to it; it prints, and `len` and `is_full` read it |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 7 rows | the limit as a literal on a `let` and a `const`, in hexadecimal, with `_`, as a module constant, as a number parameter worked out or written at the call |
| n/a | layout | | made by the tool from the other cases; no line break changes what it means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 9 rows | a literal, a template, a plain variable, `+`, a call's result, a slice, a method's result, a smaller limit, `String(42)` |
| [inputs-a-number-from-the-text.cases.toml](inputs-a-number-from-the-text.cases.toml) | inputs | positive, 5 rows | `n` of a generic function from a literal's bytes, or the limit of a const, a let or a field |
| [types.cases.toml](types.cases.toml) | types | positive, 9 rows | as a parameter, result, record field, optional, list item, dict value, tuple item, union payload, generic argument |
| [types-string-methods.cases.toml](types-string-methods.cases.toml) | types | positive, 26 rows | every `String` method on a full `String<max: 12>` of mixed scripts: `len` counts characters, the limit bytes; `repeat`, `pad_left` and `+` give plain text |
| [types-let-drops-const-keeps](types-let-drops-const-keeps.kav) | types | positive | a `let` copy grows past the limit with no panic; a `const` keeps `is_full` |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 5 rows | as a `String` argument, in a template, in an `if`, joined with itself, in arithmetic through `len` |
| [chain-methods-back-into-the-limit](chain-methods-back-into-the-limit.kav) | chain | positive | `trim().upper().replace(…)` given back to it |
| [places.cases.toml](places.cases.toml) | places | positive, 6 rows | a module constant, a `for` loop, a lambda's block, `match` arms, a spawned task, a record method |
| [places-test-block](places-test-block.kav) | places | positive | a function giving one back, checked in a `test` block |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 8 rows | an error function with `try`, an optional with `if let`, a `while` until full, a list matched with a guard, a channel between tasks, a closure, `with`, a dict read with `??` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 12 rows | `max: 0`, `max: 1`, 2-, 3- and 4-byte characters at the edge and one byte short, mixed scripts, a tab, the largest limit |
| [misuse-literal-too-long.cases.toml](misuse-literal-too-long.cases.toml) | misuse | negative, 5 rows | a literal past the limit, multi-byte text too |
| [misuse-limit-out-of-range.cases.toml](misuse-limit-out-of-range.cases.toml) | misuse | negative, 2 rows | a limit of 4,294,967,295 or below 0 |
| [misuse-is-full-on-a-let-copy](misuse-is-full-on-a-let-copy.kav) | misuse | negative | a `let` copy is a plain `String`, with no `is_full` |
| [misuse-a-number-given](misuse-a-number-given.kav) | misuse | negative | a number is not text: convert it with `String` |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 14 rows | the panic with its length, for `=`, `+=`, an argument, a field, a result, a larger limit into a smaller one, multi-byte text, `max: 0`, `pad_left` and `repeat` results, a number parameter |
| [recipes-wrap-words-into-short-lines](recipes-wrap-words-into-short-lines.kav) | recipes | positive | words wrapped into lines of 12 bytes |
| [recipes-sensor-labels](recipes-sensor-labels.kav) | recipes | positive | names in record fields, labels written into a result |
| [recipes-clip-text-to-fit](recipes-clip-text-to-fit.kav) | recipes | positive | text cut a character at a time until its bytes fit |
| [stages-literal-checked-while-compiling](stages-literal-checked-while-compiling.kav) | stages | negative | a literal argument past the limit is a compile error |
| [stages-worked-out-checked-while-running](stages-worked-out-checked-while-running.kav) | stages | failure | the same text joined while running panics |

## Not covered

The spec doesn't say, so there is no case:

- The 13.6 code for a limit that is a value known only while running (`String<max: count>` for a `let count`): 2.9 makes it a compile error, and 13.6 names no code for it.
- Whether text worked out from known values that always panics when given (`let line: String<max: 4> = "ab"`, then `line += "cde"`) is a compile error, as 7.7 makes other known panics; 2.1's own example shows a panic, so every `fails` case works its text out through a parameter.
- Whether a generic function given a `String<max: n>` gives back the limited type, so its result has `is_full`.
- `n` worked out from a text literal's length at a call (`room("AB")`), as 2.9 does for a list literal.
