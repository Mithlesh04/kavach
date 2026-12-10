# std.process.Child.next

`child.next() -> Output?` gives the next line the program printed, waiting for it: `Output.Out(line)` or `Output.Err(line)`, without its line end; `none` once the program has ended and every line was read ([spec 14.23](../../../../docs/spec/14-standard-library/23-process.md)). The cases run only `git` and say `Needs: process`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-one-line-then-none](basic-one-line-then-none.kav) | basic | positive | the one line `git --version` prints, then `none` |
| n/a | forms | | it takes no arguments: one way to call it |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | inputs | | it takes no arguments |
| n/a | types | | it takes nothing and gives `Output?`; it has no type parameter |
| [nest-in-a-comparison](nest-in-a-comparison.kav) | nest | positive | inside `!= none` |
| n/a | chain | | it gives `Output?`, a union with no methods; it goes on through `??` and `match`, in nest and mix |
| [places-in-a-spawned-task](places-in-a-spawned-task.kav) | places | positive | the call a spawned task makes |
| [mix-count-by-stream](mix-count-by-stream.kav) | mix | positive | a `while` loop and a `match` on `Out` and `Err` |
| [edges-none-stays-none](edges-none-stays-none.kav) | edges | positive | `none` again after `none` |
| [../start/edges-nothing-printed](../start/edges-nothing-printed.kav) | edges | positive | the first `next()` is `none` when nothing is printed |
| [../start/misuse-next-may-be-none](../start/misuse-next-may-be-none.kav) | misuse | negative | `Output?` kept as `Output` |
| n/a | fails | | it never fails: the end of the output is `none` (14.23) |
| [recipes-the-first-line-only](recipes-the-first-line-only.kav) | recipes | positive | a file's short object id from the first line |
| [recipes-is-git-installed](recipes-is-git-installed.kav) | recipes | positive | the one line `git --version` prints, then no more |
| [recipes-ids-and-errors-apart](recipes-ids-and-errors-apart.kav) | recipes | positive | ids from `Out`, errors counted from `Err` |
| n/a | stages | | `Process` is checked where the program is started, in `start`'s stages; `next` adds nothing that differs by stage |
