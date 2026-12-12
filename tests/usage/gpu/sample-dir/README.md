# std.gpu.Texture.sample_dir

`texture.sample_dir(x, y, z) -> (Float32, Float32, Float32, Float32)` reads a cube map, a texture of 6 square layers (`gpu.texture(…, layers: 6)`, the faces `+x`, `-x`, `+y`, `-y`, `+z`, `-z`), in direction `(x, y, z)` from its middle: the face of the direction's largest part, at the spot where the direction meets it. Only the direction counts, not its length; `(0, 0, 0)` reads as `(1, 0, 0)`. In a `gpu fragment fn` and on the CPU alike; on a texture that isn't 6 square layers it is a panic (a contract). Spec [15.3](../../../../docs/spec/15-gpu/03-drawing.md#layers-and-cube-maps), [14.24](../../../../docs/spec/14-standard-library/24-gpu.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-sky-read-by-direction](basic-a-sky-read-by-direction.kav) | basic | positive | four directions read on the CPU, one of them `(0, 0, 0)` |
| [conformance: gpu-cube-map-is-read-by-direction](../../../conformance/15-gpu/gpu-cube-map-is-read-by-direction.kav) | basic | conformance | every face on the CPU and the GPU: already a conformance test, linked, not copied |
| [conformance: gpu-sample-dir-needs-a-cube](../../../conformance/15-gpu/gpu-sample-dir-needs-a-cube.kav) | fails | conformance | a texture of one layer |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | drawing is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
