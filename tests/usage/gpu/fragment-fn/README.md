# gpu fragment fn

`gpu fragment fn name(input, shared?, textures…) -> (Float32, Float32, Float32, Float32)` gives the colour of each pixel inside a triangle: red, green, blue and opacity, each from 0 to 1, as four `Float32`s or a `Vec4<Float32>`, or several colours for several pictures at once. It takes what the `gpu vertex fn` gives, then the draw's shared value if it reads it. It follows the rules of a `gpu fn` (15.1) and is an ordinary function on the CPU too; `math.fwidth` works only in it. Spec [15.3](../../../../docs/spec/15-gpu/03-drawing.md#153-drawing), [14.24](../../../../docs/spec/14-standard-library/24-gpu.md).

Drawing is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-called-on-the-cpu](basic-called-on-the-cpu.kav) | basic | positive | called as a plain function, it gives the pixel's colour |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |

Drawing with it is shown in [pipeline](../pipeline/README.md), [set-premultiplied](../set-premultiplied/README.md) and [clear-mask](../clear-mask/README.md). Conformance: [frame-draw-gives-the-textures-its-fragment-fn-reads](../../../conformance/15-gpu/frame-draw-gives-the-textures-its-fragment-fn-reads.kav), [gpu-blend-adds-and-multiplies](../../../conformance/15-gpu/gpu-blend-adds-and-multiplies.kav).
