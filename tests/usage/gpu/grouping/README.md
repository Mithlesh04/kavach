# grouping and tables on the GPU

The methods that group, count, summarize and join a list (14.2) run on the GPU, and a table's (14.34) too, when the items are of the four GPU types or records and tuples of them, every lambda fits a `gpu fn`, and the work is big enough. Otherwise they run on the CPU. Either way the results are the same, in the same order. Spec [15.5](../../../../docs/spec/15-gpu/05-grouping-and-tables.md#155-grouping-and-tables-on-the-gpu).

15.5 is *not built yet*. Its results are the CPU's, which these cases check, so they pass on the CPU today and need no `Known-bug:` line: they show nothing about where they ran. `KAVACH_GPU=on` (15.2) makes them run on the GPU once 15.5 is built.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-count-by-sensor](basic-count-by-sensor.kav) | basic | positive | `count_by` a `UInt32` key |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 5 rows | each reduction per key: `len`, `sum`, `count`, `max_by`, `min_by` |
| n/a | layout | | made by the tool from other cases |
| n/a | inputs | | the items are a list or a table, as the other cases show |
| n/a | types | | the four GPU types and records of them, in every case |
| [nest-the-strongest-hit](nest-the-strongest-hit.kav) | nest | positive | `max_by` with a tie, inside `print` |
| [chain-a-sum-per-key](chain-a-sum-per-key.kav) | chain | positive | `group_by`, `map_values`, `sum`: one pass |
| n/a | places | | where the work runs is chosen by size, not by where the code is |
| [mix-mean-and-sort-by](mix-mean-and-sort-by.kav) | mix | positive | `mean` and `sort_by` |
| [mix-a-join-on-sensor-ids](mix-a-join-on-sensor-ids.kav) | mix | positive | `inner_join` on `UInt32` keys |
| [mix-a-table](mix-a-table.kav) | mix | positive | a table's sum per key |
| [edges-float-keys](edges-float-keys.kav) | edges | positive | `0.0` and `-0.0`, NaN |
| [edges-unique-keeps-the-first-seen](edges-unique-keeps-the-first-seen.kav) | edges | positive | `unique` in first-seen order |
| [edges-a-sum-per-key-past-int32](edges-a-sum-per-key-past-int32.kav) | edges | positive | an `Int32` sum per key past `Int32`: totals are `Int`s |
| n/a | misuse | | 15.5 refuses nothing: what doesn't fit the GPU runs on the CPU |
| n/a | fails | | whole-number totals are `Int`s (14.2), so a sum per key of 32-bit items doesn't overflow |
| n/a | recipes | | the cases above are the work 15.5 is for |
| n/a | stages | | the same results at every stage, as on the CPU |

Not covered: `describe`'s quartiles and `median` on the GPU. Their order is the CPU's (15.5), and their results are in the `list` group.
