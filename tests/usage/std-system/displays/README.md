# std.system.displays

`system.displays() -> [Screen]` lists each display connected: `Screen(name:, width:, height:, hz:, connection:)`, `connection` the port it uses (`"HDMI"`, `"DisplayPort"`, `"internal"`, `"VGA"`, `"DVI"` or `""`). Windows and Linux. It needs `System` ([spec 14.25](../../../../docs/spec/14-standard-library/25-system.md#every-part-of-the-machine)). A container has no display, so the list may be empty; the cases hold either way.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-hdmi-screens](basic-hdmi-screens.kav) | basic | positive | the HDMI ones are a part of the list |
| [conformance: system-device-kinds-are-the-listed-ones](../../../conformance/14-standard-library/system-device-kinds-are-the-listed-ones.kav) | basic | positive | each `connection` is one the spec names |
| n/a | forms | | it takes no arguments: one way to call it |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | inputs | | it takes no arguments |
| n/a | types | | it takes nothing and gives a value of one fixed type; it has no type parameter |
| [nest-widest-in-a-default](nest-widest-in-a-default.kav) | nest | positive | `max_by`, `?.` and `??` in one expression |
| [chain-pixels](chain-pixels.kav) | chain | positive | width times height per display |
| [places-in-a-spawned-task.cases.toml](../places-in-a-spawned-task.cases.toml) | places | positive, 1 row | read in a helper a spawned task runs: row `displays` |
| [mix-in-a-record.cases.toml](../mix-in-a-record.cases.toml) | mix | positive, 1 row | checked into an anonymous record's field: row `displays` |
| n/a | edges | | no argument to push to an edge |
| [misuse-needs-system](misuse-needs-system.kav) | misuse | negative | a `pub fn` without `uses` |
| n/a | fails | | nothing here fails: what a system doesn't say comes back as `""`, 0 or an empty list (14.25) |
| [recipes-first-window-size](recipes-first-window-size.kav) | recipes | positive | a first window at three quarters of the widest display |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.system.displays` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
