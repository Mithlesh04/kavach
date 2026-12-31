# 11. Testing

Conformance tests for spec chapter [11. Testing](../../../docs/spec/11-testing/README.md): the generated tests `kavach test` runs. Format: [../README.md](../README.md).

| Spec | Test | Rule | Expects |
|---|---|---|---|
| 11.2 | [panics-are-found.kav](panics-are-found.kav) | Every function is called with generated arguments; a panic is a failure. | tests fail |
| 11.5 | [capability-errors-are-tried.kav](capability-errors-are-tried.kav) | The program's own capabilities are faked: a call gives a generated value or a declared error, so error paths are tried. | tests fail |
| 11.5 | [capability-fakes-run-the-success-path.kav](capability-fakes-run-the-success-path.kav) | A function that handles every error of a faked capability passes. | tests pass |
| 11.5, 10.13 | [env-fake-stays-the-same-in-a-case.kav](env-fake-stays-the-same-in-a-case.kav) | In a generated test, `Env` is faked: each variable is not set or set to generated text, the same for the rest of the case. | tests pass |
| 11.8, 10.13 | [a-tests-environment-is-empty.kav](a-tests-environment-is-empty.kav) | A `test` block that says nothing of `Env` sees an empty environment, and the error of `env` says how to set a variable. | tests pass |
| 11.8, 10.13 | [a-test-may-set-its-own-variables.kav](a-test-may-set-its-own-variables.kav) | `with Env = fake(vars: {...})` sets variables for one `test` block; any other isn't set. | tests pass |
| 11.8 | [env-fake-takes-only-vars.kav](env-fake-takes-only-vars.kav) | `Env`'s fake takes only `vars:`, text by name. | compile error |
| 11.8, 10.13 | [a-test-may-ask-for-the-real-environment.kav](a-test-may-ask-for-the-real-environment.kav) | `with Env = real` gives a `test` block the real environment. | tests pass |
| 11.5 | [fs-fake-is-in-memory.kav](fs-fake-is-in-memory.kav) | In a generated test, `Fs` is a file system in memory: what a case writes, it reads back, and nothing reaches the disk. | tests pass |
| 11.5 | [fs-fake-disk-can-be-full.kav](fs-fake-disk-can-be-full.kav) | In a generated test, the fake disk is full for some paths, so code that can't handle a failed save is found. | tests fail |
| 11.5 | [net-fake-never-reaches-the-network.kav](net-fake-never-reaches-the-network.kav) | In a generated test, `Net` never reaches the network: a connection fails with `Refused` or `TimedOut`, or reaches a fake server that answers HTTP with HTTP. | tests pass |
| 11.5 | [clock-fake-starts-at-a-fixed-time.kav](clock-fake-starts-at-a-fixed-time.kav) | In a generated test, the clock starts at 2026-01-01 00:00 UTC, and `sleep` moves it forward at once. | tests pass |
| 11.5 | [clock-fake-moves-with-every.kav](clock-fake-moves-with-every.kav) | In a generated test, each round of `time.every` moves the clock forward at once, as `sleep` does. | tests pass |
| 11.2 | [require-filters-inputs.kav](require-filters-inputs.kav) | Generated arguments that break a `require` are not used. | tests pass |
| 11.2 | [require-that-panics-filters-inputs.kav](require-that-panics-filters-inputs.kav) | Generated arguments that make a `require` itself panic, as an overflow in it does, are not used. | tests pass |
| 11.2 | [errors-are-not-failures.kav](errors-are-not-failures.kav) | Returning a declared error is not a failure. | tests pass |
| 11.2, 10.7 | [examples-reaching-c-are-not-run/](examples-reaching-c-are-not-run/src/main.kav) | An `example` whose call reaches C runs in native code; where none can be built, it is listed as not run, and it doesn't fail the tests. | tests pass |
| 11.2 | [ensure-is-checked.kav](ensure-is-checked.kav) | Every result of a generated call must meet `ensure`. | tests fail |
| 11.2 | [generic-code-is-tested-with-built-in-types.kav](generic-code-is-tested-with-built-in-types.kav) | Generic code is tested with built-in types that meet its type parameters' bounds, so a broken `ensure` in it is found. | tests fail |
| 11.3 | [invariants-guide-generation.kav](invariants-guide-generation.kav) | Generated records never break their invariants. | tests pass |
| 11.3 | [sample-makes-values.kav](sample-makes-values.kav) | A type that implements `Sample` gets its generated values from its own `sample`. | tests pass |
| 11.3, 11.2 | [a-sample-may-break-its-invariant.kav](a-sample-may-break-its-invariant.kav) | A `sample` that makes a value breaking the type's invariant doesn't fail the run: the value is not used, and `sample` is called again. | tests pass |
| 11.9 | [endless-loops-are-too-slow.kav](endless-loops-are-too-slow.kav) | A call that doesn't finish within its time budget, and doesn't panic, is listed as too slow for the budget, not a failure. | tests pass |
| 11.2 | [bytes-are-generated.kav](bytes-are-generated.kav) | Functions that take `Bytes` get generated `Bytes` arguments. | tests pass |
| 11.2 | [float32-is-generated.kav](float32-is-generated.kav) | Functions that take `Float32` get generated `Float32` arguments, floats of that type. | tests pass |
| 11.2 | [bigints-are-generated.kav](bigints-are-generated.kav) | Functions that take a `BigInt` get generated `BigInt` arguments, which compare with other `BigInt`s. | tests pass |
| 11.5 | [clipboard-fake-starts-empty.kav](clipboard-fake-starts-empty.kav) | In a generated test, the clipboard is a fake in memory: it starts empty, and what is written is read back. | tests pass |
| 11.5, 14.17 | [clipboard-fake-holds-a-picture.kav](clipboard-fake-holds-a-picture.kav) | In a generated test, the clipboard's fake holds a picture too: a picture written is read back with its size and pixels. | tests pass |
| 11.5, 14.17 | [clipboard-fake-holds-html.kav](clipboard-fake-holds-html.kav) | In a generated test, the clipboard's fake holds HTML with its text: `read_html` gives back the HTML, and `read_text` the text. | tests pass |
| 11.5 | [clock-fake-moves-with-after.kav](clock-fake-moves-with-after.kav) | In a generated test, `time.after` moves the clock forward at once, as `sleep` does. | tests pass |
| 11.8 | [tests-use-nothing-unless-given.kav](tests-use-nothing-unless-given.kav) | A `test` block runs with no capabilities unless given some: the file system, the network or the environment need `uses`. | compile error |
| 11.8 | [a-failing-assert-shows-both-sides.kav](a-failing-assert-shows-both-sides.kav) | A failing `assert` on a comparison shows both sides: `assertion failed: total == 10 (left: 9, right: 10)`. | panic |
| 11.8, 8.7 | [a-failing-assert-hides-a-secret-side.kav](a-failing-assert-hides-a-secret-side.kav) | A failing `assert` shows a side made from a secret as `<secret>`. | panic |
| 11.8, 11.5 | [a-test-may-ask-for-the-fake-disk.kav](a-test-may-ask-for-the-fake-disk.kav) | `test … uses Fs with Fs = fake` gets an empty file system in memory; nothing it writes reaches the disk. | tests pass |
| 11.8, 11.5, 14.17 | [a-test-block-gets-the-fake-clipboard.kav](a-test-block-gets-the-fake-clipboard.kav) | A `test` block given `Clipboard` gets the fake clipboard without asking: what it writes, it reads back from memory, and the real clipboard is never touched. | tests pass |
| 11.8, 11.5, 14.22.3 | [a-test-block-gets-the-fake-window.kav](a-test-block-gets-the-fake-window.kav) | A `test` block given `Window` gets the fake of `with Window = fake` without asking: two fake monitors, and windows in memory with no events. | tests pass |
| 11.8, 9.2 | [a-test-cancels-the-tasks-it-leaves.kav](a-test-cancels-the-tasks-it-leaves.kav) | A `test` block cancels the tasks it spawned and left running when it ends. | tests pass |
| 11.3, 2.1 | [generated-bits-numbers-reach-their-largest.kav](generated-bits-numbers-reach-their-largest.kav) | A `bits` number's generated values include its largest, so a sum that doesn't fit is found. | tests fail |
| 11.3, 2.1 | [generated-range-numbers-stay-in-their-range.kav](generated-range-numbers-stay-in-their-range.kav) | A range number's generated values are always in its range. | tests pass |
| 11.3, 2.1 | [generated-wide-numbers-reach-their-largest.kav](generated-wide-numbers-reach-their-largest.kav) | A `bits` type wider than 64 bits gets generated values too, its largest among them. | tests fail |
| 11.3, 2.1 | [generated-wide-numbers-next-to-a-contracts-largest.kav](generated-wide-numbers-next-to-a-contracts-largest.kav) | Generated values next to a number in a `require` are only those the type holds, also at the ends of an `Int<bits: 128>`. | tests pass |
| 11.5, 14.22 | [window-fake-loops-end.kav](window-fake-loops-end.kav) | In a generated test, `Window` and `Input` are faked: a window's generated events end in `Closed`, so a loop over them ends, and each `Resized` is the size `size()` reads. | tests pass |
| 11.5, 14.22.3 | [window-fake-shows-nothing.kav](window-fake-shows-nothing.kav) | In a generated test, `window.open` shows nothing: the window has no native handle and sits on the main of two fake monitors. | tests pass |
| 11.5, 14.22.3 | [window-fake-has-two-monitors.kav](window-fake-has-two-monitors.kav) | Under the fake window there are two monitors, each with its work area and refresh rate: the main one's task bar leaves 1040 of its 1080 pixels free. | tests pass |
| 11.5, 11.8 | [window-fake-reads-back-settings.kav](window-fake-reads-back-settings.kav) | On the fake window, what a setter sets, a getter reads back, and a `Resized` or `Moved` event follows each change. | tests pass |
| 11.5, 14.22.4 | [window-fake-preferences-are-generated.kav](window-fake-preferences-are-generated.kav) | In a generated case, the fake `window.preferences()` gives preferences chosen from the case, each in its range, never the machine's. | tests pass |
| 11.5, 11.8, 14.22.4 | [window-fake-gives-fixed-preferences.kav](window-fake-gives-fixed-preferences.kav) | Under `with Window = fake`, `window.preferences()` gives the defaults, the caret, wheel and double click too, and a scripted `PreferencesChanged` comes like any other event. | tests pass |
| 11.5, 14.22.5 | [window-fake-takes-pixels.kav](window-fake-takes-pixels.kav) | In a generated test, `present` on a fake window accepts the pixels and drops them. | tests pass |
| 11.5, 14.22.5 | [window-fake-checks-pixel-sizes.kav](window-fake-checks-pixel-sizes.kav) | Under `kavach test`, `present` still checks its size contract: pixels that aren't `width * height * 4` numbers are a panic, so the test fails. | tests fail |
| 11.5, 14.22.5 | [window-fake-pixels-and-a-screen-dont-mix.kav](window-fake-pixels-and-a-screen-dont-mix.kav) | A window is drawn either by a GPU screen or by `present`, never both: `present` on a fake window with a screen is a panic, so the test fails. | tests fail |
| 11.8, 14.22 | [a-test-may-script-window-events.kav](a-test-may-script-window-events.kav) | `with Window = fake(events: [...])` gives the first window those events, one at each `events()`; then `[]`. | tests pass |
| 11.8, 14.22 | [scripted-input-needs-listening.kav](scripted-input-needs-listening.kav) | A scripted input event before `listen_input()` is lost, as on a real window. | tests pass |
| 11.8 | [only-window-and-system-fakes-take-arguments.kav](only-window-and-system-fakes-take-arguments.kav) | Only `Window`'s, `System`'s, `Ai`'s and `Env`'s fakes take arguments; `Window`'s take `events:` or `frames:`, and `tray:`, `System`'s only `events:`. | compile error |
| 11.8 | [a-test-may-script-frames.kav](a-test-may-script-frames.kav) | `fake(frames: [...])` gives each frame's events together, one frame a call; an empty frame gives `[]`. | tests pass |
| 11.8, 14.26 | [scripted-pad-events-move-the-pads.kav](scripted-pad-events-move-the-pads.kav) | `input.pads()` follows the scripted pad events, lost ones too. | tests pass |
| 11.8 | [frames-and-events-dont-mix.kav](frames-and-events-dont-mix.kav) | A fake `Window` takes `events:` or `frames:`, not both; `frames:` is a list of lists of `Event`s. | compile error |
| 11.8, 11.5 | [ask-in-a-test-gets-generated-answers.kav](ask-in-a-test-gets-generated-answers.kav) | In a `test` block, `ask<T>` gives a generated `T`: no model is called. | tests pass |
| 11.8 | [only-ai-and-env-take-real.kav](only-ai-and-env-take-real.kav) | Only `Ai` and `Env` take `real`, and no other capability can be given it. | compile error |
| 11.8 | [a-test-asking-a-real-model-is-skipped.kav](a-test-asking-a-real-model-is-skipped.kav) | Without `--real-ai`, a `test` block with `with Ai = real` is skipped: nothing in it runs, and it doesn't fail the run. | tests pass |
| 11.5, 14.24.1 | [a-test-draws-into-a-canvas.kav](a-test-draws-into-a-canvas.kav) | A test draws into a canvas with a pipeline and reads its pixels back; no window is needed. | tests pass |
| 11.5, 15.3 | [a-test-block-may-make-a-pipeline.kav](a-test-block-may-make-a-pipeline.kav) | Under `kavach test`, a pipeline made only in a `test` block or a method draws, as one made in a function does. | tests pass |
| 11.8 | [a-test-that-returns-has-passed.kav](a-test-that-returns-has-passed.kav) | `return` ends a test early, and the test has passed. | tests pass |
| 11.9, 5.10 | [a-tensor-past-1-gb-fails-under-test.kav](a-tensor-past-1-gb-fails-under-test.kav) | Under `kavach test`, a tensor whose numbers would take more than 1 GB fails with a `MemoryError` at once, however much memory the machine has. | tests pass |
| 11.8 | [ai-fake-gives-scripted-answers.kav](ai-fake-gives-scripted-answers.kav) | `with Ai = fake(answers: [...])` gives each `ask` the next answer; an `AiError` answer makes its `ask` fail. | tests pass |
| 2.12, 11.8 | [ai-fake-answers-keep-their-json-names.kav](ai-fake-answers-keep-their-json-names.kav) | A scripted answer whose type has JSON names fits its `ask`. | tests pass |
| 11.8 | [ai-fake-answers-run-out.kav](ai-fake-answers-run-out.kav) | An `ask` after the last scripted answer is a panic. | tests fail |
| 11.8 | [approvals-are-answered-in-order.kav](approvals-are-answered-in-order.kav) | `approvals: [yes, no]` answers approval requests in order; `no` refuses the call with `Denied`. | tests pass |
| 11.8, 9.6 | [a-tests-scripts-reach-its-tasks.kav](a-tests-scripts-reach-its-tasks.kav) | A `test` block's scripted answers and approvals are its tasks' too, also under `.timeout` and `within`. | tests pass |
| 11.8 | [one-with-gives-several-fakes.kav](one-with-gives-several-fakes.kav) | One `with` gives several capabilities, separated by commas: fakes, scripted ones and the test's own implementations. | tests pass |
| 8.4, 2.9, 11.8 | [an-ask-in-a-generic-function-answers-its-type.kav](an-ask-in-a-generic-function-answers-its-type.kav) | `ask<T>` in a generic function answers with the type the call gives `T`, with its limits. | tests pass |
| 11.8 | [approvals-that-run-out-fail-the-test.kav](approvals-that-run-out-fail-the-test.kav) | A request after the last scripted approval is a panic, and the test fails even when the call's error is caught. | tests fail |
| 11.8 | [approvals-left-unused-fail-the-test.kav](approvals-left-unused-fail-the-test.kav) | A test that ends with scripted approvals left fails. | tests fail |
| 8.2, 11.5, 11.6, 11.8 | [a-capabilitys-body-never-runs-in-a-test.kav](a-capabilitys-body-never-runs-in-a-test.kav) | `kavach test` never runs a capability's own body: generated cases and scenarios get fake answers, and in a `test` block the call is refused, unless the test gives the agent an implementation. | test passes |
| 11.8 | [ai-fake-answers-must-fit.kav](ai-fake-answers-must-fit.kav) | A scripted answer that isn't a valid `T` of its `ask` is a panic. | tests fail |
| 11.8 | [ai-fake-takes-only-answers.kav](ai-fake-takes-only-answers.kav) | `Ai`'s fake takes only `answers:`, a list written in the test. | compile error |
| 11.6 | [agents-are-explored.kav](agents-are-explored.kav) | Each agent's handlers get generated events; a handler that panics fails the run. | tests fail |
| 11.6 | [explored-events-reach-rule-edges.kav](explored-events-reach-rule-edges.kav) | Exploring tries the numbers next to those in an agent's `limit` and `approve` conditions, so a rule's edge is reached. | tests fail |
| 11.6, 8.3 | [explored-approvals-time-out.kav](explored-approvals-time-out.kav) | Exploring answers approvals as approved, rejected or timed out; a timeout refuses the call. | tests fail |
| 11.6, 8.7 | [explored-secrets-stay-hidden.kav](explored-secrets-stay-hidden.kav) | A secret of an event that reaches the output fails the run. | tests fail |
| 11.6 | [a-finding-does-not-fail-the-run.kav](a-finding-does-not-fail-the-run.kav) | A finding, such as a call failing after another succeeded, doesn't fail the run. | tests pass |
| 11.8, 8.2 | [a-test-gives-its-own-implementation.kav](a-test-gives-its-own-implementation.kav) | A `test` block's `with Payments = …` answers the calls of the program's own capability with the implementation it gives, in the tasks it spawns too. | tests pass |
| 11.8 | [a-tests-implementation-must-implement-the-capability.kav](a-tests-implementation-must-implement-the-capability.kav) | The value a `test` block gives with `with Payments = …` must implement that capability. | compile error |
| 11.8, 8.4 | [ask-full-gets-a-tests-answers.kav](ask-full-gets-a-tests-answers.kav) | In a `test` block, `ai.ask_full<T>` takes its value from the scripted answers as `ask<T>` does, with the model that would answer, no usage and no cost, as no model was asked. | tests pass |
| 14.6 | [typed-input-is-empty-in-a-test.kav](typed-input-is-empty-in-a-test.kav) | In a `test` block, `io.read_line()` and `io.read_hidden()` give `none` at once, as at the end of input. | tests pass |
| 11.8 | [a-tests-fakes-go-on-its-line.kav](a-tests-fakes-go-on-its-line.kav) | What a test uses in place of the real thing goes on the test's own line. | compile error |
