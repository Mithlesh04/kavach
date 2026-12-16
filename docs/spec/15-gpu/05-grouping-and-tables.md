# 15.5 Grouping and tables on the GPU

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

- **Filtering rows.** `filter` of a list of records or tuples of the four types runs on the GPU as `filter` of numbers does (15.2), with a lambda that fits a `gpu fn`, `.energy > 0` too. The GPU tests each row and gives back the places of the rows it keeps; the CPU then takes those rows, in their order, so the result is on the CPU ([decision 0240](../../decisions/0240-grouping-on-the-gpu.md)).
- **A sum per key.** `items.group_by(key).map_values(g => g.sum(f))`, where `key` gives an `Int32`, a `UInt32`, a `Float32` or a `Bool` and `f` gives an `Int32`, a `UInt32` or a `Float32`, runs as one pass on the GPU: the groups are never made ([decision 0240](../../decisions/0240-grouping-on-the-gpu.md)). Both lambdas fit a `gpu fn`. Whole-number totals are `Int`s (14.2): when one leaves `f`'s type on the GPU, the CPU works them out. The keys come back in the order first seen, as on the CPU.
    - A whole-number sum is checked as `sum` is in 15.2: if a running sum could leave its type as the CPU adds the group in order, the CPU does the whole call again, in order, so a panic names the same item and line. The GPU adds each key's items above zero and below zero apart, exactly; when neither part leaves the type, no running sum can.
    - A `Float32` sum is exact and rounded once, as on the CPU (14.2), so the GPU's order of adding can't change its bits.
    - Like `sum` and `filter` (15.2), it runs on the GPU when the items are in GPU memory already, or with `KAVACH_GPU=on`. With more different keys than the GPU's table holds, the CPU does the call; the result is the same.
    - *Not built yet:* keys of tuples.
- **Grouping.** `count_by`, `unique` and `unique_by` run on the GPU, with keys of the four types or tuples of them; `Float32` keys follow the rules of 2.2 (`0.0` and `-0.0` one key, NaN one key). The keys come back in the order first seen, as on the CPU, each as its first item has it: `-0.0` when the first of the zeros is `-0.0`. `unique()` takes the items themselves as keys. The GPU finds each key's first place; the CPU takes those rows, as `filter` does, so the rows are the list's own ([decision 0241](../../decisions/0241-counts-and-first-rows-on-the-gpu.md)). The rules of when are those of a sum per key. *Not built yet:* keys of tuples, and `unique()` of records.

    ```kavach
    const per_sensor = hits.count_by(.sensor)                  // {7: 2, 2: 1}
    const first = hits.unique_by(h => h.weight)                // the first hit of each weight
    ```

- **A reduction per key.** `group_by(key).map_values(g => …)`, where the lambda is `g.len()`, `g.count(test)`, `g.min_by(f)` or `g.max_by(f)`, runs as one pass, as a sum per key does. Both lambdas fit a `gpu fn`; a key that no item passes the test for still comes back, with 0, as on the CPU. *Not built yet:* `g.min_by(f)` and `g.max_by(f)`.
- **Sums and means.** `sum` and `mean` of `Int32`, `UInt32` and `Float32` run on the GPU, per key too: the exact sum is the same in any order (14.2), and the one rounded division is done on the CPU. `var` and `std` add their squared differences exactly too. *Not built yet* past `sum` of whole numbers (15.2) and the sum per key.
- **Order.** `min_by`, `max_by`, `median`, the quartiles of `describe`, and `sort_by` sort or compare on the GPU, which is exact, so they pick the same items as the CPU; ties go to the first item, as on the CPU. *Not built yet.*
- **Joins.** `inner_join` and `left_join` with keys of the four types match on the GPU. The `row` lambda runs on the GPU when it fits a `gpu fn`, and on the CPU otherwise. The rows come in the CPU's order: that of `items`, then that of `other`. *Not built yet.*
- **Tables.** A table's `filter` and its sum per key run as those of its rows do (14.34): `sensors.filter(.energy > 0)` on a `Table<Hit>` gives a `Table<Hit>`.
- **Seeing where it ran.** With `KAVACH_PAR_LOG` set, the program prints a line on standard error for each piece of work it sends to a GPU, `kavach: GPU 0 runs 4096 items`, for every `map`, reduction and method of this chapter. A test of work that must run on the GPU looks for it, as the results alone are the same on the CPU.
- A result stays in GPU memory until the CPU reads it, as a `map`'s does ([decision 0055](../../decisions/0055-gpu-results-stay-until-read.md)). `KAVACH_GPU=check` (15.2) runs both and compares them. *Not built yet* for the methods of this section: their results come back to the CPU, and `KAVACH_GPU=check` runs them on the CPU only.
