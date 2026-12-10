# list.all

`xs.all(test: fn(T) -> Bool) -> Bool` is `true` when `test` is true for every item; `true` for an empty list ([2.2](../../../../docs/spec/02-types/02-collections.md), [14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-all-paid](basic-all-paid.kav) | basic | positive | not every bill is paid |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | named function, lambdas |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | every built-in value type but the floats (their `==` warns), empty, one and many items |
| [types-float.matrix.toml](types-float.matrix.toml) | types | warning, matrix | `Float` and `Float32`, whose `==` warns (1.8), empty, one and many items |
| [nest-in-template](nest-in-template.kav) | nest | positive | inside a template string |
| [chain-after-filter](chain-after-filter.kav) | chain | positive | filter, then `all(.paid)` |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 11 rows | a match guard, optional fields with `??`, an error function with `try`, a generic bound, `while` with `break`, dict values in `for`, tasks, examples, a method on tuples with `with`, a test block, nested lists with `if let` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | one item each way, first fails, Unicode, nested, optionals |
| [misuse-every](misuse-every.kav) | misuse | negative | `every` names all |
| n/a | fails | | it fails only where its lambda does |
| [recipes-check-a-password](recipes-check-a-password.kav) | recipes | positive | a password passes every check |
| [recipes-exam-results](recipes-exam-results.kav) | recipes | positive | pass when every mark passes, else the lowest mark |
| [recipes-release-checklist](recipes-release-checklist.kav) | recipes | positive | ship only when every check is done |
| n/a | stages | | all calls its lambda while running; the spec gives it no compile-time result |
| [conformance: list-reading-methods-on-empty-and-full-lists](../../../conformance/02-types/list-reading-methods-on-empty-and-full-lists.kav) | edges | positive | all of an empty list is true |
| [conformance: every-on-a-set-names-all](../../../conformance/14-standard-library/every-on-a-set-names-all.kav) | misuse | negative | `every` on a set |
