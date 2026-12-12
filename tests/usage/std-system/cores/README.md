# std.system.cores

`system.cores() -> Cores` gives `Cores(logical:, physical:)`: how many threads can run at once for this program, and the processor cores behind them. `physical` is never more than `logical`. It needs no capability ([spec 14.25](../../../../docs/spec/14-standard-library/25-system.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-one-worker-per-thread](basic-one-worker-per-thread.kav) | basic | positive | a pool sized from `logical`, in a `pub fn` with no `uses` |
| [conformance: system-says-what-machine-it-is](../../../conformance/14-standard-library/system-says-what-machine-it-is.kav) | basic | positive | the counts in `main` |
| n/a | forms | | it takes no arguments: one way to call it |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | inputs | | it takes no arguments |
| n/a | types | | it takes nothing and gives a value of one fixed type; it has no type parameter |
| [nest-physical-never-above-logical](nest-physical-never-above-logical.kav) | nest | positive | `physical <= logical` |
| [chain-half-the-threads](chain-half-the-threads.kav) | chain | positive | a field fed to arithmetic |
| [places-in-a-spawned-task.cases.toml](../places-in-a-spawned-task.cases.toml) | places | positive, 1 row | read in a helper a spawned task runs: row `cores` |
| [mix-in-a-record.cases.toml](../mix-in-a-record.cases.toml) | mix | positive, 1 row | checked into an anonymous record's field: row `cores` |
| n/a | edges | | no argument to push to an edge; the counts are the machine's |
| [misuse-cores-is-a-record](misuse-cores-is-a-record.kav) | misuse | negative | a `Cores` is not an `Int` |
| n/a | fails | | nothing here fails: what a system doesn't say comes back as `""`, 0 or an empty list (14.25) |
| [recipes-split-jobs-into-batches](recipes-split-jobs-into-batches.kav) | recipes | positive | one batch per thread, every job in a batch |
| [stages-free-in-a-test.cases.toml](../stages-free-in-a-test.cases.toml), row `std.system.cores` | stages | positive | free to read, so a `test` block given no capability may call it |
