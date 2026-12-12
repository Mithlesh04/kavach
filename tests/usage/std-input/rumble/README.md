# std.input.Pad.rumble

`pad.rumble(strong, weak, millis)` makes a gamepad vibrate for `millis` milliseconds (0 to 60,000): its strong (low) motor at `strong` and its weak (high) one at `weak`, each from 0 to 1. A number outside its range breaks the `require`, so it panics. Nothing happens for a pad that is gone or can't rumble, and under `kavach test` it does nothing. It needs `Input`. Spec [14.26](../../../../docs/spec/14-standard-library/26-input.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-fake-does-nothing](basic-fake-does-nothing.kav) | basic | positive | a pad made by hand, rumbled under `with Input = fake` |
| [conformance: rumble-outside-its-range-panics](../../../conformance/14-standard-library/rumble-outside-its-range-panics.kav) | fails | failure | `strong` past 1: already a conformance test, linked, not copied |
| [conformance: rumbling-a-gone-pad-does-nothing](../../../conformance/14-standard-library/rumbling-a-gone-pad-does-nothing.kav) | edges | conformance | a pad that is gone: already a conformance test, linked, not copied |
| [conformance: rumbling-a-pad-needs-input](../../../conformance/14-standard-library/rumbling-a-pad-needs-input.kav) | misuse | negative | already a conformance test, linked, not copied |
| n/a | inputs, nest, chain, stages | | `std.input` is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
| n/a | forms, layout, types, places, mix, recipes | | experimental (spec 12.8): basic cases only until it is stable |
