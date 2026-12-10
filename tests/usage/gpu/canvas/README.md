# std.gpu.canvas

`gpu.canvas(width, height) -> Canvas ! GpuError` is a picture drawn off the screen: `canvas.frame()` gives frames drawn as a window's are, and `canvas.pixels()` reads back what the last frame shown drew, four `UInt8`s a pixel. It needs `Window`, though it opens none. Spec [14.24.1](../../../../docs/spec/14-standard-library/24-gpu.md#14241-drawing-for-user-interfaces), [14.24.3](../../../../docs/spec/14-standard-library/24-gpu.md#14243-drawing-without-a-usable-gpu), [14.24](../../../../docs/spec/14-standard-library/24-gpu.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-clear-and-read-back](basic-clear-and-read-back.kav) | basic | positive | clear to green, read the first pixel and the length |
| [basic-on-the-software-gpu](basic-on-the-software-gpu.kav) | basic | positive | `KAVACH_GPU=software` on Windows: WARP draws the canvas (14.24.3) |
| [forms-samples-and-float-pixels](forms-samples-and-float-pixels.kav) | forms | positive | samples and float pixels |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what it means |
| [inputs-size-worked-out](inputs-size-worked-out.kav) | inputs | positive | size worked out |
| [types-its-fields](types-its-fields.kav) | types | positive | its fields |
| [nest-its-pixels-counted](nest-its-pixels-counted.kav) | nest | positive | its pixels counted |
| [chain-drawn-from-its-texture](chain-drawn-from-its-texture.kav) | chain | positive | drawn from its texture |
| [places-in-a-spawned-task](places-in-a-spawned-task.kav) | places | positive | in a spawned task |
| [mix-a-loop-of-colours](mix-a-loop-of-colours.kav) | mix | positive | a loop of colours |
| [edges-smallest-widest-and-transparent](edges-smallest-widest-and-transparent.kav) | edges | positive | smallest widest and transparent |
| [misuse-needs-window](misuse-needs-window.kav) | misuse | negative | needs window |
| [fails-bytes-of-a-float-canvas](fails-bytes-of-a-float-canvas.kav) | fails | failure | bytes of a float canvas |
| [fails-colour-past-one](fails-colour-past-one.kav) | fails | failure | colour past one |
| [fails-two-samples](fails-two-samples.kav) | fails | failure | two samples |
| [recipes-a-thumbnail-drawn-off-screen](recipes-a-thumbnail-drawn-off-screen.kav) | recipes | positive | a thumbnail drawn off screen |
| [recipes-a-row-of-hot-and-cold-cells](../vertex-fn/recipes-a-row-of-hot-and-cold-cells.kav) | recipes | positive | a row of hot and cold cells |
| [recipes-a-list-box-with-a-selected-row](../set-clip/recipes-a-list-box-with-a-selected-row.kav) | recipes | positive | a list box with a selected row |
| [recipes-sparks-added-as-light](../set-premultiplied/recipes-sparks-added-as-light.kav) | recipes | positive | sparks added as light |
| [recipes-a-post-shadows-the-ground](../sample-compare/recipes-a-post-shadows-the-ground.kav) | recipes | positive | a post shadows the ground |
| [recipes-a-viewer-recovers](../lost/recipes-a-viewer-recovers.kav) | recipes | positive | a viewer recovers |
| n/a | stages | | drawing happens only while running: `check` refuses a wrong argument (misuse), and `kavach build` checks the shaders, where a refusal is Kavach's own bug, never the program's (14.24) |
