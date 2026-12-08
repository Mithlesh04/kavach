# stdlib/random/

`std.random`: random numbers behind the `Random` capability ([spec 14.15](../../docs/spec/14-standard-library/15-random.md)). The runtime gives 64 bits at a time from the operating system's secure generator, or from the test run's seed under `kavach test`; everything else is Kavach code. Keys need nothing from the runtime: their numbers are worked out from the key alone.

| File | Contents |
|---|---|
| `random.kav` | `random.int`, `random.float`, `random.bool`, `random.pick`, `random.shuffle`, `random.bytes`; keys ([decision 0181](../../docs/decisions/0181-keyed-random-numbers.md)): Threefry-2x32-20, `random.key`, `Key` and its `split`, `fold`, `uniform`, `normal`, `categorical` and `shuffle`, which need no capability; `word`, a key's word as a `gpu fn`, for `std.tensor`'s keyed tensors |
| `quantile.kav` | `std.random.quantile`: the `Float32` normal of one word of a key's numbers, from a frozen table with `+` and `*` only, so the GPU gives the same bits; the normal quantile in `Float`s (Wichura's AS241), and the test of the table's bound |
