# panic

`panic(message)` stops the current task: a bug, not an expected failure. A panic in the main task prints `panic: <message>` and ends the program with code 101. Only a task contains a panic; `catch` never does. Spec [5.6](../../../../docs/spec/05-errors.md#56-panics), [5.8](../../../../docs/spec/05-errors.md#58-when-a-program-stops).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-stops-the-program](basic-stops-the-program.kav) | basic | failure | nothing after a panic runs, and the exit code is 101 |
| [forms-in-a-match-arm-that-gives-a-value](forms-in-a-match-arm-that-gives-a-value.kav) | forms | failure | panic where a value is expected |
| [inputs.cases.toml](inputs.cases.toml) | inputs | failure, 9 rows | the message from a literal, a template, a `const`, a `let`, a call, joined text, a method, an `if`, a field |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix, pairwise | panic where a value of every type in values.toml is expected: an `else` branch, a `match` arm, its own line before the value |
| [nest.cases.toml](nest.cases.toml) | nest | failure, 6 rows | in an `if` in an `if`, a `match` arm in a loop, a `catch` handler, a `provide` block, three calls deep, a lambda in a lambda |
| n/a | chain | | panic gives no value and never returns (5.6), so nothing can follow it |
| [places-in-a-module-constant](places-in-a-module-constant.kav) | places | failure | a panic before `main` starts |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | failure | a panic inside a lambda |
| [places-in-a-test-block](places-in-a-test-block.kav) | places | failure | a panic fails its test |
| [misuse-catch-does-not-stop-a-panic](misuse-catch-does-not-stop-a-panic.kav) | misuse | warning | catch around a call that panics |
| [edges-message-in-another-script](edges-message-in-another-script.kav) | edges | failure | a message in Japanese |
| n/a | fails | | every case above but types is a panic while running, checked for its message and code 101; the panic a task contains is the conformance test linked under mix |
| [recipes-one-panel-fails-alone](recipes-one-panel-fails-alone.kav) | recipes | positive | each panel drawn in its own task, so one panic stops only that panel |
| [explicit-panic](../../../conformance/05-errors/explicit-panic.kav) | basic | conformance | panic with a message |
| [panic-exits-with-101](../../../conformance/05-errors/panic-exits-with-101.kav) | basic | conformance | the exit code |
| [panic-with-a-computed-message](../../../conformance/05-errors/panic-with-a-computed-message.kav) | forms | conformance | a message worked out while running |
| [a-task-contains-a-panic](../../../conformance/05-errors/a-task-contains-a-panic.kav) | mix | conformance | a panic in a task, given by `.wait()` as an error |
| [a-panic-in-the-library-points-at-the-call](../../../conformance/05-errors/a-panic-in-the-library-points-at-the-call.kav) | edges | conformance | where a panic in the library points |
| [stages-test-finds-the-panic](stages-test-finds-the-panic.kav) | stages | positive; failure under test | never reached with main's list; `kavach test` tries the empty list |
| [stages-unread-module-constant-never-panics](stages-unread-module-constant-never-panics.kav) | stages | warning | a module constant nothing reads warns as unused at `check` and is left out, so its panic never happens |
| n/a | layout | | made by the tool from other cases |
| [mix-combo-each-panic-at-each-depth.matrix.toml](mix-combo-each-panic-at-each-depth.matrix.toml) | mix | failure; matrix, pairwise | 13 panics of 5.6 (index, text index, overflow, division, remainder, power, shift, minus, conversion, a full list, a missing dict key, `?? panic`, `panic`) × 10 ways in (1, 2, 3, 5 calls deep, a lambda, a closure, a method, a generic, a function value, a `for`) |
| [mix-combo-each-panic-in-a-task.matrix.toml](mix-combo-each-panic-in-a-task.matrix.toml) | mix | positive; matrix, pairwise | 6 panics × a spawned call, a spawned block, a task in a task, `within`, `.timeout`: the wait gives an error and `main` goes on |
| [mix-combo-known-panics-refused.cases.toml](mix-combo-known-panics-refused.cases.toml) | mix | negative, 13 rows | panics with known values are `always-fails` compile errors: `/ 0`, `% 0`, an index, an overflow, `Int8(300)`, a minus, a shift, `unwrap` of `none`, a `let` raised, `for` over a known range, a broken `require` of the program and of `std.math` |
| [mix-combo-unwrap-warns-then-panics](mix-combo-unwrap-warns-then-panics.kav) | mix | warning, failure | `unwrap` outside a test warns, gives the value, then panics on `none` |
| [mix-combo-stack-overflow-in-a-task](mix-combo-stack-overflow-in-a-task.kav) | mix | positive | a recursion past the stack in a task stops only that task |
| [edges-combo-error-instead-of-panic.cases.toml](edges-combo-error-instead-of-panic.cases.toml) | edges | positive, 8 rows | the same bad values under `try` or `catch`, or through `checked_add`, `checked_div` and `get`, give a `SizeError`, a `MemoryError` or `none` instead of a panic |
