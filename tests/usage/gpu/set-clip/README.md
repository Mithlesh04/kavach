# std.gpu.Frame.set_clip

`frame.set_clip(x, y, width, height)`: from now on, draws change only the pixels inside this rectangle, in pixels from the frame's top left. A rectangle past the frame's edges is cut to them; one of no pixels draws nothing; a negative number is a panic. It needs `Window`. The case draws into a canvas and reads its pixels back, so it says `Needs: gpu`; the colours it prints are 0 and 255, which every GPU gives exactly. Spec [14.24.1](../../../../docs/spec/14-standard-library/24-gpu.md#14241-drawing-for-user-interfaces).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-right-half-only](basic-right-half-only.kav) | basic | positive | a square drawn into the right half only |
| [conformance: gpu-clip-keeps-draws-inside](../../../conformance/14-standard-library/gpu-clip-keeps-draws-inside.kav) | basic | conformance | inside and outside a clip, and `clear_clip`: already a conformance test, linked, not copied |
| n/a | forms | | one way to write it: four `Int`s (14.24.1) |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what it means |
| [inputs-frame-state.cases.toml](../inputs-frame-state.cases.toml) | inputs | positive, 1 row | the row `set-clip-last-pixel`: values worked out from the canvas |
| n/a | types | | it takes four `Int`s and gives nothing (14.24.1) |
| n/a | nest | | it gives nothing: its effect is the state the frame's later draws follow (14.24.1), so it sits in no expression and starts no chain |
| n/a | chain | | it gives nothing: its effect is the state the frame's later draws follow (14.24.1), so it sits in no expression and starts no chain |
| [places-frame-state.cases.toml](../places-frame-state.cases.toml) | places | positive, 1 row | the row `set-clip-in-a-loop`: in a loop or a branch |
| [mix-clip-and-mask.cases.toml](../mix-clip-and-mask.cases.toml) | mix | positive, 1 row | the row `set-clip-inside-a-mask`: a clip and a mask together |
| [edges-frame-state.cases.toml](../edges-frame-state.cases.toml) | edges | positive, 3 rows | the rows `set-clip-past-the-edges`, `set-clip-of-no-pixels`, `set-clip-the-whole-frame`: at an edge |
| [misuse-frame-state.cases.toml](../misuse-frame-state.cases.toml) | misuse | negative, 1 row | the row `set-clip`: wrong arguments, refused |
| [fails-set-clip-below-zero.cases.toml](../fails-set-clip-below-zero.cases.toml) | fails | failure, 2 rows | the rows `x`, `width`: a number worked out below zero: a panic |
| [recipes-a-list-box-with-a-selected-row](recipes-a-list-box-with-a-selected-row.kav) | recipes | positive | a list box with a selected row |
| n/a | stages | | drawing happens only while running: `check` refuses a wrong argument (misuse), and `kavach build` checks the shaders, where a refusal is Kavach's own bug, never the program's (14.24) |
