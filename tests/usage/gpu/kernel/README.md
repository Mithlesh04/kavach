# gpu kernel fn

`gpu kernel fn name(i: Int32, lists…, values…)` writes lists on the GPU. `gpu.run(kernel, n, args…)` runs it once for each number from 0 to `n - 1`; its `inout` lists change and stay in GPU memory. In it, `gpu.atomic_add`, `atomic_min`, `atomic_max` and `compare_exchange` change one item safely while other runs change it too. Spec [15.7](../../../../docs/spec/15-gpu/07-lists-kept-on-the-gpu.md#157-lists-kept-on-the-gpu), [14.24](../../../../docs/spec/14-standard-library/24-gpu.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it is covered in every category, as a stable item is, and its cases are rewritten when it changes ([format.md](../../format.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-writes-each-item](basic-writes-each-item.kav) | basic | positive | each run doubles its item |
| [forms-run-or-called-directly](forms-run-or-called-directly.kav) | forms | positive | run or called directly |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what it means |
| [inputs-values-after-the-lists](inputs-values-after-the-lists.kav) | inputs | positive | values after the lists |
| [types-a-list-of-records](types-a-list-of-records.kav) | types | positive | a list of records |
| [nest-a-gpu-fn-inside](nest-a-gpu-fn-inside.kav) | nest | positive | a gpu fn inside |
| [chain-one-run-after-another](chain-one-run-after-another.kav) | chain | positive | one run after another |
| [places-in-a-loop-and-a-task](places-in-a-loop-and-a-task.kav) | places | positive | in a loop and a task |
| [mix-atomic-add-counts](mix-atomic-add-counts.kav) | mix | positive | atomic add counts |
| [mix-flags-from-a-branch](mix-flags-from-a-branch.kav) | mix | positive | flags from a branch |
| [edges-no-runs-and-one-run](edges-no-runs-and-one-run.kav) | edges | positive | no runs and one run |
| [misuse-atomic-outside-a-kernel](misuse-atomic-outside-a-kernel.kav) | misuse | negative | atomic outside a kernel |
| [misuse-first-parameter-not-int32](misuse-first-parameter-not-int32.kav) | misuse | negative | first parameter not int32 |
| [misuse-group-on-a-safe-kernel](misuse-group-on-a-safe-kernel.kav) | misuse | negative | group on a safe kernel |
| [fails-a-count-below-zero](fails-a-count-below-zero.kav) | fails | failure | a count below zero |
| [fails-index-out-of-range](fails-index-out-of-range.kav) | fails | failure | index out of range |
| [recipes-a-histogram-of-scores](recipes-a-histogram-of-scores.kav) | recipes | positive | a histogram of scores |
| [recipes-first-finisher-takes-the-prize](../compare-exchange/recipes-first-finisher-takes-the-prize.kav) | recipes | positive | first finisher takes the prize |
| [stages-a-written-count-below-zero](stages-a-written-count-below-zero.kav) | stages | negative | a written count below zero |
