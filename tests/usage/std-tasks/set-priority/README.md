# std.tasks.set_priority

`tasks.set_priority(p: Priority)` asks the system to run the calling thread ahead of others (`High`), behind them (`Low`), or as usual (`Normal`). It is called only where the code has a thread of its own: in `main`, or in a `spawn thread` block; anywhere else it is a compile error. It is a request: where the system refuses it, the thread keeps its priority and the program goes on, with no error and no panic. It gives nothing back, needs no capability, and never changes what a program prints. Spec [9.9](../../../../docs/spec/09-concurrency/09-thread-priority.md).

Every case that calls it while running says `Needs: process`: it changes how the system schedules the program's own threads. No case expects timing.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-raise-main](basic-raise-main.kav) | basic | positive | `main` asks for `High` and goes on |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 3 rows | the variant as 9.9 writes it, the argument named `p:`, the type through its module |
| n/a | layout | | made by the tool from other cases |
| [inputs-a-variable](inputs-a-variable.kav) | inputs | positive | a constant holding a `Priority` |
| [inputs-a-call-result](inputs-a-call-result.kav) | inputs | positive | what a function gives, picked by a `match` |
| [inputs-parsed-from-text](inputs-parsed-from-text.kav) | inputs | positive | `Priority.parse(name) ?? Priority.Normal` |
| n/a | types | | it takes only a `Priority` (each variant is in edges) and gives no value |
| n/a | nest | | it gives no value to use inside another expression; using it is [misuse-its-result-used](misuse-its-result-used.kav) |
| n/a | chain | | it gives no value to chain |
| [places-a-spawn-thread-block](places-a-spawn-thread-block.kav) | places | positive | a `spawn thread` block in `main` |
| [places-a-spawn-thread-in-a-function](places-a-spawn-thread-in-a-function.kav) | places | positive | a `spawn thread` block inside a function |
| [places-a-match-arm-in-main](places-a-match-arm-in-main.kav) | places | positive | a `match` arm in a loop of `main` |
| [mix-a-thread-per-job](mix-a-thread-per-job.kav) | mix | positive | a `spawn thread` per record of a list, its priority picked by an `if` |
| [mix-an-error-from-the-thread](mix-an-error-from-the-thread.kav) | mix | positive | a raised thread's error out of `.wait()`, handled by `catch e =>` |
| [mix-if-let-on-parsed-text](mix-if-let-on-parsed-text.kav) | mix | positive | `if let` on `Priority.parse`, an `else` for text that names no variant |
| [mix-a-channel-from-a-raised-thread](mix-a-channel-from-a-raised-thread.kav) | mix | positive | a raised thread puts into a channel; `main` takes in order |
| [mix-a-module-constant](mix-a-module-constant.kav) | mix | positive | module constants hold the priorities of `main` and of a thread |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | `Normal` again, back to `Normal` after `Low`, `High` twice, up and down: a refusal changes nothing printed |
| [misuse-in-a-function](misuse-in-a-function.kav) | misuse | negative | in a plain function |
| [misuse-in-a-plain-spawn](misuse-in-a-plain-spawn.kav) | misuse | negative | in a plain `spawn` block |
| [misuse-in-spawn-cores](misuse-in-spawn-cores.kav) | misuse | negative | in a `spawn cores` block |
| [misuse-in-a-lambda](misuse-in-a-lambda.kav) | misuse | negative | in a lambda `main` calls |
| [misuse-in-a-test-block](misuse-in-a-test-block.kav) | misuse | negative | in a `test` block |
| [misuse-a-bare-variant](misuse-a-bare-variant.kav) | misuse | negative | `High` without its type |
| [misuse-a-nice-value](misuse-a-nice-value.kav) | misuse | negative | a Linux nice value, `-10` |
| [misuse-a-name-as-text](misuse-a-name-as-text.kav) | misuse | negative | `"Low"` as text |
| [misuse-an-optional-priority](misuse-an-optional-priority.kav) | misuse | negative | the `Priority?` that `parse` gives |
| [misuse-its-result-used](misuse-its-result-used.kav) | misuse | negative | its result printed |
| [conformance: set-priority-needs-a-thread-of-its-own](../../../conformance/09-concurrency/set-priority-needs-a-thread-of-its-own.kav) | misuse | conformance | the four refused places in one file, linked, not copied |
| n/a | fails | | it never fails: a request the system refuses leaves the thread as it was, with no error and no panic (9.9) |
| [recipes-sound-ahead-backup-behind](recipes-sound-ahead-backup-behind.kav) | recipes | positive | a game's sound thread raised, its backup thread lowered, `main` drawing |
| [recipes-a-raised-thread-per-stream](recipes-a-raised-thread-per-stream.kav) | recipes | positive | a raised thread for each stream |
| [recipes-lower-on-battery](recipes-lower-on-battery.kav) | recipes | positive | a level chosen from the power source |
| [stages-a-helper-called-from-a-thread](stages-a-helper-called-from-a-thread.kav) | stages | negative | refused at `check` in a helper, though only a `spawn thread` block calls it |
| [conformance: set-priority-runs-the-calling-thread-at-it](../../../conformance/09-concurrency/set-priority-runs-the-calling-thread-at-it.kav) | stages | conformance | `main` and a `spawn thread` block print the same whatever the system answers |
