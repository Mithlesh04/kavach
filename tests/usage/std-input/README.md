# std-input

Usage tests for `std.input` ([spec 14.26](../../../docs/spec/14-standard-library/26-input.md)): gamepads. Cases use pads made by hand, the button list, or `with Input = fake` under `kavach test`, so no real gamepad is read.

| Item | Covers | Cases |
|---|---|---|
| [buttons](buttons/README.md) | `input.buttons` | 3 |
| [pads](pads/README.md) | `input.pads` | 3 |
| [is-down](is-down/README.md) | `pad.is_down`, `Pad` | 4 |
| [rumble](rumble/README.md) | `pad.rumble` | 1 |
