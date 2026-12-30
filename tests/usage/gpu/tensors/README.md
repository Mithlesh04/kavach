# gpu tensors

`std.tensor`'s operations run on the GPU when a tensor's numbers are in GPU memory already, with no code changed. The result stays there until the CPU reads it. `KAVACH_GPU` sends them there or keeps them away, in a program that uses the GPU. Every result is the CPU's: the cases print whole numbers and `Float32`s that are exact. Spec [15.10](../../../../docs/spec/15-gpu/10-tensors-on-the-gpu.md), [14.33](../../../../docs/spec/14-standard-library/33-tensor/README.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): covered in every category, as a stable item is ([format.md](../../format.md)). The tensor methods themselves are in [std-tensor](../../std-tensor/README.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-two-steps](basic-two-steps.kav) | basic | positive | `*` and `+` on a list a GPU map made |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 3 rows | the numbers are there from a map, from a kernel, or by `KAVACH_GPU=on` |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 6 rows | the right side a number, a row, a column, the same tensor, another result |
| [types.cases.toml](types.cases.toml) | types | positive, 18 rows | each operation of 15.10's table, on `Float32`, `Int32`, `UInt32` and masks |
| [types-floats-stay-on-the-cpu](types-floats-stay-on-the-cpu.kav) | types | positive | `Float` and `Int` tensors stay on the CPU |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 4 rows | read in a template, a condition, a list literal, `==` |
| [chain-ten-steps](chain-ten-steps.kav) | chain | positive | `reshape`, `+`, `@`, `transpose`, `sum` in one chain |
| [places.cases.toml](places.cases.toml) | places | positive, 4 rows | a loop, a function, a task, a lambda |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 4 rows | a number set on the CPU, a record of tensors, back into a `gpu fn`, a `match` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 8 rows | one number and none, the largest whole numbers, `NaN`, `-0.0`, an exact sum |
| [misuse.cases.toml](misuse.cases.toml) | misuse | negative, 2 rows | two kinds of numbers, a mean of `Int32`s |
| [misuse-a-tensor-in-a-gpu-fn](misuse-a-tensor-in-a-gpu-fn.kav) | misuse | negative | a `gpu fn` that takes a tensor |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 5 rows | overflow, division by zero, a conversion that doesn't fit, shapes that don't |
| [recipes-a-layer-of-a-network](recipes-a-layer-of-a-network.kav) | recipes | positive | one layer of a small network |
| [recipes-scale-each-column](recipes-scale-each-column.kav) | recipes | positive | a table's columns scaled to 0 to 1 |
| [stages-wherever-it-runs.cases.toml](stages-wherever-it-runs.cases.toml) | stages | positive, 3 rows | the same results for each `KAVACH_GPU` |
