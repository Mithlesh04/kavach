# std.input.buttons

`input.buttons() -> [String]` gives the buttons of the standard gamepad layout, named by their place, not by the letter printed on them: `South`, `East`, `North`, `West`, `LeftBumper`, `RightBumper`, `LeftTrigger`, `RightTrigger`, `Select`, `Start`, `Mode`, `LeftStick`, `RightStick`, `DPadUp`, `DPadDown`, `DPadLeft` and `DPadRight`. always in that order. It reads no device. Spec [14.26](../../../../docs/spec/14-standard-library/26-input.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-seventeen-by-place](basic-seventeen-by-place.kav) | basic | positive | 17 names, `South` among them |
| [chain-filter-the-dpad](chain-filter-the-dpad.kav) | chain | positive | the four d-pad buttons |
| [edges-the-order-is-fixed](edges-the-order-is-fixed.kav) | edges | positive | the whole list, in the spec's order |
| [misuse-is-a-list](misuse-is-a-list.kav) | misuse | negative | kept in a `String` |
| n/a | inputs, nest | | it takes no arguments |
| n/a | forms, layout, types, places, mix, fails, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |
