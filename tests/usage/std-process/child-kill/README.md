# std.process.Child.kill

`child.kill()` ends the program, and every program it started, at once. A `wait()` after it gives the code 137 on Linux and macOS (128 plus `SIGKILL`'s 9), and 1 on Windows ([spec 14.23](../../../../docs/spec/14-standard-library/23-process.md)).

**Safety.** Every case here says `Needs: process` and runs only in a throwaway container, never on a developer's machine. It ends only a program it started itself: `sleep 30`, which lasts long enough to be ended. `sleep` is a Linux and macOS program, so the cases say `Only: linux, macos`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-end-a-long-run](basic-end-a-long-run.kav) | basic | positive | `wait()` gives 137 after it |
| n/a | forms | | it takes no arguments: one way to call it |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | inputs | | it takes no arguments |
| n/a | types | | it takes and gives nothing |
| n/a | nest, chain | | it gives nothing to use inside an expression or to chain |
| [places-in-a-helper](places-in-a-helper.kav) | places | positive | in a helper given a copy of the `Child` |
| [mix-in-a-for-loop](mix-in-a-for-loop.kav) | mix | positive | two programs ended in a `for` loop |
| [edges-no-line-after-it](edges-no-line-after-it.kav) | edges | positive | `next()` is `none` when nothing was printed |
| [misuse-its-result-kept](misuse-its-result-kept.kav) | misuse | negative | its result kept in a name |
| n/a | fails | | 14.23 gives it no error and no panic |
| [recipes-stop-what-is-not-needed](recipes-stop-what-is-not-needed.kav) | recipes | positive | a job no longer needed, ended, its end reported |
| [recipes-cancel-every-job](recipes-cancel-every-job.kav) | recipes | positive | every job in a dict ended, how each ended reported |
| [recipes-give-up-after-three-checks](recipes-give-up-after-three-checks.kav) | recipes | positive | a helper ends a job no longer needed |
| n/a | stages | | `Process` is checked where the program is started, in `start`'s stages; `kill` adds nothing that differs by stage |
