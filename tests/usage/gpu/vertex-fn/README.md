# gpu vertex fn

`gpu vertex fn name(vertex, instance?, shared?) -> R` works out where each corner of a triangle goes: it takes the vertex, then the instance and the value shared by the draw when the draw has them, and gives a record whose field `position` is four `Float32`s (x and y from -1 to 1, depth, `w`). Its other `Float32` fields go to the `gpu fragment fn`, blended between the corners. It follows the rules of a `gpu fn` (15.1) and is an ordinary function on the CPU too. `gpu.pipeline(v, f)` puts it together with a fragment fn. Spec [15.3](../../../../docs/spec/15-gpu/03-drawing.md#153-drawing), [14.24](../../../../docs/spec/14-standard-library/24-gpu.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it is covered in every category, as a stable item is, and its cases are rewritten when it changes ([format.md](../../format.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-called-on-the-cpu](basic-called-on-the-cpu.kav) | basic | positive | called as a plain function, it gives the position and the value for the fragment fn |
| [forms-position-as-a-tuple-or-a-vec4](forms-position-as-a-tuple-or-a-vec4.kav) | forms | positive | position as a tuple or a vec4 |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what it means |
| [inputs-instance-and-shared-value](inputs-instance-and-shared-value.kav) | inputs | positive | instance and shared value |
| [types-whole-number-fields](types-whole-number-fields.kav) | types | positive | whole number fields |
| [nest-in-a-sum](nest-in-a-sum.kav) | nest | positive | in a sum |
| [chain-into-the-fragment-fn](chain-into-the-fragment-fn.kav) | chain | positive | into the fragment fn |
| [places-in-a-lambda-and-a-task](places-in-a-lambda-and-a-task.kav) | places | positive | in a lambda and a task |
| [mix-loop-and-branch-in-the-body](mix-loop-and-branch-in-the-body.kav) | mix | positive | loop and branch in the body |
| [edges-past-the-largest-float32](edges-past-the-largest-float32.kav) | edges | positive | past the largest float32 |
| [misuse-print-in-the-body](misuse-print-in-the-body.kav) | misuse | negative | print in the body |
| n/a | fails | | an overflow in a vertex fn called on the CPU panics: the conformance test [gpu-vertex-fn-panics-on-the-cpu](../../../conformance/15-gpu/gpu-vertex-fn-panics-on-the-cpu.kav) has it |
| [recipes-a-row-of-hot-and-cold-cells](recipes-a-row-of-hot-and-cold-cells.kav) | recipes | positive | a row of hot and cold cells |
| [recipes-a-thumbnail-drawn-off-screen](../canvas/recipes-a-thumbnail-drawn-off-screen.kav) | recipes | positive | a thumbnail drawn off screen |
| [recipes-a-list-box-with-a-selected-row](../set-clip/recipes-a-list-box-with-a-selected-row.kav) | recipes | positive | a list box with a selected row |
| [recipes-sparks-added-as-light](../set-premultiplied/recipes-sparks-added-as-light.kav) | recipes | positive | sparks added as light |
| [recipes-a-post-shadows-the-ground](../sample-compare/recipes-a-post-shadows-the-ground.kav) | recipes | positive | a post shadows the ground |
| [recipes-a-viewer-recovers](../lost/recipes-a-viewer-recovers.kav) | recipes | positive | a viewer recovers |
| n/a | stages | | drawing happens only while running: `check` refuses a wrong argument (misuse), and `kavach build` checks the shaders, where a refusal is Kavach's own bug, never the program's (14.24) |

Drawing with it is shown in [pipeline](../pipeline/README.md), [set-clip](../set-clip/README.md) and [set-mask](../set-mask/README.md). Conformance: [frame-draw-gives-what-the-vertex-fn-takes](../../../conformance/15-gpu/frame-draw-gives-what-the-vertex-fn-takes.kav), [frame-draw-vertices-are-what-the-vertex-fn-takes](../../../conformance/15-gpu/frame-draw-vertices-are-what-the-vertex-fn-takes.kav), [gpu-a-vertex-and-instance-have-16-fields](../../../conformance/15-gpu/gpu-a-vertex-and-instance-have-16-fields.kav).
