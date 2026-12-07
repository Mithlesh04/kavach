# arena

`arena { … }` is a block whose values can't outlive it. Its value, and the value of a `return` or `fail` inside it, is copied out; any other value made inside that holds memory can't be stored in something declared before it. Numbers, `Bool`, `Char` and literals may be assigned out. Tasks spawned inside are waited for when it ends. Spec [6.3](../../../../docs/spec/06-memory.md#63-level-3-arenas).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-count-words](basic-count-words.kav) | basic | positive | a number worked out inside comes out |
| n/a | forms | | in the conformance tests: `arena-block-value`, `arena-as-a-statement`, `arena-return-and-fail-copy-their-value-out` |
| n/a | layout | | made by the tool |
| [places-in-a-method](places-in-a-method.kav) | places | positive | a method's body is an arena |
| [mix-on-cores-loop-inside](mix-on-cores-loop-inside.kav) | mix | positive | an `on cores` loop writes numbers out |
| [misuse-keeps-a-made-lambda-outside](misuse-keeps-a-made-lambda-outside.kav) | misuse | negative | a lambda made inside is kept outside |
| [recipes-total-of-a-csv-text](recipes-total-of-a-csv-text.kav) | recipes | positive | only the total of a CSV text leaves the arena |
| [stages-waits-for-tasks-of-every-kind.matrix.toml](stages-waits-for-tasks-of-every-kind.matrix.toml) | stages | positive, matrix | the arena waits for 1, 8 or 100 tasks of each kind, in run and build, on 1, 2 and all cores |
| [conformance: arena-built-text-cannot-escape](../../../conformance/06-memory/arena-built-text-cannot-escape.kav) | stages | conformance | a literal may leave, but `"up" + "date"` is made while running, so it can't |

Already in the conformance tests ([tests/conformance/06-memory](../../../conformance/06-memory/README.md)): the `arena-*` files, among them every way a value can't escape (a `let`, a list, a map, a field, a `Shared`, a channel, `inout`, a lambda or task outside), nesting, loops, tasks inside, `Drop` values and `Shared` values.
