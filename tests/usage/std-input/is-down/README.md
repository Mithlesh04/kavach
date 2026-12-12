# std.input.is_down

`pad.is_down(button) -> Bool` tells whether the button, named by its place in the standard layout, is held now. A `Pad` is a record (`id`, `name`, `buttons` held now, `left`, `right`, `left_trigger`, `right_trigger`, `gyro`), so a program can make one by hand. Spec [14.26](../../../../docs/spec/14-standard-library/26-input.md).

| Case | Category | Check | About |
|---|---|---|---|
| [inputs-button-from-a-variable](inputs-button-from-a-variable.kav) | inputs | positive | names from a loop's variable |
| [nest-in-a-condition](nest-in-a-condition.kav) | nest | positive | two calls in one condition; a pad changed with `with` |
| [edges-no-buttons-held](edges-no-buttons-held.kav) | edges | positive | nothing held, an empty name |
| [edges-a-name-that-is-no-button](edges-a-name-that-is-no-button.kav) | edges | positive | `"Jump"` gives `false` |
| [misuse-button-is-a-name](misuse-button-is-a-name.kav) | misuse | negative | a number for a button |
| [conformance: a-pad-button-is-down-while-held](../../../conformance/14-standard-library/README.md) | basic | conformance | held and not held, and a trigger: already a conformance test, linked, not copied |
| n/a | chain | | it gives a `Bool` |
| n/a | forms, layout, types, places, mix, fails, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |
