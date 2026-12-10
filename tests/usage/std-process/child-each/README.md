# std.process.Child.each

`child.each(f)` calls `f(output)` with each line as it comes, until `f` gives `false` or the program has ended and every line was read ([spec 14.23](../../../../docs/spec/14-standard-library/23-process.md)). The cases run only `git` and say `Needs: process`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-each-line](basic-each-line.kav) | basic | positive | a lambda with a `match` on each line |
| [forms-a-named-function](forms-a-named-function.kav) | forms | positive | a named function in place of a lambda |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs-a-lambda-in-a-variable](inputs-a-lambda-in-a-variable.kav) | inputs | positive | a lambda kept in a variable first |
| n/a | types | | `f` takes an `Output` and gives a `Bool`; it has no type parameter |
| n/a | nest, chain | | it gives nothing to use inside an expression or to chain |
| [places-in-a-helper](places-in-a-helper.kav) | places | positive | in a helper given the `Child` |
| [mix-count-with-shared](mix-count-with-shared.kav) | mix | positive | a `Shared` counter changed in the lambda |
| [edges-false-stops-at-once](edges-false-stops-at-once.kav) | edges | positive | `false` at the first line stops it |
| [edges-nothing-printed](edges-nothing-printed.kav) | edges | positive | `f` is never called |
| [misuse-the-function-gives-nothing](misuse-the-function-gives-nothing.kav) | misuse | negative | a lambda that gives no `Bool` |
| n/a | fails | | it never fails: it stops at the end of the output (14.23) |
| [recipes-short-ids](recipes-short-ids.kav) | recipes | positive | each file's short object id as it comes |
| [recipes-progress-while-hashing](recipes-progress-while-hashing.kav) | recipes | positive | progress counted in a `Shared` value |
| [recipes-preview-the-first-two](recipes-preview-the-first-two.kav) | recipes | positive | `false` after the second line stops it |
| n/a | stages | | `Process` is checked where the program is started, in `start`'s stages; `each` adds nothing that differs by stage |
