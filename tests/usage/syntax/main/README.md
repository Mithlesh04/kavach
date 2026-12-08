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
| [misuse-two-mains](misuse-two-mains.kav) | misuse | negative | A program has one main: a second function of the same name is refused. |
| [conformance: main-takes-no-parameters](../../../conformance/01-basics/main-takes-no-parameters.kav) | misuse | conformance | `fn main(args: [String])` is refused; already a conformance test, linked, not copied |
| [conformance: statements-outside-main-are-an-error](../../../conformance/01-basics/statements-outside-main-are-an-error.kav) | misuse | conformance | a statement outside `main` in a file with `main` is refused; already a conformance test, linked, not copied |
| [recipes-word-count](recipes-word-count.kav) | recipes | positive | main holds the program's steps and calls a helper that counts the words of a line. |
| n/a | stages | | `main` starts the program the same way in `run` and `build`; the spec gives it no rule that changes with the stage |
| [fails-script-try-ends-the-program](fails-script-try-ends-the-program.kav) | fails | failure | In a script, a top-level try that fails ends the program as main ! Error does: the error is printed and the exit code is 1 (Known-bug) |
