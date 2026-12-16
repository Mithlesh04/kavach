# catch

`call catch value` or `call catch e => handler` handles the call's own error here: it gives a value, or leaves with `return`, `break` or `continue`. Spec [5.3](../../../../docs/spec/05-errors.md#53-catch-handle-the-error-here).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-text-default](basic-text-default.kav) | basic | positive | a default value when the call fails |
| [forms-handler-matches-each-variant](forms-handler-matches-each-variant.kav) | forms | positive | a handler that matches on the error |
| [forms-fallback-inside-a-handler](forms-fallback-inside-a-handler.kav) | forms | positive | a chain of fallbacks |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 12 rows | the default as a literal, a negative literal, a `const`, a `let`, arithmetic, a call, a list item, the error's field, `_`, a handler block, a caught call, an `if` |
| [types.matrix.toml](types.matrix.toml) | types | positive; matrix, pairwise | every built-in type (values.toml) × the call succeeds or fails × a value, `_ =>`, a handler block, a `match` on the error |
| [types-none-makes-an-optional.cases.toml](types-none-makes-an-optional.cases.toml) | types | positive, 5 rows | `catch none` alone, before `??`, read by `if let`, in a block, for some errors only |
| [types-a-chain-of-any-type.matrix.toml](types-a-chain-of-any-type.matrix.toml) | types | positive; matrix, pairwise | every built-in type asked for in two places, with a value to fall back on |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 10 rows | in a template, a list, parentheses, around arithmetic, an `if` condition, a `match` subject, another catch's value and handler, an argument, a loop |
| [nest-try-in-the-argument-leaves-the-function](nest-try-in-the-argument-leaves-the-function.kav) | nest | positive | a call's `catch` handles its own error, not a failed `try` in its argument |
| [nest-catch-covers-the-whole-sum](nest-catch-covers-the-whole-sum.kav) | nest | positive | `count(p) + 1 catch 0` is `(count(p) + 1) catch 0` |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 5 rows | the caught value feeds `len`, `map` and `join`, an item and `upper`; a `map` that passes a lambda's error on |
| [places-module-constant](places-module-constant.kav) | places | positive | catch gives a module constant its value |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | catch inside a lambda given to `map` |
| [places-in-a-test-block](places-in-a-test-block.kav) | places | positive | catch inside a test block |
| [mix-retry-with-half-the-size](mix-retry-with-half-the-size.kav) | mix | positive | a handler that calls again with a smaller size |
| [misuse-handler-gives-another-type](misuse-handler-gives-another-type.kav) | misuse | negative | a default of the wrong type |
| [misuse-a-fallback-that-can-fail](misuse-a-fallback-that-can-fail.kav) | misuse | negative | a second `catch` after a fallback that can fail: the fallback needs its own, in parentheses |
| [misuse-on-a-call-that-cannot-fail](misuse-on-a-call-that-cannot-fail.kav) | misuse | warning | catch on a call that can't fail |
| [fails-does-not-catch-a-panic](fails-does-not-catch-a-panic.kav) | fails | failure | a failed require still panics under catch |
| [recipes-add-up-typed-quantities](recipes-add-up-typed-quantities.kav) | recipes | positive | add up typed quantities, skipping fields that are no number |
| [catch-with-handler](../../../conformance/05-errors/catch-with-handler.kav) | forms | conformance | a handler block |
| [catch-handler-can-leave](../../../conformance/05-errors/catch-handler-can-leave.kav) | forms | conformance | a handler that returns, breaks or continues |
| [a-catch-handler-changes-the-variables-around-it](../../../conformance/05-errors/a-catch-handler-changes-the-variables-around-it.kav) | places | conformance | a handler in a loop changes outer variables |
| [a-catch-name-is-only-inside-its-handler](../../../conformance/05-errors/a-catch-name-is-only-inside-its-handler.kav) | misuse | conformance | the error's name after its handler |
| [misuse-a-chain-that-is-not-finished.cases.toml](misuse-a-chain-that-is-not-finished.cases.toml) | misuse | negative, 4 rows | a last call that can fail; a fallback of another type; `none` where an `Int` is needed |
| [misuse-a-catch-with-nothing-to-do.cases.toml](misuse-a-catch-with-nothing-to-do.cases.toml) | misuse | warning, 3 rows | a `catch` after a value, after a call that can't fail, after a `try` |
| [an-unused-catch-name-warns](../../../conformance/05-errors/an-unused-catch-name-warns.kav) | edges | conformance | an unused error name warns |
| [layout.matrix.toml](layout.matrix.toml) | layout | positive, matrix | a fallback of every type of values.toml × 7 layouts (one line, a handler block, arguments over lines, `catch` on the next line inside parentheses, a `match` handler, comments, a block comment over lines), pairwise |
| [layout-catch-starts-a-line](layout-catch-starts-a-line.kav) | layout | negative | `catch` at the start of the next line doesn't continue the call (1.1) |
| [layout-a-chain-over-lines](layout-a-chain-over-lines.kav) | layout | positive | a chain inside parentheses, one thing to try on each line, comments beside them |
| n/a | stages | | `catch` handles error values, the same at every stage, and a panic stays a panic at every stage ([fails-does-not-catch-a-panic](fails-does-not-catch-a-panic.kav)) |
| [mix-combo-error-shapes-by-handler.matrix.toml](mix-combo-error-shapes-by-handler.matrix.toml) | mix | positive; matrix, pairwise | 7 error shapes (variants, a record, `Int`, `String`, `Error` from a message or holding a variant) × 7 handlers (a default, `_ =>`, a template, `continue`, a match into an optional, failing again with another error, `try` into `Error`) |
| [mix-combo-built-in-errors.cases.toml](mix-combo-built-in-errors.cases.toml) | mix | positive, 9 rows | `ParseError` of `Int`, `Bool`, `Char` and `Int8`; `SizeError` of `UInt8`; `MemoryError` caught, passed on and left unhandled; a `ParseError` with `context` |
| [mix-combo-control-flow-and-optionals.cases.toml](mix-combo-control-flow-and-optionals.cases.toml) | mix | positive, 12 rows | handlers that `break`, `continue`, `return`, leave only the inner loop; in a `while`, match arms, beside guarded `ok` arms; `catch none` into `if let` and `??`; `try … ?? 0`; in a template and a lambda |
| [mix-combo-handler-patterns.cases.toml](mix-combo-handler-patterns.cases.toml) | mix | positive, 3 rows | a union of two error types matched by type patterns, by variant with a guard and `size: _`, and by type and variant after `try` into `Error` |
| [mix-a-chain-of-fallbacks.cases.toml](mix-a-chain-of-fallbacks.cases.toml) | mix | positive, 9 rows | `a catch b catch c`: handlers that name the error, `return`, `continue`, `break`, `none`, `??`, a lambda, a template, a task |
| [recipes-import-rows-and-skip-bad-ones](recipes-import-rows-and-skip-bad-ones.kav) | recipes | positive | import order rows, report and skip each bad one, add up the rest |
| [recipes-a-setting-from-three-places](recipes-a-setting-from-three-places.kav) | recipes | positive | the person's settings, then the team's, then a default |
| [recipes-say-why-every-try-failed](recipes-say-why-every-try-failed.kav) | recipes | positive | two mirrors tried; one error tells what each said |
