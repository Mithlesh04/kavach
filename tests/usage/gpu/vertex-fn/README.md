# gpu vertex fn

`gpu vertex fn name(vertex, instance?, shared?) -> R` works out where each corner of a triangle goes: it takes the vertex, then the instance and the value shared by the draw when the draw has them, and gives a record whose field `position` is four `Float32`s (x and y from -1 to 1, depth, `w`). Its other `Float32` fields go to the `gpu fragment fn`, blended between the corners. It follows the rules of a `gpu fn` (15.1) and is an ordinary function on the CPU too. `gpu.pipeline(v, f)` puts it together with a fragment fn. Spec [15.3](../../../../docs/spec/15-gpu/03-drawing.md#153-drawing), [14.24](../../../../docs/spec/14-standard-library/24-gpu.md).

Drawing is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-called-on-the-cpu](basic-called-on-the-cpu.kav) | basic | positive | called as a plain function, it gives the position and the value for the fragment fn |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |

Drawing with it is shown in [pipeline](../pipeline/README.md), [set-clip](../set-clip/README.md) and [set-mask](../set-mask/README.md). Conformance: [frame-draw-gives-what-the-vertex-fn-takes](../../../conformance/15-gpu/frame-draw-gives-what-the-vertex-fn-takes.kav), [frame-draw-vertices-are-what-the-vertex-fn-takes](../../../conformance/15-gpu/frame-draw-vertices-are-what-the-vertex-fn-takes.kav), [gpu-a-vertex-and-instance-have-16-fields](../../../conformance/15-gpu/gpu-a-vertex-and-instance-have-16-fields.kav).
