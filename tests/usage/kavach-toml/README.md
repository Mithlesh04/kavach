# kavach-toml

Every setting of `kavach.toml` and every environment variable a program reads, one folder per section. The settings and their defaults are listed in spec [10.11](../../../docs/spec/10-modules-and-packages/11-settings-reference.md). Each case carries its own `kavach.toml` and environment (`File:` and `Env:`, or `files` and `env` in a table), as [format.md](../format.md) says.

For each key the cases show: the default (the key left out), each valid value, what the spec says an invalid value does, an unknown key, and how the key combines with other keys and with its environment variable. Where the spec doesn't say what a value does, there is no case.

| Folder | Covers | Spec |
|---|---|---|
| [file/](file/README.md) | The file as a whole: missing, empty, unknown sections, sections together, a whole project's settings | 10.4, 10.9, 10.11 |
| [package/](package/README.md) | `[package]`: `name`, `version`, `edition`, `description`, `unsafe` | 10.4, 10.8, 6.4 |
| [capabilities/](capabilities/README.md) | `[capabilities] default` | 8.1 |
| [build/](build/README.md) | `[build]`: `version_flag`, `icon`, `console`, the app settings; `[build.release]` | 10.5, 10.17, 7.4 |
| [limits/](limits/README.md) | `[limits]` and `[limits.files]` | 12.1 |
| [run/](run/README.md) | `[run]`: `cores`, `threads`, `gpu`, `watch_nan` | 4.9, 5.9, 15.2, 15.6 |
| [test/](test/README.md) | `[test]`: `cases`, `deep_cases`, `time_budget` | 11.9 |
| [ai/](ai/README.md) | `[ai] provider` | 8.4 |
| [agents/](agents/README.md) | `[agents] folder`, and `[agents.<Name>]` refused | 8.5 |
| [log/](log/README.md) | `[log]`, `[log.levels]`, `[log.otlp]` | 14.12 |
| [dependencies/](dependencies/README.md) | `[dependencies]` entries | 10.12 |
| [workspace/](workspace/README.md) | `[workspace] members` | 10.14 |
| [architecture/](architecture/README.md) | `[architecture]`, accepted but not read yet | 12.4 |
| [c/](c/README.md) | `[c]`: `sources`, `defines` | 10.7 |
| [dot-env/](dot-env/README.md) | `[env]`: `file`, `vars`, and the `.env` file's lines | 10.13 |
| [env/](env/README.md) | Environment variables for running programs | 10.11, 4.9, 15.2, 15.6, 14.25 |

A mistake in a `kavach.toml` is marked on its line with `# error: check`, as 13.6 has no code for settings yet. A `misuse` case gives the corrected file with `Fix: kavach.toml`, and a table with `fix = { "kavach.toml" = "..." }`.

Cases: 62 hand-written, 47 tables with 208 rows, 7 matrices.

Each folder's `stages` row shows where the stage changes the result ([format.md](../format.md#stages-every-case-at-every-stage)): `[build] console` applies only to what `kavach build` makes, the interpreter stops only at a C call, `kavach run` ignores `KAVACH_ENV_FILE`, a Cranelift build runs `spawn cores` tasks on one core, and a capability missing in code never called is still found by `check`. The settings read when compiling (`[agents]`, `[log]`, `[run] watch_nan`) are the same for run and build, and are marked `n/a`.

## Not covered

Each needs the spec to say what happens first; the questions are listed in the report that added this folder and belong in the chapters' **Open questions**.

- A wrong type or an invalid value of a key, except where the spec names the error (`edition`, the app settings, `[c]` without `unsafe`, `[env.vars]` lists and tables, dependency sources, `[log.otlp]` without `endpoint`).
- A `kavach.toml` that isn't valid TOML.
- `KAVACH_CORES` or `KAVACH_GPU_WORDS` with 0 or a value that isn't a number; `KAVACH_SERIAL` and `KAVACH_CORES` together.
- A wrong line in a `.env` file under `kavach run`, and whether `kavach build` refuses one when it copies the file; `KAVACH_ENV_FILE` in a built program (whether a relative path is read from the folder the program runs in or from the executable's folder). That `kavach run` ignores it is a case.
- Whether `[run] cores`, `threads` and `gpu` are read when the program is built, as `watch_nan` and `[log]` are, or when the built program starts.
- Whether `kavach check` and `kavach run` check the `[build]` app settings and `icon`, which 10.17 says `kavach build` checks.
- The exit code and message when the interpreter stops at a C call (10.7).
- `version_flag = true` answering `--version` (its second line names the compiler's version); `SOURCE_DATE_EPOCH` (it shows only in `kavach version`).
- `[test]` settings changing what `kavach test` finds.
- Variables that need a network or a key (`ANTHROPIC_API_KEY`, the AWS and Google ones, `KAVACH_AI_URL`), toolchain paths (`KAVACH_LLVM_BIN`, `KAVACH_RUNTIME_LIB`, `KAVACH_UNPACKED`), `KAVACH_CHECK_LEAKS`, and those set by Kavach itself, not by hand.
- The compiler's own logging variables (`KAVACH_CLIF`, `KAVACH_SROA_LOG` and the others): they print compiler details, not program output.
