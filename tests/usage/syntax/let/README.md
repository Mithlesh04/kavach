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
| [mix-in-other-constructs.cases.toml](mix-in-other-constructs.cases.toml) | mix | positive, 14 rows | a let changed in a catch handler, through `inout`, after an `if let`, in match arms, a `while`, a spawned block, a method, a generic function, a test block; holding a record, a dict of lists, a frozen list |
| [misuse-change-to-another-type](misuse-change-to-another-type.kav) | misuse | negative | A let keeps the type it was declared with, so a value of another type can't be stored in it. |
| [misuse-declared-twice](misuse-declared-twice.kav) | misuse | negative | A second let of the same name in the same scope is refused; give the first one a new value instead. |
| [recipes-longest-word](recipes-longest-word.kav) | recipes | positive | A let keeps the longest word seen so far while a loop walks a list. |
| [stages-set-in-a-loop-is-not-known](stages-set-in-a-loop-is-not-known.kav) | stages | failure | A let that a branch in a loop may set is no longer a known value, so dividing by it is not refused while compiling and panics while running when no round sets it. |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 14 rows | the first value from a literal, an expression, a call, a `const`, another `let`, an `if`, a `match`, a block, a list, a record, `??`, a method, a template, a lambda's call |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 7 rows | an outer `let` changed in nested loops, one per round, an inner scope reusing the name, in a block's value, in a `while` in an `if`, in a lambda in a loop, two changed in turn |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 10 rows | largest to smallest, up to the largest exactly, an empty list, a value then `none`, empty and Unicode text, a `Char`, set to itself, a thousand changes, a `_` name |
| n/a | layout | | made by the tool from the cases above; a value broken after an operator follows 1.1 as any expression does |
| n/a | chain | | a `let` is a statement that gives no value (1.4, 1.8), so nothing follows it; its value's methods are its type's cases |
| n/a | fails | | a `let` adds no failure of its own: a change that doesn't fit is its operator's panic ([compound-assignment's fails](../../operators/compound-assignment/fails.cases.toml)), and a value of another type is refused when compiling ([misuse-change-to-another-type](misuse-change-to-another-type.kav)) |
