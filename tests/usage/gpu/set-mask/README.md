# std.gpu.Frame.set_mask

`frame.set_mask(mask)`: from now on, draws use the frame's mask: `Mask.Off`, not at all (at first); `Mask.Write`, a draw marks the pixels where its fragment fn gives an opacity above 0, and colours none; `Mask.Inside`, it draws only on marked pixels; `Mask.Outside`, only on others. It needs `Window`. The case draws into a canvas and reads its pixels back, so it says `Needs: gpu`; the colours it prints are 0 and 255, which every GPU gives exactly. Spec [14.24.1](../../../../docs/spec/14-standard-library/24-gpu.md#14241-drawing-for-user-interfaces).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-draw-inside-a-shape](basic-draw-inside-a-shape.kav) | basic | positive | the left half marked, then drawn inside |
| [conformance: gpu-mask-limits-draws](../../../conformance/14-standard-library/gpu-mask-limits-draws.kav) | basic | conformance | `Inside` and `Outside`: already a conformance test, linked, not copied |
| [forms-masks.cases.toml](../forms-masks.cases.toml) | forms | positive, 3 rows | the rows `outside`, `off-after-write`, `write-colours-nothing`: each other `Mask` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what it means |
| [inputs-frame-state.cases.toml](../inputs-frame-state.cases.toml) | inputs | positive, 1 row | the row `set-mask-chosen-by-a-test`: values worked out from the canvas |
| n/a | types | | it takes a `Mask`, whose four values basic and forms show, and gives nothing |
| n/a | nest | | it gives nothing: its effect is the state the frame's later draws follow (14.24.1), so it sits in no expression and starts no chain |
| n/a | chain | | it gives nothing: its effect is the state the frame's later draws follow (14.24.1), so it sits in no expression and starts no chain |
| [places-frame-state.cases.toml](../places-frame-state.cases.toml) | places | positive, 1 row | the row `set-mask-in-a-branch`: in a loop or a branch |
| [mix-clip-and-mask.cases.toml](../mix-clip-and-mask.cases.toml) | mix | positive, 1 row | the row `set-mask-outside-within-a-clip`: a clip and a mask together |
| [edges-frame-state.cases.toml](../edges-frame-state.cases.toml) | edges | positive, 1 row | the row `set-mask-marked-twice`: at an edge |
| [misuse-frame-state.cases.toml](../misuse-frame-state.cases.toml) | misuse | negative, 1 row | the row `set-mask`: wrong arguments, refused |
| n/a | fails | | it never fails: every `Mask` is allowed at any time (14.24.1) |
| [recipes-a-list-box-with-a-selected-row](../set-clip/recipes-a-list-box-with-a-selected-row.kav) | recipes | positive | a list box with a selected row |
| n/a | stages | | drawing happens only while running: `check` refuses a wrong argument (misuse), and `kavach build` checks the shaders, where a refusal is Kavach's own bug, never the program's (14.24) |
