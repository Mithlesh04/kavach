# std.process.Child.wait

`child.wait() -> Exit` waits for the program's end, skipping what it still prints, and gives `Exit(code:, cpu_ms:, peak_bytes:)` ([spec 14.23](../../../../docs/spec/14-standard-library/23-process.md)). The cases run only `git` and say `Needs: process`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-the-exit](basic-the-exit.kav) | basic | positive | the code, and costs never below 0 |
| n/a | forms | | it takes no arguments: one way to call it |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | inputs | | it takes no arguments |
| n/a | types | | it takes nothing and gives an `Exit`; it has no type parameter |
| [nest-in-a-comparison](nest-in-a-comparison.kav) | nest | positive | `.code == 0` |
| [../start/chain-start-then-wait](../start/chain-start-then-wait.kav) | chain | positive | `start(…).wait().code` |
| [places-in-a-spawned-task](places-in-a-spawned-task.kav) | places | positive | the call a spawned task makes |
| [mix-match-on-the-code](mix-match-on-the-code.kav) | mix | positive | a `for` loop and a `match` on the code |
| [edges-lines-left-unread](edges-lines-left-unread.kav) | edges | positive | lines nobody read are skipped |
| [edges-after-every-line](edges-after-every-line.kav) | edges | positive | after every line was read |
| [misuse-the-exit-as-a-code](misuse-the-exit-as-a-code.kav) | misuse | negative | an `Exit` kept as an `Int` |
| n/a | fails | | it never fails: a code that isn't 0 is a value (14.23) |
| [recipes-two-tools-at-once](recipes-two-tools-at-once.kav) | recipes | positive | two checks in tasks, both waited for |
| [recipes-steps-until-one-fails](recipes-steps-until-one-fails.kav) | recipes | positive | checks run in order, stopping at the first failure |
| [recipes-costs-of-a-tool-run](recipes-costs-of-a-tool-run.kav) | recipes | positive | the code and costs of an `Exit` |
| n/a | stages | | `Process` is checked where the program is started, in `start`'s stages; `wait` adds nothing that differs by stage |
