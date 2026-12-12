# std.input.pads

`input.pads() -> [Pad]` gives the gamepads connected now, by their numbers, for a game loop that reads them once a frame. It needs `Input`. A machine where gamepads can't be read has none; under a test, `with Input = fake` gives none. Spec [14.26](../../../../docs/spec/14-standard-library/26-input.md), [11.8](../../../../docs/spec/11-testing/08-hand-written-tests.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-fake-has-no-pads](basic-fake-has-no-pads.kav) | basic | positive | `[]` under `with Input = fake` |
| [chain-steer-with-the-first-pad](chain-steer-with-the-first-pad.kav) | chain | positive | a frame's steering with no pad |
| [misuse-needs-input](misuse-needs-input.kav) | misuse | negative | a function that lists only `Window` |
| n/a | inputs, nest, edges | | real pads depend on the machine |
| n/a | forms, layout, types, places, mix, fails, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |
