# kavach-toml

Every setting of `kavach.toml` and every environment variable a program reads, one folder per section. The settings and their defaults are listed in spec [10.11](../../../docs/spec/10-modules-and-packages/11-settings-reference.md). Each case carries its own `kavach.toml` and environment (`File:` and `Env:`, or `files` and `env` in a table), as [format.md](../format.md) says.

For each key the cases show: the default (the key left out), each valid value, what the spec says an invalid value does, an unknown key, and how the key combines with other keys and with its environment variable. Where the spec doesn't say what a value does, there is no case.

Each folder also writes its section in each TOML form (a header, dotted keys, an inline table, literal strings), puts it in a workspace root, a member or a dependency (10.14, 10.12), and gives a small real project's settings. TOML's own layout is the TOML reader's, so every `layout` row is `n/a`.

| Folder | Covers | Spec |
|---|---|---|
| [file/](file/README.md) | The file as a whole: missing, empty, unknown sections, sections together, a whole project's settings | 10.4, 10.9, 10.11 |
| [package/](package/README.md) | `[package]`: `name`, `version`, `edition`, `description`, `unsafe` | 10.4, 10.8, 6.4 |
| [layout/](layout/README.md) | `[layout]`: `source`, `main`, `lib`, `tests` | 10.3 |
| [capabilities/](capabilities/README.md) | `[capabilities] default` | 8.1 |
| [build/](build/README.md) | `[build]` (its board keys are in [board/](board/README.md)): `version_flag`, `icon`, `console`, the app settings, the links and files an app opens; `[build.release]` | 10.5, 10.17, 7.4 |
| [limits/](limits/README.md) | `[limits]` and `[limits.files]` | 12.1 |
| [run/](run/README.md) | `[run]`: `cores`, `threads`, `gpu`, `watch_nan` | 4.9, 5.9, 15.2, 15.6 |
| [test/](test/README.md) | `[test]`: `cases`, `deep_cases`, `time_budget` | 11.9 |
| [ai/](ai/README.md) | `[ai] provider` | 8.4 |
| [agents/](agents/README.md) | `[agents] folder`, and `[agents.<Name>]` refused | 8.5 |
| [log/](log/README.md) | `[log]`, `[log.levels]`, `[log.otlp]` | 14.12 |
| [dependencies/](dependencies/README.md) | `[dependencies]` entries | 10.12 |
| [workspace/](workspace/README.md) | `[workspace] members` | 10.14 |
| [architecture/](architecture/README.md) | `[architecture]`, accepted but not read yet | 12.4 |
| [c/](c/README.md) | `[c]`: `sources` (C and C++), `defines`, `includes`, `flags`, `libraries`, `cpp` | 10.7 |
| [board/](board/README.md) | `[build] board`, `tasks`, `task_stack`, and a board package's `[board]`; the `no_heap` profile `kavach check` applies | 10.19, 10.11 |
| [dot-env/](dot-env/README.md) | `[env]`: `file`, `vars`, and the `.env` file's lines | 10.13 |
| [env/](env/README.md) | Environment variables for running programs | 10.11, 4.9, 15.2, 15.6, 14.25, 14.24.6, 14.27, 8.4, 6.1 |

A mistake in a `kavach.toml` is marked on its line with `# error: settings` (13.6). A `misuse` case gives the corrected file with `Fix: kavach.toml`, and a table with `fix = { "kavach.toml" = "..." }`.

Cases: 153 hand-written, 111 tables with 566 rows, 9 matrices.

Each folder's `stages` row shows where the stage changes the result ([format.md](../format.md#stages-every-case-at-every-stage)): `[build] console` applies only to what `kavach build` makes, the interpreter stops only at a C call, `kavach run` ignores `KAVACH_ENV_FILE`, a Cranelift build runs `spawn cores` tasks on one core, and a capability missing in code never called is still found by `check`. The settings read when compiling (`[agents]`, `[log]`, `[run]`, 10.11) are the same for run and build, and are marked `n/a`.

## Not covered

Each needs the spec to say what happens first; the questions are listed in the report that added this folder and belong in the chapters' **Open questions**.

- A wrong type or an invalid value of a key, except where the spec names the error (`edition`, the app settings, `[c]` without `unsafe`, a `[c] flags` key that is no source, `[env.vars]` lists and tables, dependency sources, `[log.otlp]` without `endpoint`, a `time_budget` that isn't a time).
- A `kavach.toml` that isn't valid TOML.
- `KAVACH_GPU_WORDS` with 0 or a value that isn't a number. (`KAVACH_CORES`'s is an error at start with exit code 2, 4.9: [env/fails-kavach-cores-not-a-count.cases.toml](env/fails-kavach-cores-not-a-count.cases.toml).)
- The lines `version_flag = true` prints for `--version` (its second line names the compiler's version; the exit code is checked); `SOURCE_DATE_EPOCH` (it shows only in `kavach version`).
- `[test]` settings changing what `kavach test` finds.
- Variables that need a network or a key (`ANTHROPIC_API_KEY`, the AWS and Google ones; `KAVACH_AI_URL` only where no model is called), toolchain paths (`KAVACH_LLVM_BIN`, `KAVACH_RUNTIME_LIB`, `KAVACH_UNPACKED`), a leak `KAVACH_CHECK_LEAKS` reports, `KAVACH_PAR_LOG`'s notes, and those set by Kavach itself, not by hand ([env/](env/README.md) lists each).
- A prebuilt library of `[c] libraries` linked: a `File:` can't hold a binary file.
- Which rotated log files `[log] max_bytes` and `keep` leave: each file line starts with the time (14.12).
- The compiler's own logging variables (`KAVACH_CLIF`, `KAVACH_SROA_LOG` and the others): they print compiler details, not program output.
