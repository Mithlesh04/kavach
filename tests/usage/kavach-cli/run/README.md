# kavach-cli/run

`kavach run`: compile quickly and run a project, one file, or one function of a file, with arguments after `--` for the program; `--native`, `--env`, `--env-file`, `--no-env-file`, `--watch-nan`, `--dry-run`, `--record` and `--replay` ([10.5](../../../../docs/spec/10-modules-and-packages/05-command-line.md), [10.9](../../../../docs/spec/10-modules-and-packages/09-running-code-quickly.md), [10.13](../../../../docs/spec/10-modules-and-packages/13-environment-variables.md), [10.18](../../../../docs/spec/10-modules-and-packages/18-recording-and-replaying-a-run.md)). Every case runs one command (`Command:`); its output is the program's, which the spec fixes.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-project](basic-project.kav) | basic | positive | kavach run with no file, inside a project, runs the project's src/main.kav. |
| [forms-dry-run](forms-dry-run.kav) | forms | positive | kavach run --dry-run runs a program that writes a file, answering the write with a simulated result. |
| [forms-env-repeated](forms-env-repeated.kav) | forms | positive | --env may be given more than once, one variable each time. |
| [forms-env.cases.toml](forms-env.cases.toml) | forms | positive, 5 rows | `--env`, `--env-file`, `--no-env-file`, both, and none, against `.env` |
| [forms-fn](forms-fn.kav) | forms | positive | kavach run file --fn name runs one function of the file that takes no arguments. |
| [forms-kv-alias](forms-kv-alias.kav) | forms | positive | kv is a short alias for kavach, so kv run runs the project. |
| [forms-native](forms-native.kav) | forms | positive | kavach run --native runs the project as native code, with the same output as the interpreter. |
| [forms-record](forms-record.kav) | forms | positive | kavach run --record runs the program as usual while it writes the journal. |
| [forms-replay-clock](forms-replay-clock.kav) | forms | positive | kavach run --replay gives the program the clock's answer the journal holds, not the real time. |
| [forms-replay-file-error](forms-replay-file-error.kav) | forms | positive | A replayed file read fails as the journal says, even though the file is on the disk now. |
| [forms-watch-nan-one-file](forms-watch-nan-one-file.kav) | forms | failure | --watch-nan comes before the file it runs, as kavach run --watch-nan train.kav. |
| [forms-watch-nan](forms-watch-nan.kav) | forms | failure | kavach run --watch-nan panics at the first float operation that gives NaN, naming it. |
| [inputs-arguments-after-file](inputs-arguments-after-file.kav) | inputs | positive | With a file, kavach run gives the program the arguments after --. |
| [inputs-file-in-project](inputs-file-in-project.kav) | inputs | positive | Inside a project, kavach run src/main.kav runs the entry file with the project's modules. |
| [inputs-one-file](inputs-one-file.kav) | inputs | positive | kavach run with a file in no project runs that file, not src/main.kav beside it. |
| [inputs-program-arguments](inputs-program-arguments.kav) | inputs | positive | Arguments after -- go to the program, even ones that look like options. |
| [inputs-script-file](inputs-script-file.kav) | inputs | positive | kavach run runs a file of top-level statements with no fn main, as a script. |
| [mix-env-beats-shell](mix-env-beats-shell.kav) | mix | positive | --env given to kavach run is stronger than the same variable in the real environment. |
| [edges-empty-main](edges-empty-main.kav) | edges | positive | A project whose main does nothing runs, prints nothing and ends with exit code 0. |
| [edges-program-exit-code](edges-program-exit-code.kav) | edges | failure | kavach run ends with the exit code the program ends with. |
| [edges-syntax-error](edges-syntax-error.kav) | edges | negative | kavach run refuses a program the parser can't read, and runs none of it. |
| [misuse-program-option-before-dashes](misuse-program-option-before-dashes.kav) | misuse | failure | An option meant for the program, written without -- before it, is an argument kavach run doesn't take: exit code 2. |
| [fails-replay-differs](fails-replay-differs.kav) | fails | failure | A replay whose program asks another question than the journal has next panics, naming both. |
| [fails-replay-ends-early](fails-replay-ends-early.kav) | fails | failure | A replayed program that ends before it asked for every answer is an error with exit code 1. |
| [fails-replay-secret](fails-replay-secret.kav) | fails | failure | A replay that reaches a secret the journal doesn't hold stops with a panic that says to run without --replay. |
| [recipes-module-and-arguments](recipes-module-and-arguments.kav) | recipes | positive | A small project with a module of its own takes an amount from the command line and prints it with tax. |
| [stages-value-known-while-running](stages-value-known-while-running.kav) | stages | failure | A conversion that doesn't fit, with a value known only while running, passes kavach check and panics under kavach run. |
| n/a | forms | | `--watch`, `--hot` and `--hot --native`: they run until Ctrl+C, and a case can't change a file while its command runs |
| n/a | forms | | `--tracy`: it needs the Tracy profiler to connect |
| n/a | misuse | | `--record` or `--replay` with `--native`, `--hot`, `--watch` or `--dry-run`: the spec says they say so and run nothing, but gives no exit code |
| [misuse-missing-file](misuse-missing-file.kav) | misuse | failure | kavach run given a file that doesn't exist says so, runs nothing and ends with exit code 1. |
| [misuse-a-file-with-only-tests](misuse-a-file-with-only-tests.kav) | misuse | failure | nothing to run: exit code 1 |
| [chain-record-then-replay](chain-record-then-replay.kav) | chain | positive | kavach run --replay runs the program with the answers kavach run --record wrote, here a file's text, and prints the same. |
| [forms-short.cases.toml](forms-short.cases.toml) | forms | positive, 4 rows | kavach {line} gives a short answer about the program, and keeps the whole output for kavach output. |
| n/a | layout, types, nest, places | | a command line, not code: the shell splits its words, so it has no layout; it takes words, not typed values; it can't sit inside an expression; it runs from a shell, not from a place in code |
