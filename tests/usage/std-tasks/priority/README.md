# std.tasks.Priority

`Priority = Low | Normal | High`: how the system runs a thread next to the others, the value [`tasks.set_priority`](../set-priority/README.md) takes. A thread starts at `Normal`. It is an enum (2.6): `Priority.all()`, `p.name()` and `Priority.parse(text)` work on it, and it prints as its variant's name (1.11). Spec [9.9](../../../../docs/spec/09-concurrency/09-thread-priority.md).

Spec 9.9 writes the type alone, `Priority.High`; 14.1 names a module's types through the module, `tasks.Priority.High`. The cases of this item use the second form; [forms.cases.toml](forms.cases.toml) shows both. None of them calls `set_priority`, so none needs anything outside the program.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-print-a-variant](basic-print-a-variant.kav) | basic | positive | `High`, printed by its name |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 2 rows | `tasks.Priority.Low` and `Priority.Low` |
| n/a | layout | | made by the tool from other cases |
| [inputs-parse.cases.toml](inputs-parse.cases.toml) | inputs | positive, 3 rows | made from text by `Priority.parse` |
| [types.cases.toml](types.cases.toml) | types | positive, 5 rows | in a list, an optional, a tuple, a dict's values |
| [types-a-record-field](types-a-record-field.kav) | types | positive | a record's field |
| [nest-name-in-a-template](nest-name-in-a-template.kav) | nest | positive | `name().lower()` inside a string template |
| [chain-all-names-joined](chain-all-names-joined.kav) | chain | positive | `all()`, then `map`, then `join` |
| [places-a-module-constant](places-a-module-constant.kav) | places | positive | a module constant passed to a function |
| [mix-match-with-a-guard](mix-match-with-a-guard.kav) | mix | positive | a `match` with a guard, in a `for` over `all()` |
| [mix-example-clause](mix-example-clause.kav) | mix | positive | `example` lines on a function that gives a `Priority` |
| [mix-an-optional-field](mix-an-optional-field.kav) | mix | positive | a record's `level?:` field read with `??` and `?.` |
| [edges-every-variant](edges-every-variant.kav) | edges | positive | `all()` in the order written, and each `name()` |
| [edges-parse-not-a-name.cases.toml](edges-parse-not-a-name.cases.toml) | edges | positive, 5 rows | `parse` gives `none`: lower case, empty, a space, an unknown word, a nice value |
| [misuse-a-bare-variant](misuse-a-bare-variant.kav) | misuse | negative | `High` without its type |
| [misuse-a-nice-value](misuse-a-nice-value.kav) | misuse | negative | a number where a `Priority` is declared |
| [misuse-match-misses-a-variant](misuse-match-misses-a-variant.kav) | misuse | negative | a `match` without `Normal` |
| n/a | fails | | making or reading a `Priority` can't fail; `parse` gives `none` for text that names no variant |
| [recipes-levels-from-settings](recipes-levels-from-settings.kav) | recipes | positive | each worker's priority read from settings lines, `Normal` when unknown |
| [recipes-priority-for-each-kind-of-job](recipes-priority-for-each-kind-of-job.kav) | recipes | positive | jobs counted at each priority |
| [recipes-workers-with-an-optional-level](recipes-workers-with-an-optional-level.kav) | recipes | positive | a level left out counts as Normal |
| n/a | stages | | nothing about it changes between compiling and running; the place rule of `set_priority` is in its [stages case](../set-priority/stages-a-helper-called-from-a-thread.kav) |
