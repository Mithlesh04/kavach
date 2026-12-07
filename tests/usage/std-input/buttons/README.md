# std.input.buttons

`input.buttons() -> [String]` gives the buttons of the standard gamepad layout, named by their place, not by the letter printed on them: `South`, `East`, `North`, `West`, `LeftBumper`, `RightBumper`, `LeftTrigger`, `RightTrigger`, `Select`, `Start`, `Mode`, `LeftStick`, `RightStick`, `DPadUp`, `DPadDown`, `DPadLeft` and `DPadRight`. It reads no device. Spec [14.26](../../../../docs/spec/14-standard-library/26-input.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-seventeen-by-place](basic-seventeen-by-place.kav) | basic | positive | 17 names, `South` among them |
| [chain-filter-the-dpad](chain-filter-the-dpad.kav) | chain | positive | the four d-pad buttons |
| [misuse-is-a-list](misuse-is-a-list.kav) | misuse | negative | kept in a `String` |
| n/a | inputs, nest, edges | | it takes no arguments; the order of the list is not stated as fixed, so no case prints it |
