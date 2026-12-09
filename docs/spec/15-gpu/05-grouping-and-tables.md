# 15.5 Grouping and tables on the GPU

*Not built yet.*

The methods that group, count, summarize and join a list (14.2) run on the GPU too, and so do a table's (14.34) ([decision 0135](../../decisions/0135-tables-and-grouping.md)). They follow the rules of 15.2: the items are of the four types, or records and tuples of them; every lambda fits a `gpu fn`; and the work is big enough. Otherwise they run on the CPU. Either way the results are the same, in the same order.

```kavach
type Hit {
    sensor: UInt32
    energy: Int32
}

const per_sensor = hits.count_by(.sensor)                                      // on the GPU
const energy = hits.group_by(.sensor).map_values(g => g.sum(.energy))          // one pass: no groups made
const strongest = hits.max_by(.energy)
```

- **Grouping.** `count_by`, `unique` and `unique_by` run on the GPU, with keys of the four types or tuples of them; `Float32` keys follow the rules of 2.2 (`0.0` and `-0.0` one key, NaN one key). The keys come back in the order first seen, as on the CPU.
- **A reduction per key.** `group_by(key).map_values(g => …)`, where the lambda is `g.len()`, `g.sum(f)`, `g.count(test)`, `g.min_by(f)` or `g.max_by(f)`, runs as one pass, as chained `map`s do (15.2): the groups are never made. A whole-number sum is checked as `sum` is in 15.2: if a running sum would leave its type as the CPU adds the group in order, the CPU adds that group again, so the panic names the same item and line.
- **Sums and means.** `sum` and `mean` of `Int32`, `UInt32` and `Float32` run on the GPU, per key too: the exact sum is the same in any order (14.2), and the one rounded division is done on the CPU. `var` and `std` add their squared differences exactly too.
- **Order.** `min_by`, `max_by`, `median`, the quartiles of `describe`, and `sort_by` sort or compare on the GPU, which is exact, so they pick the same items as the CPU; ties go to the first item, as on the CPU.
- **Joins.** `inner_join` and `left_join` with keys of the four types match on the GPU. The `row` lambda runs on the GPU when it fits a `gpu fn`, and on the CPU otherwise. The rows come in the CPU's order: that of `items`, then that of `other`.
- A result stays in GPU memory until the CPU reads it, as a `map`'s does ([decision 0055](../../decisions/0055-gpu-results-stay-until-read.md)). `KAVACH_GPU=check` (15.2) runs both and compares them.
