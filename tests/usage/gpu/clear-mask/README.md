# std.gpu.Frame.clear_mask

`frame.clear_mask()` unmarks every pixel of the frame's mask; `frame.clear` unmarks them too. It needs `Window`. The case draws into a canvas and reads its pixels back, so it says `Needs: gpu`; the colours it prints are 0 and 255, which every GPU gives exactly. Spec [14.24.1](../../../../docs/spec/14-standard-library/24-gpu.md#14241-drawing-for-user-interfaces).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-nothing-marked](basic-nothing-marked.kav) | basic | positive | all marked, then cleared: `Inside` draws nothing |
| n/a | forms | | one way to write it, with no arguments |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what it means |
| n/a | inputs | | it takes no arguments |
| n/a | types | | it takes nothing and gives nothing |
| n/a | nest | | it gives nothing: its effect is the state the frame's later draws follow (14.24.1), so it sits in no expression and starts no chain |
| n/a | chain | | it gives nothing: its effect is the state the frame's later draws follow (14.24.1), so it sits in no expression and starts no chain |
| [places-frame-state.cases.toml](../places-frame-state.cases.toml) | places | positive, 1 row | the row `clear-mask-in-a-loop`: in a loop or a branch |
| [mix-clip-and-mask.cases.toml](../mix-clip-and-mask.cases.toml) | mix | positive, 1 row | the row `clear-mask-keeps-the-clip`: a clip and a mask together |
| [edges-frame-state.cases.toml](../edges-frame-state.cases.toml) | edges | positive, 2 rows | the rows `clear-mask-by-frame-clear`, `clear-mask-with-nothing-marked`: at an edge |
| [misuse-frame-state.cases.toml](../misuse-frame-state.cases.toml) | misuse | negative, 1 row | the row `clear-mask`: wrong arguments, refused |
| n/a | fails | | it never fails: it unmarks every pixel (14.24.1) |
| [recipes-a-list-box-with-a-selected-row](../set-clip/recipes-a-list-box-with-a-selected-row.kav) | recipes | positive | a list box with a selected row |
| n/a | stages | | drawing happens only while running: `check` refuses a wrong argument (misuse), and `kavach build` checks the shaders, where a refusal is Kavach's own bug, never the program's (14.24) |
