# std.gpu.pipeline

`gpu.pipeline(vertex_fn, fragment_fn) -> Pipeline<V, I, S, T>` draws triangles with a `gpu vertex fn` and a `gpu fragment fn`, compiled for the GPU when it is made. On a GPU drawn through Vulkan, the driver's pipeline cache is kept between runs, in the program's cache folder (`app.cache_dir`, 14.30) under `gpu/`, so a second start needn't compile again. Spec [14.24](../../../../docs/spec/14-standard-library/24-gpu.md), [14.24.4](../../../../docs/spec/14-standard-library/24-gpu.md#14244-pipelines-kept-between-runs) (not built yet).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-kept-between-runs](basic-kept-between-runs.kav) | basic | positive, known bug | the cache file is there after a run: `Known-bug: not built (spec 14.24.4)`; Linux with a Vulkan GPU only |
| [forms-blend-add](forms-blend-add.kav) | forms | positive | blend add |
| [forms-blend-multiply](forms-blend-multiply.kav) | forms | positive | blend multiply |
| [forms-shape-points](forms-shape-points.kav) | forms | positive | shape points |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what it means |
| n/a | inputs | | it takes two fns by name, and `depth:`, `shape:` and `blend:` written out, never worked out (15.3): forms shows them |
| [types-pipeline-with-no-inputs](types-pipeline-with-no-inputs.kav) | types | positive | pipeline with no inputs |
| [types-pipeline-with-no-inputs](types-pipeline-with-no-inputs.kav) | types | positive | pipeline with no inputs |
| [nest-made-inside-the-draw](nest-made-inside-the-draw.kav) | nest | positive | made inside the draw |
| [nest-made-inside-the-draw](nest-made-inside-the-draw.kav) | nest | positive | made inside the draw |
| n/a | chain | | a `Pipeline` has no methods: it is given to `frame.draw` (14.24), as nest shows |
| [places-made-once-for-many-frames](places-made-once-for-many-frames.kav) | places | positive | made once for many frames |
| [places-made-once-for-many-frames](places-made-once-for-many-frames.kav) | places | positive | made once for many frames |
| [mix-blend-with-a-mask](mix-blend-with-a-mask.kav) | mix | positive | blend with a mask |
| [mix-blend-with-a-mask](mix-blend-with-a-mask.kav) | mix | positive | blend with a mask |
| [edges-a-vertex-left-over](edges-a-vertex-left-over.kav) | edges | positive | a vertex left over |
| [edges-a-vertex-left-over](edges-a-vertex-left-over.kav) | edges | positive | a vertex left over |
| [conformance: gpu-pipeline-takes-gpu-fns](../../../conformance/15-gpu/gpu-pipeline-takes-gpu-fns.kav) | misuse | conformance | already a conformance test, linked, not copied |
| [misuse-a-draw-without-its-instances](misuse-a-draw-without-its-instances.kav) | misuse | negative | a draw without its instances |
| [fails-two-textures-for-one](fails-two-textures-for-one.kav) | fails | failure | two textures for one |
| [recipes-a-thumbnail-drawn-off-screen](../canvas/recipes-a-thumbnail-drawn-off-screen.kav) | recipes | positive | a thumbnail drawn off screen |
| [recipes-a-row-of-hot-and-cold-cells](../vertex-fn/recipes-a-row-of-hot-and-cold-cells.kav) | recipes | positive | a row of hot and cold cells |
| [recipes-a-list-box-with-a-selected-row](../set-clip/recipes-a-list-box-with-a-selected-row.kav) | recipes | positive | a list box with a selected row |
| [recipes-sparks-added-as-light](../set-premultiplied/recipes-sparks-added-as-light.kav) | recipes | positive | sparks added as light |
| [recipes-a-post-shadows-the-ground](../sample-compare/recipes-a-post-shadows-the-ground.kav) | recipes | positive | a post shadows the ground |
| [recipes-a-viewer-recovers](../lost/recipes-a-viewer-recovers.kav) | recipes | positive | a viewer recovers |
| n/a | stages | | drawing happens only while running: `check` refuses a wrong argument (misuse), and `kavach build` checks the shaders, where a refusal is Kavach's own bug, never the program's (14.24) |
