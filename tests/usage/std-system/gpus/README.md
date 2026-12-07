# std.system.gpus

`system.gpus() -> [GpuInfo]` lists each GPU the program could use, discrete ones first, then integrated, the rest last: `GpuInfo(name:, vendor:, kind:, backend:)`. They are listed once, so a device's number stays the same while the program runs. It needs `System` ([spec 14.25](../../../../docs/spec/14-standard-library/25-system.md)). Which GPUs a machine has is its own, so cases print only what holds for any list, or set `KAVACH_FAKE_GPUS` with `Env:` and print the list it gives.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-count-discrete](basic-count-discrete.kav) | basic | positive | the discrete ones are a part of the list |
| [inputs-fake-gpus-from-env](inputs-fake-gpus-from-env.kav) | inputs | positive | `KAVACH_FAKE_GPUS` gives the list, ranked discrete first |
| [nest-names-as-a-list](nest-names-as-a-list.kav) | nest | positive | inside a `map` |
| [chain-backends](chain-backends.kav) | chain | positive | filtered and counted in one chain |
| [edges-listed-once](edges-listed-once.kav) | edges | positive | a second call gives the same list |
| [misuse-needs-system](misuse-needs-system.kav) | misuse | negative | a `pub fn` without `uses System` |
| [recipes-pick-the-gpu-for-work](recipes-pick-the-gpu-for-work.kav) | recipes | positive | the first discrete or integrated GPU, or the processor; the GPUs from `KAVACH_FAKE_GPUS` |
| [conformance: system-gpus-come-discrete-first](../../../conformance/14-standard-library/system-gpus-come-discrete-first.kav) | basic | positive | the order of kinds |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.system.gpus` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
