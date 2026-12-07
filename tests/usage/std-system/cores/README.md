# std.system.cores

`system.cores() -> Cores` gives `Cores(logical:, physical:)`: how many threads can run at once for this program, and the processor cores behind them. `physical` is never more than `logical`. It needs no capability ([spec 14.25](../../../../docs/spec/14-standard-library/25-system.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-one-worker-per-thread](basic-one-worker-per-thread.kav) | basic | positive | a pool sized from `logical`, in a `pub fn` with no `uses` |
| n/a | inputs | | it takes no arguments |
| [nest-physical-never-above-logical](nest-physical-never-above-logical.kav) | nest | positive | `physical <= logical` |
| [chain-half-the-threads](chain-half-the-threads.kav) | chain | positive | a field fed to arithmetic |
| n/a | edges | | no argument to push to an edge; the counts are the machine's |
| [misuse-cores-is-a-record](misuse-cores-is-a-record.kav) | misuse | negative | a `Cores` is not an `Int` |
| [recipes-split-jobs-into-batches](recipes-split-jobs-into-batches.kav) | recipes | positive | one batch per thread, every job in a batch |
| [conformance: system-says-what-machine-it-is](../../../conformance/14-standard-library/system-says-what-machine-it-is.kav) | basic | positive | the counts in `main` |
| [stages-free-in-a-test.cases.toml](../stages-free-in-a-test.cases.toml), row `std.system.cores` | stages | positive | free to read, so a `test` block given no capability may call it |
