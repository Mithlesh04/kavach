# std.gpu.Texture.sample_dir

`texture.sample_dir(x, y, z) -> (Float32, Float32, Float32, Float32)` reads a cube map, a texture of 6 square layers (`gpu.texture(…, layers: 6)`, the faces `+x`, `-x`, `+y`, `-y`, `+z`, `-z`), in direction `(x, y, z)` from its middle: the face of the direction's largest part, at the spot where the direction meets it. Only the direction counts, not its length; `(0, 0, 0)` reads as `(1, 0, 0)`. In a `gpu fragment fn` and on the CPU alike; on a texture that isn't 6 square layers it is a panic (a contract). Spec [15.3](../../../../docs/spec/15-gpu/03-drawing.md#layers-and-cube-maps), [14.24](../../../../docs/spec/14-standard-library/24-gpu.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-sky-read-by-direction](basic-a-sky-read-by-direction.kav) | basic | positive | four directions read on the CPU, one of them `(0, 0, 0)` |
| [conformance: gpu-cube-map-is-read-by-direction](../../../conformance/15-gpu/gpu-cube-map-is-read-by-direction.kav) | basic | conformance | every face on the CPU and the GPU: already a conformance test, linked, not copied |
| n/a | forms | | one way to write it: the three parts of a direction (15.3) |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what it means |
| [inputs-a-direction-worked-out](inputs-a-direction-worked-out.kav) | inputs | positive | a direction worked out |
| n/a | types | | it takes three `Float32`s and gives four (15.3), as every case shows |
| [nest-two-faces-added](nest-two-faces-added.kav) | nest | positive | two faces added |
| n/a | chain | | it gives a colour tuple, read by its parts, as nest shows |
| [places-in-a-fragment-fn](places-in-a-fragment-fn.kav) | places | positive | in a fragment fn |
| [mix-a-compass-in-a-loop](mix-a-compass-in-a-loop.kav) | mix | positive | a compass in a loop |
| [edges-equal-parts](edges-equal-parts.kav) | edges | positive | equal parts |
| [misuse-a-direction-of-two-parts](misuse-a-direction-of-two-parts.kav) | misuse | negative | a direction of two parts |
| [conformance: gpu-sample-dir-needs-a-cube](../../../conformance/15-gpu/gpu-sample-dir-needs-a-cube.kav) | fails | conformance | a texture of one layer |
| [fails-six-layers-not-square](fails-six-layers-not-square.kav) | fails | failure | six layers not square |
| [recipes-a-shiny-ball-reflects-the-sky](recipes-a-shiny-ball-reflects-the-sky.kav) | recipes | positive | a shiny ball reflects the sky |
| n/a | stages | | drawing happens only while running: `check` refuses a wrong argument (misuse), and `kavach build` checks the shaders, where a refusal is Kavach's own bug, never the program's (14.24) |
