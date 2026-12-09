# list.map on the GPU

`xs.map(f)` runs on the GPU when `f` is a `gpu fn` or a lambda made only of calls to `gpu fn`s, the list's items are of the four GPU types (or records and tuples of them), and the work is big enough; otherwise on the CPU, with the same results. `xs.map(f, on: device)` chooses the device. Spec [15.2](../../../../docs/spec/15-gpu/02-running-on-the-gpu.md#152-running-on-the-gpu), [15.6](../../../../docs/spec/15-gpu/06-choosing-a-gpu.md#156-choosing-a-gpu). `map` on the CPU is in the `list` group.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-gpu-fn-by-name](basic-gpu-fn-by-name.kav) | basic | positive | a `gpu fn` by name over `Float32`s |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | by name, lambdas passing numbers, captured values, a record's field, two calls |
| [nest-index-and-len](nest-index-and-len.kav) | nest | positive | read by index and `len` in a template |
| [chain-map-map-max](chain-map-map-max.kav) | chain | positive | two `map`s then `max` |
| [edges.matrix.toml](edges.matrix.toml) | edges | positive, full | empty, one and two items of `Int32`, `UInt32`, `Float32`; the whole-number types at their smallest and largest |
| [fails-uint32-below-zero](fails-uint32-below-zero.kav) | fails | failure | `0 - 1` in a `UInt32` panics |

Already in the conformance tests: overflow and division by zero panic, chained maps, `filter`, `sum`, `min`, `max`, slices of the result (`gpu-slice-gives-the-cpus-items`), slices read in place, `on:` takes a device, not a number (`gpu-map-on-takes-a-device`), `on gpu(n)`, a missing device ([tests/conformance/15-gpu](../../../conformance/15-gpu/README.md)).
