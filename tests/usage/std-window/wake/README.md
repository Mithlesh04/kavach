# std.window.wake

`win.wake()` makes the window's waiting `events()` give a `Woken` event, from any task: a task that finished work, or a timer, tells the window's loop to look. Several wakes before the events are taken give one `Woken`; on a closed window it does nothing. Spec [14.22.1](../../../../docs/spec/14-standard-library/22-window/01-waking.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-wake-gives-woken](basic-wake-gives-woken.kav) | basic | positive | one wake, one `Woken` |
| [places-from-a-task](places-from-a-task.kav) | places | positive | woken from a spawned task |
| [edges-closed-window](edges-closed-window.kav) | edges | positive | a closed window stays quiet |
| [misuse-wake-gives-nothing](misuse-wake-gives-nothing.kav) | misuse | negative | its result kept in a variable |
| n/a | inputs, chain | | it takes nothing and gives nothing |
| n/a | forms, layout, types, nest, mix, fails, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |

Already in the conformance tests: several wakes come once, the window waits while other tasks run ([tests/conformance/14-standard-library](../../../conformance/14-standard-library/README.md)).
