# std.math.smoothstep

`math.smoothstep(edge0, edge1, x)` is for `Float32`, as a `gpu fn`: 0 at `edge0` and below, 1 at `edge1` and above, and a smooth step between, `t * t * (3 - 2 * t)` for `t` the part of the way from `edge0` to `edge1`, kept from 0 to 1 ([14.5](../../../../docs/spec/14-standard-library/05-math.md)). The cases call it on the CPU, where its values are exact for these inputs.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-halfway](basic-halfway.kav) | basic | positive | halfway is 0.5 |
| n/a | forms | | one form, `math.smoothstep(edge0, edge1, x)`: std.math has no method form of it |
| n/a | layout | | made by the tool from the other cases |
| [inputs-parameters](inputs-parameters.kav) | inputs | positive | edges and value from parameters |
| n/a | types | | for `Float32` only; a `Float` is the misuse case |
| [nest-in-mix](nest-in-mix.kav) | nest | positive | smoothstep inside mix |
| [chain-max](chain-max.kav) | chain | positive | smoothstep, then max |
| [places-gpu-fn](places-gpu-fn.kav) | places | positive | smoothstep inside a gpu fn |
| [mix-list-map](mix-list-map.kav) | mix | positive | smoothstep in the lambda of map |
| [mix-float32-record-method.cases.toml](../mix-float32-record-method.cases.toml) | mix | positive, 1 row | the row `smoothstep`: in a record's method on `Float32` fields, with `if`/`else` in a `for` loop |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | below, at and above both edges |
| [misuse-two-arguments](misuse-two-arguments.kav) | misuse | negative | the value left out |
| n/a | fails | | plain arithmetic on `Float32`s: it never panics |
| [recipes-fog-fade](recipes-fog-fade.kav) | recipes | positive | fog fading in with distance |
| [recipes-fade-in-intro](recipes-fade-in-intro.kav) | recipes | positive | a song's fade-in curve |
| [recipes-hover-glow](recipes-hover-glow.kav) | recipes | positive | a button's glow, frame by frame |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
| [conformance: math-smoothstep-and-mix](../../../conformance/14-standard-library/math-smoothstep-and-mix.kav) | basic | conformance | already a conformance test, linked, not copied |
