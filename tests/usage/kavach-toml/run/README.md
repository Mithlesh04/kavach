# kavach-toml/run

`[run]`: how the program runs. `cores` caps the cores it uses ([4.9](../../../../docs/spec/04-control-flow.md#49-where-a-loop-runs)), `threads` the `on threads` rounds running at once, `gpu` where a `gpu fn`'s `map` runs ([15.2](../../../../docs/spec/15-gpu/02-running-on-the-gpu.md#152-running-on-the-gpu), [15.6](../../../../docs/spec/15-gpu/06-choosing-a-gpu.md#156-choosing-a-gpu)), and `watch_nan` the NaN watch ([5.9](../../../../docs/spec/05-errors.md#59-watching-for-nan)). How the environment variables beat these keys is in [env/](../env/README.md). Conformance tests cover `threads = 1` ([run-threads-caps-on-threads-rounds](../../../conformance/04-control-flow/run-threads-caps-on-threads-rounds/src/main.kav)) and the NaN watch's messages ([05-errors](../../../conformance/05-errors/README.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-cores](basic-cores.kav) | basic | positive | `cores = 1`: `system.cores()` says 1 |
| [mix-cores-and-on-cores](mix-cores-and-on-cores.kav) | mix | positive | `on cores(8)` under `cores = 1` |
| [basic-threads](basic-threads.kav) | basic | positive | `threads = 2` keeps the one-core result |
| [basic-gpu-cpu.cases.toml](basic-gpu-cpu.cases.toml) | basic | positive, 4 rows | `gpu = "cpu"` or `"off"`, in any case |
| [basic-gpu-device.cases.toml](basic-gpu-device.cases.toml) | basic | positive, 5 rows | `gpu = "auto"`, `"low-power"` or `"0"`, on a machine's GPU |
| [fails-gpu-missing-device](fails-gpu-missing-device.kav) | fails | failure | a device the machine doesn't have: exit code 1 |
| [basic-watch-nan-off.cases.toml](basic-watch-nan-off.cases.toml) | basic | positive, 2 rows | `watch_nan` left out or `false` |
| [fails-watch-nan-subtract](fails-watch-nan-subtract.kav) | fails | failure | `inf - inf` panics under the watch |
| [mix-watch-nan-list-sum](mix-watch-nan-list-sum.kav) | mix | positive | list methods aren't watched |
| [mix-watch-nan-under-test](mix-watch-nan-under-test.kav) | mix | positive | `kavach test` doesn't watch |
| [misuse-unknown-key.cases.toml](misuse-unknown-key.cases.toml) | misuse | negative, 5 rows | keys `[run]` doesn't have, `tasks` among them |
| [mix.matrix.toml](mix.matrix.toml) | mix | positive | every key together, at 1, 2 and all cores |
| [recipes-lab-mean](recipes-lab-mean.kav) | recipes | positive | a lab keeps the NaN watch on, and its mean guards the empty list |
| [recipes-region-totals-on-two-cores](recipes-region-totals-on-two-cores.kav) | recipes | positive | `cores = 2`, a slot per region |
| [recipes-a-thumbnail-pool](recipes-a-thumbnail-pool.kav) | recipes | positive | `threads = 4` caps `on threads(8)` |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 8 rows | `cores = 1` under a header, as a dotted key, an inline table, and as hex, octal, binary and `+1` |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 10 rows | each kind of value of `cores`, `threads`, `watch_nan` and `gpu` gives the one-core results |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | `threads = 1` with nested loops, and very large `cores` and `threads` |
| [places-workspace-root](places-workspace-root.kav) | places | positive | `[run]` in a workspace root that is a package applies to its program |
| [places-member-keeps-its-run](places-member-keeps-its-run.kav) | places | positive | a member's `watch_nan` doesn't reach the root's program |
| n/a | types | | each key takes one TOML type (10.11): a whole number for `cores` and `threads`, text for `gpu`, a boolean for `watch_nan`, all in [inputs](inputs.cases.toml); a value of another type isn't covered (group README) |
| n/a | nest | | `[run]` has no sub-section (10.11) |
| n/a | chain | | a setting gives no value that feeds a next call |
| n/a | layout | | TOML's own layout (spaces, comments, blank lines) is read by the TOML reader; the tool's layout variants rewrite Kavach code only |
| n/a | misuse | | `cores = 0`, `threads = 0`, a `gpu` value that is no name, number or kind: the spec doesn't say what happens |
| n/a | stages | | every `[run]` key is read when compiling (10.11), so run and build give the same, as every case here shows at both stages; [mix-watch-nan-under-test](mix-watch-nan-under-test.kav) shows `kavach test` doesn't watch |
