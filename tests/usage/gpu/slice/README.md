# list slices on the GPU

`xs[a:b:step]` of a list in GPU memory (15.2) is made on the GPU, so a pipeline doesn't stop to copy the list back. A `map` of a slice reads its items in place. The results are the CPU's: the same `#k`, clamping and step. A slice in a `gpu fn` is a compile error. Spec [15.4](../../../../docs/spec/15-gpu/04-slicing-on-the-gpu.md#154-slicing-on-the-gpu), [2.19](../../../../docs/spec/02-types/19-indexing-and-slicing.md). Slices on the CPU are in the `list` group.

Where the slice is made doesn't change what it holds, so each case checks the CPU's items. `KAVACH_GPU=on` (15.2) runs the maps on the GPU at any length, so the lists are in GPU memory.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-slice-of-mapped-items](basic-a-slice-of-mapped-items.kav) | basic | positive | a slice of a mapped list |
| n/a | forms | | written as any slice is (2.19): the `list` group has the forms |
| n/a | layout | | made by the tool from other cases |
| n/a | inputs | | the ends and step are worked out on the CPU, as for any slice |
| [types-own-index-in-a-gpu-fn](types-own-index-in-a-gpu-fn.kav) | types | positive | a program's own `Index` in a `gpu fn` (Known-bug: not built) |
| n/a | nest | | [chain-slice-then-map-filter-sum](chain-slice-then-map-filter-sum.kav) has slices inside `print` |
| [chain-slice-then-map-filter-sum](chain-slice-then-map-filter-sum.kav) | chain | positive | `map` reads it in place; `filter`, `sum` |
| [places-a-kept-slice-after-a-loop](places-a-kept-slice-after-a-loop.kav) | places | positive | kept in a variable after a loop of maps |
| [mix-every-other-record](mix-every-other-record.kav) | mix | positive | every other record |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | whole, empty, `#2:`, backwards, clamped, by three |
| [misuse-a-slice-in-a-gpu-fn](misuse-a-slice-in-a-gpu-fn.kav) | misuse | negative | a slice in a `gpu fn` |
| n/a | fails | | a step worked out to 0: conformance `gpu-slice-step-of-zero-panics` |
| n/a | recipes | | [places-a-kept-slice-after-a-loop](places-a-kept-slice-after-a-loop.kav) is the pipeline a program writes |
| [stages-a-written-step-of-zero](stages-a-written-step-of-zero.kav) | stages | negative | a written step of 0 refused while compiling |

Already in the conformance tests ([tests/conformance/15-gpu](../../../conformance/15-gpu/README.md)): `gpu-slice-gives-the-cpus-items`, `gpu-map-reads-a-slice-in-place`, `gpu-slice-step-of-zero-panics`, `gpu-fn-has-no-slices`.

Not covered: slicing a tensor in GPU memory (15.4, not built). Its items are the CPU's, so no output would show where it was made.
