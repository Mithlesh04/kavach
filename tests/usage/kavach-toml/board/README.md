# kavach-toml/board

Boards ([10.19](../../../../docs/spec/10-modules-and-packages/19-boards.md), [decision 0222](../../../../docs/decisions/0222-embedded-no-heap.md)): `[build] board`, which names a dependency that is a board package and turns on the `no_heap` profile; `[build] tasks` and `task_stack`, the task stacks a board program has; and a board package's `[board]` table (`target`, `cpu`, `linker_script`, `run`). The keys are in [10.11](../../../../docs/spec/10-modules-and-packages/11-settings-reference.md).

Every case carries a board package in `boards/lm3s6965/`, inside the case's folder: the `kavach.toml`, `link.ld`, `c/startup.c` and `src/lib.kav` of the test board `tests/boards/lm3s6965`. Every case runs at `kavach check` only, which applies the profile (10.19): building for a board needs the board's runtime library and a cross linker, and running needs an emulator or a board, so `build` and `run` are not used. The one exception is `kavach test`, which runs on the development machine. A mistake in a `kavach.toml` is marked `# error: settings` on its line; a line the profile refuses has no code in 13.6, so it is marked `// error: check` (format.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic.cases.toml](basic.cases.toml) | basic | positive, 5 rows | the spec's programs: blink, readings in a list with a limit, a text buffer, a record with text, tasks and a channel |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 5 rows | `[build] board` as a dotted key, an inline table, a literal string, with the dependency as a table, before `[dependencies]` |
| n/a | layout | | TOML's own layout is read by the TOML reader; the tool's layout variants rewrite Kavach code only |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | `tasks` and `task_stack` values, their defaults written out |
| [inputs-board-table.cases.toml](inputs-board-table.cases.toml) | inputs | positive, 4 rows | `[board]` with `run` over lines, `run = []`, a Cortex-M4, keys in another order |
| n/a | types | | each key takes one TOML type (10.11); a wrong type is in the misuse tables |
| n/a | nest | | `[board]` and `[build]` have no tables inside them |
| n/a | chain | | a setting gives no value that feeds a next call |
| [places-another-package.cases.toml](places-another-package.cases.toml) | places | negative, 1 row | a board package's own function that needs the heap is reported at the call that reaches it |
| [places-not-built-yet.cases.toml](places-not-built-yet.cases.toml) | places | positive, 4 rows | a list in a record, a list given back, a list of text, `upper` into a text buffer; each `Known-bug: not built (spec 10.19)` |
| [mix.cases.toml](mix.cases.toml) | mix | positive, 2 rows | records with text over a channel matched by a union, with `tasks = 2`; errors with `try` and `catch` written into a text buffer, with `tasks = 1` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | `tasks = 1`, `tasks = 16`, `task_stack = 512`, and both edges together |
| [misuse-build-settings.cases.toml](misuse-build-settings.cases.toml) | misuse | negative, 5 rows | `tasks` of 0, 17 or text, `task_stack = 511`, a board that isn't a dependency |
| [misuse-board-table.cases.toml](misuse-board-table.cases.toml) | misuse | negative, 2 rows | `[board]` with an unknown key, `run` that isn't a list |
| [misuse-no-heap.cases.toml](misuse-no-heap.cases.toml) | misuse | negative, 7 rows | a list without a limit that grows, text made outside a `String<max: n>`, a lambda and `map`, `Decimal`, `BigInt`, `Bytes`, a standard method that makes a list |
| [misuse-capability.cases.toml](misuse-capability.cases.toml) | misuse | negative, 2 rows | a capability other than `Console`: `fs.exists` (Fs), `cli.exit` (Env), each refused with `board` |
| [misuse-channel-end-leaves.cases.toml](misuse-channel-end-leaves.cases.toml) | misuse | negative, 1 row | a channel's end returned from the function that made it; `Known-bug: not built (spec 10.19)` |
| n/a | fails | | a board's panics (a full list, text past its `max`, every task stack in use, a deadlock) show only when the program runs, on the board or its emulator |
| [recipes.cases.toml](recipes.cases.toml) | recipes | positive, 2 rows | a heater from samples, a pump's modes |
| [stages-test-uses-the-whole-language.cases.toml](stages-test-uses-the-whole-language.cases.toml) | stages | positive, 1 row | a `test` block uses a plain list and text under `kavach test`, and `kavach check` still passes |
| n/a | stages | | `kavach build` writing the `.elf` file and `kavach run` through the board's `run` command need a cross toolchain and an emulator |

## Not covered

The spec doesn't say, or says two things, so there is no case:

- A list literal without a limit that never grows: 10.19 allows `const pins = [2, 3, 5]`, and its "What it forbids" example refuses `const xs = [1, 2, 3]`.
- Which line is reported when a value the profile refuses is made on one line and used on another (a lambda in a `const`, then called); each case here keeps it on one line.
- `alloc`, `free`, `parallel_map`, `on cores`, `Json`, `Shared`, `Weak`, interface values and `ask` on a board: each needs more than one line, or a fix that keeps the program's meaning.
- Text given back whose size isn't known when building: no example shows which text that is, beyond text made while running.
- `[build] board` naming a dependency without a `[board]` table, `[board]` with a key left out, `[board]` in a package that isn't a dependency, and `[build] tasks` in a program with no board.
- What `kavach run` says for a board without `run`, and whether it builds first.
