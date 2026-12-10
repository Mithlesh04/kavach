# 0238. Scripting frames and pads in a test, and native code's window fakes

- **Status:** Proposed (for a maintainer's review)
- **Date:** 2026-12-10
- **Changes:** spec [11.8](../spec/11-testing/08-hand-written-tests.md), [11.2](../spec/11-testing/02-every-function-is-tested.md), [11.5](../spec/11-testing/05-capabilities-are-faked.md), [14.26](../spec/14-standard-library/26-input.md); to-do step 7, item 3 (the Swarm test corpus's asks)

## Context

The Swarm test corpus checks game engine loops with `kavach test`. It found three gaps:

1. A `test` block scripts a window's events with `fake(events: [...])`, one event at each `events()` or `poll()`. A game reads `poll()` once a frame, and a real frame often holds several events: two mouse motions, a key and a click. One event a call can't say that.
2. `input.pads()` in a `test` block gives no pad, so a test can't move a stick, press a trigger or hold a pad button for a game loop that reads the pads' state once a frame.
3. A test that reaches C runs in native code (spec 11.2), which had no `Window` or `Input` fake and no `time.freeze`, so such tests were not run there.

## Decision

1. **`fake(frames: [...])`**: a list of frames, each a list of `Event`s. Each `events()` or `poll()` gives the next frame's events together. `[]` is a frame in which nothing happened. `events: [a, b]` stays, and means `frames: [[a], [b]]`; a fake `Window` takes one of them, not both (a compile error). A frame whose events were all input lost before `listen_input()` gives way to the next, as a lost event does.
2. **The pads follow the scripted pad events.** `PadConnected`, `PadButton`, `PadAxis` and `PadGone` move the pads `input.pads()` gives, as a system's pads follow what happens to them, with the same rules as the real runtime (`runtime/input`): a button or axis of an unknown pad connects it with no name, axes are clamped, a trigger is never below 0. Every pad event the script reaches moves them, even one lost before `listen_input()`. No new argument: what a pad does is said once, as events, and the state follows.
3. **One fake for both engines.** The fake windows moved from the interpreter to `kavach_runtime_core::fake_window`, as the fake clock, disk and network did. Native code uses it for every `test` block, as the interpreter does (11.8): windows, events, monitors, preferences, screens that draw nothing, dialogs that cancel, tray icons and their scripted clicks. Each window's accessibility tree stays beside the fake, in each engine, as it is `runtime/window`'s type.
4. **The script is worked out in the interpreter.** The `with` arguments are Kavach values. The interpreter, which runs every test first, turns them into the runtime's numbers (`Script`), and `kavach test` writes them as text to a file the native test reads (`KAVACH_TEST_SCRIPT`). A file, not an environment variable, as a long script passes Windows' 32,767-character limit.
5. **`time.freeze` in native code** is an op of its own (`TimeFreeze`): from the freeze on, the test's clock is the fake one, as the interpreter's frozen clock. The checker lets the function `kavach test` writes for a native test's body call it, by its name (`kavach_native_body_N`). `kavach test` finds a body that freezes by its text `time.freeze(`, and lets it read the clock.

## Consequences

- Game loop and input cases run in both engines and in native code, with the same results.
- `std.window`'s events and `std.input`'s pads can't disagree in a test, as they come from one script.
- A gyroscope can't be scripted: it sends no events (14.26). A test that needs one waits for a maintainer's call.
- A body that freezes the clock through a renamed import (`time.freeze` under another name) isn't seen as freezing, and isn't run natively if it reads the clock: the safe side.

## Alternatives considered

- **`events:` taking `[[Event]]` as well as `[Event]`:** one argument with two meanings by type, which Kavach avoids (no overloading, 3.2).
- **A marker event ending a frame** (`Event.Redraw`): a test couldn't script a real `Redraw`, and the frame's end is hidden in the list.
- **`fake(pads: [...])`, pad states a frame:** a second way to say what the pad events already say, which could disagree with them.
- **Handing the script over in an environment variable:** limited in size on Windows.
- **A driver option to allow `time.freeze` in native bodies:** more plumbing through the driver and the checker for the same result as the name the CLI already gives those functions.
