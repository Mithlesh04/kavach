# list.map on the GPU

`xs.map(f)` runs on the GPU when `f` is a `gpu fn` or a lambda made only of calls to `gpu fn`s, the list's items are of the four GPU types (or records and tuples of them), and the work is big enough; otherwise on the CPU, with the same results. A range of `Int32`s or `UInt32`s maps the same way. `xs.map(f, on: device)` chooses the device. Spec [15.2](../../../../docs/spec/15-gpu/02-running-on-the-gpu.md#152-running-on-the-gpu), [15.6](../../../../docs/spec/15-gpu/06-choosing-a-gpu.md#156-choosing-a-gpu). `map` on the CPU is in the `list` group.

`map` on the GPU is stable (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features) lists only drawing, kernels and atomics), so it has every category.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-gpu-fn-by-name](basic-gpu-fn-by-name.kav) | basic | positive | a `gpu fn` by name over `Float32`s |
| [forms-name-lambda-and-range](forms-name-lambda-and-range.kav) | forms | positive | by name or through a lambda, over a list or a range |
| n/a | layout | | made by the tool from the other cases; no line break changes a `map`'s meaning |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | by name, lambdas passing numbers, captured values, a record's field, two calls |
| [types.cases.toml](types.cases.toml) | types | positive, 5 rows | from one GPU type to another, and to a tuple |
| [types-records-in-and-out](types-records-in-and-out.kav) | types | positive | a list of records, whole items at a time |
| [nest-index-and-len](nest-index-and-len.kav) | nest | positive | read by index and `len` in a template |
| [chain-map-map-max](chain-map-map-max.kav) | chain | positive | two `map`s then `max` |
| [places-in-a-test-block](places-in-a-test-block.kav) | places | positive | in a `test` block |
| [places-in-a-match-arm](places-in-a-match-arm.kav) | places | positive | the value of a `match` arm |
| [mix.cases.toml](mix.cases.toml) | mix | positive, 8 rows | with `if`, `for`, `while`, `filter`, `sum`, a template, `??` and `if let` |
| [edges.matrix.toml](edges.matrix.toml) | edges | positive, full | empty, one and two items of `Int32`, `UInt32`, `Float32`; the whole-number types at their smallest and largest |
| [misuse-gpu-fn-of-another-type](misuse-gpu-fn-of-another-type.kav) | misuse | negative | a `gpu fn` of `Float32` over `Int32`s |
| [fails-uint32-below-zero](fails-uint32-below-zero.kav) | fails | failure | `0 - 1` in a `UInt32` panics |
| [recipes-move-a-swarm-each-frame](recipes-move-a-swarm-each-frame.kav) | recipes | positive | dots moved and bounced each frame |
| [stages-contract-checked-by-test](stages-contract-checked-by-test.kav) | stages | positive | its function's contract under a run and under `kavach test` |
| [stages.cases.toml](stages.cases.toml) | stages | positive, 5 rows | the same list whatever `KAVACH_GPU` says |

Already in the conformance tests: overflow and division by zero panic, chained maps, `filter`, `sum`, `min`, `max`, a range's map, maps in a loop, slices of the result (`gpu-slice-gives-the-cpus-items`), slices read in place, `on:` takes a device, not a number (`gpu-map-on-takes-a-device`), `on gpu(n)`, a missing device ([tests/conformance/15-gpu](../../../conformance/15-gpu/README.md)).
