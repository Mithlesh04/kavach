# std.gpu.Frame.set_premultiplied

`frame.set_premultiplied(on)`: from now on, draws blend their colours as premultiplied, the fragment fn's red, green and blue already multiplied by its opacity. Off at first: a colour is blended by its opacity. It needs `Window`. The case draws into a canvas and reads its pixels back, so it says `Needs: gpu`; the colours it prints are 0 and 255, which every GPU gives exactly. Spec [14.24.1](../../../../docs/spec/14-standard-library/24-gpu.md#14241-drawing-for-user-interfaces).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-light-added-over-black](basic-light-added-over-black.kav) | basic | positive | white at opacity 0: 255 premultiplied, 0 by opacity |
| [conformance: gpu-premultiplied-blending](../../../conformance/14-standard-library/gpu-premultiplied-blending.kav) | basic | conformance | half-transparent red, both ways: already a conformance test, linked, not copied |
| n/a | forms | | one way to write it: `on` is `true` or `false`, both in basic |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what it means |
| [inputs-premultiplied.cases.toml](../inputs-premultiplied.cases.toml) | inputs | positive, 1 row | the row `a-test`: a `Bool` worked out |
| n/a | types | | it takes a `Bool` and gives nothing |
| n/a | nest | | it gives nothing: its effect is the state the frame's later draws follow (14.24.1), so it sits in no expression and starts no chain |
| n/a | chain | | it gives nothing: its effect is the state the frame's later draws follow (14.24.1), so it sits in no expression and starts no chain |
| [places-premultiplied.cases.toml](../places-premultiplied.cases.toml) | places | positive, 1 row | the row `in-a-branch`: in a branch |
| [mix-premultiplied.cases.toml](../mix-premultiplied.cases.toml) | mix | positive, 2 rows | the rows `with-blend-add`, `blend-add-by-opacity`: with `Blend.Add` |
| [edges-premultiplied.cases.toml](../edges-premultiplied.cases.toml) | edges | positive, 1 row | the row `turned-off-again`: turned on and off again |
| [misuse-frame-state.cases.toml](../misuse-frame-state.cases.toml) | misuse | negative, 1 row | the row `set-premultiplied`: wrong arguments, refused |
| n/a | fails | | it never fails: either `Bool` is allowed at any time (14.24.1) |
| [recipes-sparks-added-as-light](recipes-sparks-added-as-light.kav) | recipes | positive | sparks added as light |
| n/a | stages | | drawing happens only while running: `check` refuses a wrong argument (misuse), and `kavach build` checks the shaders, where a refusal is Kavach's own bug, never the program's (14.24) |
