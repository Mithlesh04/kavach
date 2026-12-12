# std.gpu.Texture.sample_compare

`texture.sample_compare(u, v, depth) -> Float32`, in a `gpu fragment fn`, compares `depth` with a canvas's depths (`canvas.depths()`): 1 where `depth` is as near as the depth kept at `u`, `v` or nearer, 0 where it is farther, and between near an edge, as it blends the four depths nearest the spot. That is a shadow map. A texture read with `sample_compare` takes depths, and one read with `sample` a picture. Only the GPU reads depths: on the CPU it is a panic (a contract). Spec [15.3](../../../../docs/spec/15-gpu/03-drawing.md#shadow-maps), [14.24](../../../../docs/spec/14-standard-library/24-gpu.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-nearer-or-farther-than-the-light-saw](basic-nearer-or-farther-than-the-light-saw.kav) | basic | positive | a depth nearer than the one kept, and one farther |
| [conformance: gpu-shadow-map-darkens-what-is-behind](../../../conformance/15-gpu/gpu-shadow-map-darkens-what-is-behind.kav) | basic | conformance | a square's shadow, pixel by pixel: already a conformance test, linked, not copied |
| [conformance: gpu-texture-is-compared-or-sampled](../../../conformance/15-gpu/gpu-texture-is-compared-or-sampled.kav) | misuse | conformance | one texture read both ways |
| [conformance: gpu-depths-are-read-by-compare-only](../../../conformance/15-gpu/gpu-depths-are-read-by-compare-only.kav) | fails | conformance | depths given to a texture read with `sample` |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | drawing is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
