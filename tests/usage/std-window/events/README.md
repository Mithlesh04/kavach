# std.window.events

`win.events() -> [Event]` gives the events that came, waiting for at least one while other tasks run; `win.poll()` gives them without waiting. `Event` is a union: `Closed`, `Resized`, `Focused`, `Key`, `Text`, mouse, wheel, touch, gamepad, `Redraw`, `Woken` and the rest; keys and the mouse come only after `listen_input()`. A test chooses the fake window's events with `with Window = fake(events: [...])`. Spec [14.22](../../../../docs/spec/14-standard-library/22-window/README.md), [11.8](../../../../docs/spec/11-testing/08-hand-written-tests.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-scripted-events-in-order](basic-scripted-events-in-order.kav) | basic | positive | one event a call, then `[]` |
| [chain-loop-until-closed](chain-loop-until-closed.kav) | chain | positive | a loop until `Closed`, matching `Resized` |
| [mix-modifiers-make-a-shortcut](mix-modifiers-make-a-shortcut.kav) | mix | positive | Ctrl+Z by `name` and `modifiers` |
| [misuse-key-needs-down](misuse-key-needs-down.kav) | misuse | negative | `Event.Key` without `down` |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | arguments passed by name |
| [layout-over-lines.cases.toml](../layout-over-lines.cases.toml) | layout | positive, 1 row | written over lines, with comments and spaces |
| [types-every-type.cases.toml](../types-every-type.cases.toml) | types | positive, 31 rows | every type it takes or gives |
| [nest-inside-expressions.cases.toml](../nest-inside-expressions.cases.toml) | nest | positive, 1 row | inside other expressions, or with calls nested in it |
| [places-reads-in-functions-blocks-and-tasks.cases.toml](../places-reads-in-functions-blocks-and-tasks.cases.toml) | places | positive, 7 rows | read in a function, a block, an `if`, a `match` arm, a lambda, a task and a loop |
| [edges-limits-and-closed-windows.cases.toml](../edges-limits-and-closed-windows.cases.toml) | edges | positive, 2 rows | edge values, and a closed window |
| [misuse-needs-capability.cases.toml](../misuse-needs-capability.cases.toml) | misuse | negative, 1 row | called where its capability isn't listed |
| [misuse-wrong-arguments.cases.toml](../misuse-wrong-arguments.cases.toml) | misuse | negative, 1 row | arguments missing, extra or of the wrong type |
| [recipes-a-progress-bar-without-a-gpu](../present/recipes-a-progress-bar-without-a-gpu.kav) | recipes | positive | a small real task that uses it |
| [recipes-a-viewer-that-only-answers-events](../run/recipes-a-viewer-that-only-answers-events.kav) | recipes | positive | a small real task that uses it |
| [recipes-a-one-line-text-box](../set-text-input/recipes-a-one-line-text-box.kav) | recipes | positive | a small real task that uses it |
| n/a | inputs | | it takes no arguments |
| n/a | fails | | the spec gives it no contract and no error, so correct code can't make it fail |
| n/a | stages | | it has no contract on a value, so a value known while compiling and one worked out while running give the same; a real window is never opened here, only `kavach test`'s fake (11.8) |

Already in the conformance tests: typed text from a script, kinds of events, events as values, clicks counted, dropped files ([tests/conformance/11-testing](../../../conformance/11-testing/README.md), [14-standard-library](../../../conformance/14-standard-library/README.md)).
