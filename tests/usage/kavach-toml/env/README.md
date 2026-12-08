# kavach-toml/env

The environment variables for running programs, listed in [10.11](../../../../docs/spec/10-modules-and-packages/11-settings-reference.md#environment-variables). Each case sets them with `Env:` (or `env` in a table). A variable that changes how a program is built or optimized must leave its output unchanged. GPU cases that may open a GPU say `Needs: gpu`; `KAVACH_GPU=off` and `KAVACH_FAKE_GPUS` open none.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-kavach-cores](basic-kavach-cores.kav) | basic | positive | `KAVACH_CORES=1` on a lone file |
| [mix-kavach-cores-beats-run-cores.cases.toml](mix-kavach-cores-beats-run-cores.cases.toml) | mix | positive, 4 rows | `KAVACH_CORES` wins over `[run] cores` |
| [mix-kavach-cores-raises-run-cores](mix-kavach-cores-raises-run-cores.kav) | mix | positive | it wins when it asks for more, too |
| [basic-kavach-serial.cases.toml](basic-kavach-serial.cases.toml) | basic | positive, 3 rows | `KAVACH_SERIAL`, any value |
| [mix-kavach-serial-beats-run-cores](mix-kavach-serial-beats-run-cores.kav) | mix | positive | `KAVACH_SERIAL` wins over `[run] cores` |
| [mix-kavach-serial-beats-kavach-cores](mix-kavach-serial-beats-kavach-cores.kav) | mix | positive | `KAVACH_SERIAL` wins over `KAVACH_CORES` |
| [basic-kavach-gpu-cpu.cases.toml](basic-kavach-gpu-cpu.cases.toml) | basic | positive, 4 rows | `KAVACH_GPU=off` or `cpu`, in any case |
| [basic-kavach-gpu-on.cases.toml](basic-kavach-gpu-on.cases.toml) | basic | positive, 4 rows | `KAVACH_GPU=on` or `check` |
| [mix-kavach-gpu-beats-run-gpu](mix-kavach-gpu-beats-run-gpu.kav) | mix | positive | `KAVACH_GPU` wins over `[run] gpu` |
| [fails-kavach-gpu-missing-device](fails-kavach-gpu-missing-device.kav) | fails | failure | a device the machine doesn't have: exit code 1 |
| [basic-kavach-gpu-words](basic-kavach-gpu-words.kav) | basic | positive | `KAVACH_GPU_WORDS=64`: a map of 100 items in several passes |
| [basic-kavach-gpu-split.cases.toml](basic-kavach-gpu-split.cases.toml) | basic | positive, 4 rows | `KAVACH_GPU_SPLIT` on and off |
| [basic-kavach-fake-gpus](basic-kavach-fake-gpus.kav) | basic | positive | `KAVACH_FAKE_GPUS` replaces the GPU list |
| [basic-no-color](basic-no-color.kav) | basic | positive | `NO_COLOR` |
| [basic-kavach-backend](basic-kavach-backend.kav) | basic | positive | `KAVACH_BACKEND=cranelift` |
| [basic-kavach-passes.cases.toml](basic-kavach-passes.cases.toml) | basic | positive, 5 rows | `KAVACH_PASSES` lists |
| [basic-kavach-times](basic-kavach-times.kav) | basic | positive | `KAVACH_TIMES=1` writes only to standard error |
| [basic-kavach-trace](basic-kavach-trace.kav) | basic | positive | `KAVACH_TRACE` writes only to its file |
| [fails-kavach-cores-not-a-count.cases.toml](fails-kavach-cores-not-a-count.cases.toml) | fails | failure, 3 rows | `KAVACH_CORES` of 0 or not a whole number: exit code 2 at start |
| n/a | misuse | | `KAVACH_PASSES` naming no pass (a warning with no line): see the group README |
| [stages-run-ignores-kavach-env-file](stages-run-ignores-kavach-env-file.kav) | stages | positive | `kavach run` reads `.env`, not the file `KAVACH_ENV_FILE` names |
| [stages-kavach-env-file-relative](stages-kavach-env-file-relative.kav) | stages | positive | a built program reads a relative `KAVACH_ENV_FILE` from the folder it runs in |
| [stages-cranelift-cores-tasks.cases.toml](stages-cranelift-cores-tasks.cases.toml) | stages | positive, 3 rows | a Cranelift build runs `spawn cores` tasks on one core and prints the same, at 1, 2 and 4 cores |
