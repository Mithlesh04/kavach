# main

A program starts at `fn main()`, which takes no parameters. A file with no `main` is a script: its top-level statements are the body of `main`.

Spec: [1.3 Entry point](../../../../docs/spec/01-basics/03-entry-point.md). Usage cases written from the spec; the rules themselves are checked in [tests/conformance/01-basics](../../../conformance/01-basics/).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-calls-a-function](basic-calls-a-function.kav) | basic | positive | The program starts at main, which calls a function declared after it. |
| [forms-script-module-constant](forms-script-module-constant.kav) | forms | positive | In a script, a top-level const that uses no capability is a module constant that functions read. |
| [forms-script](forms-script.kav) | forms | positive | A file with no main runs its top-level statements in order, and they may call its functions. |
| n/a | places |  | `main` is declared only at a file's top level |
| [mix-module-constant-and-loop](mix-module-constant-and-loop.kav) | mix | positive | main reads a module constant as the end of a loop's range. |
| [mix-with-other-features.cases.toml](mix-with-other-features.cases.toml) | mix | positive, 10 rows | a task with a fallback, `try` in a loop under `! Error`, `if let` on a dict entry, a guarded `match` in a `for`, a bounded generic, a `test` block beside it, a module constant in a lambda, a default left out, a record's method, a union matched in a loop |
| [mix-a-failed-task-ends-main](mix-a-failed-task-ends-main.kav) | mix | failure | `try` on a failed task's `.wait()` ends `main ! Error` with exit code 1 |
| [mix-script-match-in-a-loop](mix-script-match-in-a-loop.kav) | mix | positive | a script's top-level `for` calls its function, whose `match` has a range arm and a guard |
| [misuse-two-mains](misuse-two-mains.kav) | misuse | negative | A program has one main: a second function of the same name is refused. |
| [conformance: main-takes-no-parameters](../../../conformance/01-basics/main-takes-no-parameters.kav) | misuse | conformance | `fn main(args: [String])` is refused; already a conformance test, linked, not copied |
| [conformance: statements-outside-main-are-an-error](../../../conformance/01-basics/statements-outside-main-are-an-error.kav) | misuse | conformance | a statement outside `main` in a file with `main` is refused; already a conformance test, linked, not copied |
| [recipes-word-count](recipes-word-count.kav) | recipes | positive | main holds the program's steps and calls a helper that counts the words of a line. |
| n/a | stages | | `main` starts the program the same way in `run` and `build`; the spec gives it no rule that changes with the stage |
| [fails-script-try-ends-the-program](fails-script-try-ends-the-program.kav) | fails | failure | In a script, a top-level try that fails ends the program as main ! Error does: the error is printed and the exit code is 1 |
| [types.cases.toml](types.cases.toml) | types | positive, 3 rows | `fn main()`, `fn main() ! Error` and `fn main() ! Problem`, each ending well |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | `main` before the functions it calls, a constant written after it, a script of one line, a script whose functions come last |
| [edges-empty-main](edges-empty-main.kav) | edges | positive | an empty `main` prints nothing and exits with 0 |
| n/a | layout | | made by the tool from the cases above; no line break changes its meaning (1.1) |
| n/a | inputs | | `main` takes no parameters (1.3); a program reads its arguments with `cli.args()`, in [std-cli](../../std-cli/README.md) |
| n/a | nest | | `main` is declared only at a file's top level (1.3), so it is never inside another declaration; the functions it calls are `fn`'s cases |
| n/a | chain | | nothing in the program calls `main` (3.11), so its result feeds nothing; it ends the program (5.8) |
