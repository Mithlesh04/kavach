# arena

`arena { … }` is a block whose values can't outlive it. Its value, and the value of a `return` or `fail` inside it, is copied out; any other value made inside that holds memory can't be stored in something declared before it. Numbers, `Bool`, `Char` and literals may be assigned out. Tasks spawned inside are waited for when it ends. Spec [6.3](../../../../docs/spec/06-memory.md#63-level-3-arenas).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-count-words](basic-count-words.kav) | basic | positive | a number worked out inside comes out |
| n/a | forms | | in the conformance tests: `arena-block-value`, `arena-as-a-statement`, `arena-return-and-fail-copy-their-value-out` |
| n/a | layout | | made by the tool |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 7 rows | reads a parameter, a `const`, a `let`, a module constant, a field, a list item, a call's result |
| [types.cases.toml](types.cases.toml) | types | positive, values.toml rows | a value of each built-in type made inside, copied out |
| [types-shapes.cases.toml](types-shapes.cases.toml) | types | positive, 10 rows | built text, a list, a dict, a record, a union, a tuple, an optional, a lambda as its value; a list by `return`, an error by `fail` |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 8 rows | inside an arena, a loop, a lambda, a `match` arm, an `if`, an argument, a spawned function; a loop inside |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 4 rows | the arena's value feeds `len`, `map` and `join`, `upper`, `max` |
| [places-in-a-method](places-in-a-method.kav) | places | positive | a method's body is an arena |
| [mix-on-cores-loop-inside](mix-on-cores-loop-inside.kav) | mix | positive | an `on cores` loop writes numbers out |
| [mix-a-cancelled-arena-stops-its-tasks](mix-a-cancelled-arena-stops-its-tasks.kav) | mix | positive | cancelled, an arena cancels its tasks and doesn't wait for them |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | a literal as its value, a literal and copied values assigned out, empty text, a large list, Unicode, `return` from a loop |
| n/a | fails | | an arena adds no failure while running: what can't leave it is refused while compiling (6.3), and a panic inside it is a panic as anywhere (5.6) |
| [misuse-keeps-a-made-lambda-outside](misuse-keeps-a-made-lambda-outside.kav) | misuse | negative | a lambda made inside is kept outside |
| [recipes-total-of-a-csv-text](recipes-total-of-a-csv-text.kav) | recipes | positive | only the total of a CSV text leaves the arena |
| [stages-waits-for-tasks-of-every-kind.matrix.toml](stages-waits-for-tasks-of-every-kind.matrix.toml) | stages | positive, matrix | the arena waits for 1, 8 or 100 tasks of each kind, in run and build, on 1, 2 and all cores |
| [conformance: arena-built-text-cannot-escape](../../../conformance/06-memory/arena-built-text-cannot-escape.kav) | stages | conformance | a literal may leave, but `"up" + "date"` is made while running, so it can't |

Already in the conformance tests ([tests/conformance/06-memory](../../../conformance/06-memory/README.md)): the `arena-*` files, among them every way a value can't escape (a `let`, a list, a map, a field, a `Shared`, a channel, `inout`, a lambda or task outside), nesting, loops, tasks inside, `Drop` values and `Shared` values.
