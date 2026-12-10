# 11. Testing

Most languages make you write a test file for every scenario: empty list, negative number, network down, AI says no. Kavach aims for **close to zero hand-written test files**. You already describe your code with types, contracts and capabilities. `kavach test` turns that description into tests.

Each section is a file of its own: new sections go at the end, with the next number.

| Section | File |
|---|---|
| 11.1 What you write, what Kavach tests | [01-what-you-write.md](01-what-you-write.md) |
| 11.2 Every function is tested | [02-every-function-is-tested.md](02-every-function-is-tested.md) |
| 11.3 Generated values | [03-generated-values.md](03-generated-values.md) |
| 11.4 Shrinking and found cases | [04-shrinking-and-found-cases.md](04-shrinking-and-found-cases.md) |
| 11.5 Capabilities are faked automatically | [05-capabilities-are-faked.md](05-capabilities-are-faked.md) |
| 11.6 Agents are explored | [06-agents-are-explored.md](06-agents-are-explored.md) |
| 11.7 The test report | [07-the-test-report.md](07-the-test-report.md) |
| 11.8 Hand-written tests | [08-hand-written-tests.md](08-hand-written-tests.md) |
| 11.9 Running tests | [09-running-tests.md](09-running-tests.md) |
| 11.10 Crashes: found, explained, fixed | [10-crashes.md](10-crashes.md) |
| 11.11 When each part arrives | [11-when-each-part-arrives.md](11-when-each-part-arrives.md) |

## Open questions

- Should `kavach test` also mutate function bodies to find contracts that are too weak to catch bugs (mutation testing)?
- How a `test` block scripts approval decisions (its AI answers are scripted with `with Ai = fake(answers: [...])`, 11.8).
- Default `cases` per function: is 200 the right balance between speed and confidence?
- For a maintainer's review (11.5, 11.8, chosen 2026-11-30): the `Window` and `Input` fakes. A fake window's generated events end with `Closed` after 0 to 24 events, and none come after it, so window loops end; a program that ignores `Closed` loops until its time budget. Frames drawn to a fake window are dropped, not kept: pictures are checked by drawing into a canvas, which stays the real GPU's, as it shows nothing. A `test` block gets the real windows unless it says `with Window = fake`, as for `Fs`. Scripted events go to the first window opened, one a call; input events before `listen_input()` are lost, as on a real window. Dialogs under the fake are cancelled. `win.title()` and `win.cursor()` (14.22, 14.22.3) check what was set, on the fake as on a real window. Values of a type that holds something open (it implements `Drop`, the program's own types too, chosen 2026-11-30) are not generated (11.2), so a function taking a `Frame` or an `AppWindow` is checked by `test` blocks (an `example` can't make one whose `drop` needs a capability).
- For a maintainer's review (11.2, built 2026-11-30): tests that reach C are found by running them. Each stops at its first C call in the interpreter, then runs again from its start in native code, so a test that reaches C only on some paths is found only when it takes one. Each native test is a process of its own: a crash inside C can't be caught inside the program, and a process keeps it to its test. The program is built as `kavach build` builds, with the same backend. Native code has the `Env`, `Clock` and `Random` fakes (built 2026-12-05), `Fs` (built 2026-12-06, the same disk in memory as the interpreter's) and `Net` (built 2026-12-06, the same fake server), and `Window` and `Input` with `time.freeze` (built 2026-12-10, [decision 0238](../../decisions/0238-scripting-frames-and-pads.md): the same windows in memory, the script worked out in the interpreter and handed over as text) so far, so any other capability but `Console` keeps a test from running there. Generated cases for a function that reaches C are still not made: generated values live in the interpreter, and shrinking would build the program again for each try.
- For a maintainer's review (11.8, built 2026-12-10, [decision 0238](../../decisions/0238-scripting-frames-and-pads.md)): several events a frame are `fake(frames: [[...], ...])`, beside `events:`, not a second meaning of `events:`; the pads follow the scripted pad events, lost ones too, with no argument of their own and no gyroscope; a native test's body may call `time.freeze`, found by its text `time.freeze(`, and its clock is the real one until the freeze, as in the interpreter.
- Found cases of a file in no project (11.4, chosen 2026-11-22, for a maintainer's review): saved beside the file, as Rust's proptest saves its regressions beside the source, rather than not saved at all. Conformance tests are no exception; their runner checks them in memory and saves nothing.
