# std.system.gpus

`system.gpus() -> [GpuInfo]` lists each GPU the program could use, discrete ones first, then integrated, the rest last: `GpuInfo(name:, vendor:, kind:, backend:)`. They are listed once, so a device's number stays the same while the program runs. It needs `System` ([spec 14.25](../../../../docs/spec/14-standard-library/25-system.md)). Which GPUs a machine has is its own, so cases print only what holds for any list, or set `KAVACH_FAKE_GPUS` with `Env:` and print the list it gives.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-count-discrete](basic-count-discrete.kav) | basic | positive | the discrete ones are a part of the list |
| [conformance: system-gpus-come-discrete-first](../../../conformance/14-standard-library/system-gpus-come-discrete-first.kav) | basic | positive | the order of kinds |
| n/a | forms | | it takes no arguments: one way to call it |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs-fake-gpus-from-env](inputs-fake-gpus-from-env.kav) | inputs | positive | `KAVACH_FAKE_GPUS` gives the list, ranked discrete first |
| n/a | types | | it takes nothing and gives a value of one fixed type; it has no type parameter |
| [nest-names-as-a-list](nest-names-as-a-list.kav) | nest | positive | inside a `map` |
| [chain-backends](chain-backends.kav) | chain | positive | filtered and counted in one chain |
| [places-in-a-spawned-task.cases.toml](../places-in-a-spawned-task.cases.toml) | places | positive, 1 row | read in a helper a spawned task runs: row `gpus` |
| [mix-in-a-record.cases.toml](../mix-in-a-record.cases.toml) | mix | positive, 1 row | checked into an anonymous record's field: row `gpus` |
| [edges-listed-once](edges-listed-once.kav) | edges | positive | a second call gives the same list |
| [misuse-needs-system](misuse-needs-system.kav) | misuse | negative | a `pub fn` without `uses System` |
| n/a | fails | | nothing here fails: what a system doesn't say comes back as `""`, 0 or an empty list (14.25) |
| [recipes-pick-the-gpu-for-work](recipes-pick-the-gpu-for-work.kav) | recipes | positive | the first discrete or integrated GPU, or the processor; the GPUs from `KAVACH_FAKE_GPUS` |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.system.gpus` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
