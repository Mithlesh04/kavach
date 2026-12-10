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
| [basic-kavach-ai-url](basic-kavach-ai-url.kav) | basic | positive | `KAVACH_AI_URL` at a local address: `kavach test` calls no model, so `ask` gets generated answers |
| [basic-kavach-check-leaks](basic-kavach-check-leaks.kav) | basic | positive | `KAVACH_CHECK_LEAKS=1` with no cycle: the output is unchanged |
| [basic-kavach-fake-gpu-loss](basic-kavach-fake-gpu-loss.kav) | basic | positive | `KAVACH_FAKE_GPU_LOSS=2`: the second frame gives `Lost`, a canvas made after it draws |
| [basic-kavach-fake-sound-devices.cases.toml](basic-kavach-fake-sound-devices.cases.toml) | basic | positive, 4 rows | `KAVACH_FAKE_SOUND_DEVICES`: outputs and inputs, a name with `:`, entries left out |
| [fails-kavach-cores-not-a-count.cases.toml](fails-kavach-cores-not-a-count.cases.toml) | fails | failure, 3 rows | `KAVACH_CORES` of 0 or not a whole number: exit code 2 at start |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 5 rows | `KAVACH_SERIAL` set to values that read as "no": any value means one core |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 6 rows | `KAVACH_FAKE_GPUS` with one, two and three GPUs of each kind and backend, ranked |
| [edges-kavach-fake-gpus.cases.toml](edges-kavach-fake-gpus.cases.toml) | edges | positive, 5 rows | entries that don't read as a GPU, a trailing `;`, a Unicode name, one GPU twice |
| [places-workspace-root](places-workspace-root.kav) | places | positive | `KAVACH_SERIAL` at a workspace root wins over its `[run] cores` |
| [recipes-steady-ci-output](recipes-steady-ci-output.kav) | recipes | positive | a CI job with `KAVACH_SERIAL` and `NO_COLOR` |
| [recipes-plain-log-lines-for-a-recorder](recipes-plain-log-lines-for-a-recorder.kav) | recipes | positive | `NO_COLOR` with log lines of each kind |
| [recipes-a-benchmark-on-two-cores](recipes-a-benchmark-on-two-cores.kav) | recipes | positive | `KAVACH_CORES=2`, the same result on any count |
| n/a | places | | a variable set in `[env.vars]` or `.env` instead of the real environment: whether `KAVACH_CORES` and the others count from there isn't said (10.13 reads those files at the first `env` call, 4.9 reads `KAVACH_CORES` when the program starts); see the report |
| n/a | types | | a variable's value is always text (10.13); each variable reads it as its Values column says (10.11), in [inputs](inputs.cases.toml) and the basic cases |
| n/a | nest | | an environment variable has no parts |
| n/a | chain | | a variable gives no value that feeds a next call; which one wins is in the `mix` cases |
| n/a | layout | | a variable has no layout: the tool's layout variants rewrite Kavach code only |
| n/a | misuse | | `KAVACH_PASSES` naming no pass (a warning with no line): see the group README |
| n/a | forms, inputs, edges, misuse, fails, mix, recipes, stages | | `KAVACH_AI_URL`, `KAVACH_FAKE_GPU_LOSS` and `KAVACH_FAKE_SOUND_DEVICES` serve `ask`, `std.gpu`'s drawing and `std.audio`, which are experimental (12.8): basic cases only |
| n/a | basic | | `KAVACH_CHECK_LEAKS` finding a cycle: 6.1 gives the report's lines but not where they go or the exit code after them |
| n/a | basic | | `KAVACH_PAR_LOG`: 10.11 and 15.6 give its notes' text, but not whether they go to standard output or standard error |
| n/a | basic | | `KAVACH_PROCESS_CALL`, `KAVACH_TEST_FAKES`, `KAVACH_TEST_SEED`, `KAVACH_WATCH_READS` and `KAVACH_HOT_AGAIN`: set by Kavach for a program it starts, not for setting by hand (10.11) |
| n/a | basic | | `KAVACH_UNPACKED`: only a program built with `--compress` reads it, and a case can't run the program `kavach build` writes |
| n/a | basic | | `KAVACH_LLVM_BIN` and `KAVACH_RUNTIME_LIB`: toolchain paths; what a wrong folder or library does is said only for a runtime library from another Kavach (10.5), which a case can't give |
| n/a | basic | | `KAVACH_FUZZ_CASES`: for the compiler's own fuzz tests (10.11), not for programs |
| [stages-run-ignores-kavach-env-file](stages-run-ignores-kavach-env-file.kav) | stages | positive | `kavach run` reads `.env`, not the file `KAVACH_ENV_FILE` names |
| [stages-kavach-env-file-relative](stages-kavach-env-file-relative.kav) | stages | positive | a built program reads a relative `KAVACH_ENV_FILE` from the folder it runs in |
| [stages-cranelift-cores-tasks.cases.toml](stages-cranelift-cores-tasks.cases.toml) | stages | positive, 3 rows | a Cranelift build runs `spawn cores` tasks on one core and prints the same, at 1, 2 and 4 cores |
