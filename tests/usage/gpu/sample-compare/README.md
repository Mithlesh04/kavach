# std.gpu.Texture.sample_compare

`texture.sample_compare(u, v, depth) -> Float32`, in a `gpu fragment fn`, compares `depth` with a canvas's depths (`canvas.depths()`): 1 where `depth` is as near as the depth kept at `u`, `v` or nearer, 0 where it is farther, and between near an edge, as it blends the four depths nearest the spot. That is a shadow map. A texture read with `sample_compare` takes depths, and one read with `sample` a picture. Only the GPU reads depths: on the CPU it is a panic (a contract). Spec [15.3](../../../../docs/spec/15-gpu/03-drawing.md#shadow-maps), [14.24](../../../../docs/spec/14-standard-library/24-gpu.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-nearer-or-farther-than-the-light-saw](basic-nearer-or-farther-than-the-light-saw.kav) | basic | positive | a depth nearer than the one kept, and one farther |
| [conformance: gpu-shadow-map-darkens-what-is-behind](../../../conformance/15-gpu/gpu-shadow-map-darkens-what-is-behind.kav) | basic | conformance | a square's shadow, pixel by pixel: already a conformance test, linked, not copied |
| n/a | forms | | one way to write it: a spot and a depth (15.3) |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what it means |
| [inputs-a-depth-moved-nearer](inputs-a-depth-moved-nearer.kav) | inputs | positive | a depth moved nearer |
| n/a | types | | it takes three `Float32`s and gives one, from 0 to 1 (15.3) |
| [nest-in-the-colour](nest-in-the-colour.kav) | nest | positive | in the colour |
| n/a | chain | | it gives a number used in a colour, as nest shows |
| n/a | places | | only a fragment fn reads depths (15.3): every case calls it there |
| [mix-surfaces-in-a-loop](mix-surfaces-in-a-loop.kav) | mix | positive | surfaces in a loop |
| [edges-as-near-and-never-drawn](edges-as-near-and-never-drawn.kav) | edges | positive | as near and never drawn |
| [conformance: gpu-texture-is-compared-or-sampled](../../../conformance/15-gpu/gpu-texture-is-compared-or-sampled.kav) | misuse | conformance | one texture read both ways |
| [misuse-read-both-ways](misuse-read-both-ways.kav) | misuse | negative | read both ways |
| [conformance: gpu-depths-are-read-by-compare-only](../../../conformance/15-gpu/gpu-depths-are-read-by-compare-only.kav) | fails | conformance | depths given to a texture read with `sample` |
| [fails-on-the-cpu](fails-on-the-cpu.kav) | fails | failure | on the cpu |
| [recipes-a-post-shadows-the-ground](recipes-a-post-shadows-the-ground.kav) | recipes | positive | a post shadows the ground |
| n/a | stages | | only the GPU reads depths: `check` refuses reading one texture both ways (misuse), and a call on the CPU fails while running (fails) |
