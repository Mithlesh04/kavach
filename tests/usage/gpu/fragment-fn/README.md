# gpu fragment fn

`gpu fragment fn name(input, shared?, textures…) -> (Float32, Float32, Float32, Float32)` gives the colour of each pixel inside a triangle: red, green, blue and opacity, each from 0 to 1, as four `Float32`s or a `Vec4<Float32>`, or several colours for several pictures at once. It takes what the `gpu vertex fn` gives, then the draw's shared value if it reads it. It follows the rules of a `gpu fn` (15.1) and is an ordinary function on the CPU too; `math.fwidth` works only in it. Spec [15.3](../../../../docs/spec/15-gpu/03-drawing.md#153-drawing), [14.24](../../../../docs/spec/14-standard-library/24-gpu.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it is covered in every category, as a stable item is, and its cases are rewritten when it changes ([format.md](../../format.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-called-on-the-cpu](basic-called-on-the-cpu.kav) | basic | positive | called as a plain function, it gives the pixel's colour |
| [forms-colour-as-a-tuple-or-a-vec4](forms-colour-as-a-tuple-or-a-vec4.kav) | forms | positive | colour as a tuple or a vec4 |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what it means |
| [inputs-the-shared-value](inputs-the-shared-value.kav) | inputs | positive | the shared value |
| [types-a-record-of-two-colours](types-a-record-of-two-colours.kav) | types | positive | a record of two colours |
| [nest-parts-added](nest-parts-added.kav) | nest | positive | parts added |
| [chain-into-another-gpu-fn](chain-into-another-gpu-fn.kav) | chain | positive | into another gpu fn |
| [places-in-a-test-block](places-in-a-test-block.kav) | places | positive | in a test block |
| [mix-a-branch-in-the-body](mix-a-branch-in-the-body.kav) | mix | positive | a branch in the body |
| [edges-fwidth-is-0-on-the-cpu](edges-fwidth-is-0-on-the-cpu.kav) | edges | positive | fwidth is 0 on the cpu |
| [misuse-a-colour-of-three-parts](misuse-a-colour-of-three-parts.kav) | misuse | negative | a colour of three parts |
| [fails-a-shared-list-index-on-the-cpu](fails-a-shared-list-index-on-the-cpu.kav) | fails | failure | a shared list index on the cpu |
| [recipes-a-thumbnail-drawn-off-screen](../canvas/recipes-a-thumbnail-drawn-off-screen.kav) | recipes | positive | a thumbnail drawn off screen |
| [recipes-a-row-of-hot-and-cold-cells](../vertex-fn/recipes-a-row-of-hot-and-cold-cells.kav) | recipes | positive | a row of hot and cold cells |
| [recipes-a-list-box-with-a-selected-row](../set-clip/recipes-a-list-box-with-a-selected-row.kav) | recipes | positive | a list box with a selected row |
| [recipes-sparks-added-as-light](../set-premultiplied/recipes-sparks-added-as-light.kav) | recipes | positive | sparks added as light |
| [recipes-a-post-shadows-the-ground](../sample-compare/recipes-a-post-shadows-the-ground.kav) | recipes | positive | a post shadows the ground |
| [recipes-a-viewer-recovers](../lost/recipes-a-viewer-recovers.kav) | recipes | positive | a viewer recovers |
| n/a | stages | | drawing happens only while running: `check` refuses a wrong argument (misuse), and `kavach build` checks the shaders, where a refusal is Kavach's own bug, never the program's (14.24) |

Drawing with it is shown in [pipeline](../pipeline/README.md), [set-premultiplied](../set-premultiplied/README.md) and [clear-mask](../clear-mask/README.md). Conformance: [frame-draw-gives-the-textures-its-fragment-fn-reads](../../../conformance/15-gpu/frame-draw-gives-the-textures-its-fragment-fn-reads.kav), [gpu-blend-adds-and-multiplies](../../../conformance/15-gpu/gpu-blend-adds-and-multiplies.kav).
