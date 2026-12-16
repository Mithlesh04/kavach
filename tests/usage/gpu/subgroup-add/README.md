# std.gpu.subgroup_add

`gpu.subgroup_add(x)`, in a `gpu kernel fn`'s own body, gives the sum of `x` (an `Int32` or a `UInt32`) over the numbers of the subgroup that runs the call: 4 to 128 numbers, by the GPU. It is used only where `gpu.features().subgroups` is `true`, so every case has a plain kernel or a value for the other GPUs. Which numbers share a subgroup is the GPU's choice, so each case prints only what is the same for all of them. Spec [15.8](../../../../docs/spec/15-gpu/08-gpu-features.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): covered in every category, as a stable item is ([format.md](../../format.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-sum-of-scores](basic-a-sum-of-scores.kav) | basic | positive | each subgroup adds its sum once |
| n/a | forms | | it has one form: the call with one value |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 3 rows | an item, its own number times its item, a `gpu fn`'s result |
| [types.cases.toml](types.cases.toml) | types | positive, 5 rows | `Int32` and `UInt32`, up to their limits |
| [nest-in-a-condition](nest-in-a-condition.kav) | nest | positive | inside an `if`'s condition |
| [chain-then-clamp](chain-then-clamp.kav) | chain | positive | then `clamp` |
| [places-in-a-loop](places-in-a-loop.kav) | places | positive | in a loop in the kernel |
| [mix-only-some-numbers.cases.toml](mix-only-some-numbers.cases.toml) | mix | positive, 4 rows | in a branch, after an early `return`, with nobody taking part |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | no numbers, one, 129, a hundred thousand |
| [misuse-in-a-gpu-fn-the-kernel-calls](misuse-in-a-gpu-fn-the-kernel-calls.kav) | misuse | negative | in a `gpu fn` the kernel calls |
| [misuse-outside-a-kernel](misuse-outside-a-kernel.kav) | misuse | negative | in code of the CPU |
| [fails-the-total-overflows](fails-the-total-overflows.kav) | fails | failure | a sum past the largest `Int32` |
| [recipes-the-mean-rating](recipes-the-mean-rating.kav) | recipes | positive | ratings added up and counted |
| [stages-wherever-it-runs.cases.toml](stages-wherever-it-runs.cases.toml) | stages | positive, 3 rows | the same total for each `KAVACH_GPU` |
| [conformance: gpu-subgroups-add-each-subgroup-once](../../../conformance/15-gpu/gpu-subgroups-add-each-subgroup-once.kav) | mix | conformance | with the other subgroup calls |
