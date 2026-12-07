# panic

`panic(message)` stops the current task: a bug, not an expected failure. A panic in the main task prints `panic: <message>` and ends the program with code 101. Only a task contains a panic; `catch` never does. Spec [5.6](../../../../docs/spec/05-errors.md#56-panics), [5.8](../../../../docs/spec/05-errors.md#58-when-a-program-stops).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-stops-the-program](basic-stops-the-program.kav) | basic | failure | nothing after a panic runs, and the exit code is 101 |
| [forms-in-a-match-arm-that-gives-a-value](forms-in-a-match-arm-that-gives-a-value.kav) | forms | failure | panic where a value is expected |
| [places-in-a-module-constant](places-in-a-module-constant.kav) | places | failure | a panic before `main` starts |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | failure | a panic inside a lambda |
| [places-in-a-test-block](places-in-a-test-block.kav) | places | failure | a panic fails its test |
| [misuse-catch-does-not-stop-a-panic](misuse-catch-does-not-stop-a-panic.kav) | misuse | warning | catch around a call that panics |
| [edges-message-in-another-script](edges-message-in-another-script.kav) | edges | failure | a message in Devanagari |
| [recipes-one-panel-fails-alone](recipes-one-panel-fails-alone.kav) | recipes | positive | each panel drawn in its own task, so one panic stops only that panel |
| [explicit-panic](../../../conformance/05-errors/explicit-panic.kav) | basic | conformance | panic with a message |
| [panic-exits-with-101](../../../conformance/05-errors/panic-exits-with-101.kav) | basic | conformance | the exit code |
| [panic-with-a-computed-message](../../../conformance/05-errors/panic-with-a-computed-message.kav) | forms | conformance | a message worked out while running |
| [a-task-contains-a-panic](../../../conformance/05-errors/a-task-contains-a-panic.kav) | mix | conformance | a panic in a task, given by `.wait()` as an error |
| [a-panic-in-the-library-points-at-the-call](../../../conformance/05-errors/a-panic-in-the-library-points-at-the-call.kav) | edges | conformance | where a panic in the library points |
| [stages-test-finds-the-panic](stages-test-finds-the-panic.kav) | stages | positive; failure under test | never reached with main's list; `kavach test` tries the empty list |
| [stages-unread-module-constant-never-panics](stages-unread-module-constant-never-panics.kav) | stages | warning | a module constant nothing reads warns as unused at `check` and is left out, so its panic never happens |
| n/a | layout | | made by the tool from other cases |
