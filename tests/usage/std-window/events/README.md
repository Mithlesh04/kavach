# std.window.events

`win.events() -> [Event]` gives the events that came, waiting for at least one while other tasks run; `win.poll()` gives them without waiting. `Event` is a union: `Closed`, `Resized`, `Focused`, `Key`, `Text`, mouse, wheel, touch, gamepad, `Redraw`, `Woken` and the rest; keys and the mouse come only after `listen_input()`. A test chooses the fake window's events with `with Window = fake(events: [...])`. Spec [14.22](../../../../docs/spec/14-standard-library/22-window/README.md), [11.8](../../../../docs/spec/11-testing/08-hand-written-tests.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-scripted-events-in-order](basic-scripted-events-in-order.kav) | basic | positive | one event a call, then `[]` |
| [chain-loop-until-closed](chain-loop-until-closed.kav) | chain | positive | a loop until `Closed`, matching `Resized` |
| [mix-modifiers-make-a-shortcut](mix-modifiers-make-a-shortcut.kav) | mix | positive | Ctrl+Z by `name` and `modifiers` |
| [misuse-key-needs-down](misuse-key-needs-down.kav) | misuse | negative | `Event.Key` without `down` |
| n/a | inputs | | it takes no arguments |
| n/a | edges | | `std.window` is experimental (spec 12.8): `basic` cases only; a key scripted before `listen_input()` is lost, in the conformance tests |
| n/a | forms, layout, types, nest, places, fails, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |

Already in the conformance tests: typed text from a script, kinds of events, events as values, clicks counted, dropped files ([tests/conformance/11-testing](../../../conformance/11-testing/README.md), [14-standard-library](../../../conformance/14-standard-library/README.md)).
