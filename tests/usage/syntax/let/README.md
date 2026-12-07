# let

`let` names a variable: a value that can change. `let count = 0`, then `count += 1`. The type may be written (`let count: Int = 0`) or inferred.

Spec: [1.4 Variables](../../../../docs/spec/01-basics/04-variables.md). Usage cases written from the spec; the rules themselves are checked in [tests/conformance/01-basics](../../../conformance/01-basics/).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-count-visitors](basic-count-visitors.kav) | basic | positive | A let variable can be given a new value. |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 8 rows | ways to declare a let, each then changed |
| [types-binding.matrix.toml](types-binding.matrix.toml) | types | positive, matrix | a let of every built-in type, annotated or inferred, kept or changed and put back |
| [places-function-body](places-function-body.kav) | places | positive | A let inside a function adds up a total and the function gives it back. |
| [places-lambda-body](places-lambda-body.kav) | places | positive | A let made inside a lambda's block is the lambda's own and can change there. |
| [places-match-arm](places-match-arm.kav) | places | positive | A let inside a match arm's block counts up the arm's value. |
| [mix-loop-with-if](mix-loop-with-if.kav) | mix | positive | Two let counters change inside a loop, each in its own branch of an if. |
| [misuse-change-to-another-type](misuse-change-to-another-type.kav) | misuse | negative | A let keeps the type it was declared with, so a value of another type can't be stored in it. |
| [misuse-declared-twice](misuse-declared-twice.kav) | misuse | negative | A second let of the same name in the same scope is refused; give the first one a new value instead. |
| [recipes-longest-word](recipes-longest-word.kav) | recipes | positive | A let keeps the longest word seen so far while a loop walks a list. |
| [stages-set-in-a-loop-is-not-known](stages-set-in-a-loop-is-not-known.kav) | stages | failure | A let that a branch in a loop may set is no longer a known value, so dividing by it is not refused while compiling and panics while running when no round sets it. |
