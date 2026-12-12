# const

`const` names a value that never changes: `const limit = 10`. Assigning to it, or calling a method that changes it, is a compile error that says to use `let`.

Spec: [1.4 Variables](../../../../docs/spec/01-basics/04-variables.md). Usage cases written from the spec; the rules themselves are checked in [tests/conformance/01-basics](../../../conformance/01-basics/).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-name-a-rate](basic-name-a-rate.kav) | basic | positive | Two consts name values that never change, and an expression reads them. |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 10 rows | ways to write a const |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 16 rows | set to another const, a `let`, a call, a chain, a template, a `match`, a block, a lambda, a function, a list, a dict, a record, a caught call, an item, a field, `??` |
| [types-binding.matrix.toml](types-binding.matrix.toml) | types | positive, negative, matrix | a const of every built-in type, annotated or inferred, in main or at the top, read or refused a new value |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 6 rows | in blocks in blocks, an inner name over an outer one, loops in loops, an `if`, a lambda in a loop, a `match` arm |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 3 rows | holds a chain's result, starts a chain without changing, one const per step |
| [places-lambda-body](places-lambda-body.kav) | places | positive | A const inside a lambda's block names a value for that call. |
| [places-loop-body](places-loop-body.kav) | places | positive | A const inside a loop body is made anew on every round. |
| [mix-match-value](mix-match-value.kav) | mix | positive | A const takes the value of a match over a union. |
| [mix-in-other-constructs.cases.toml](mix-in-other-constructs.cases.toml) | mix | positive, 14 rows | a const in a spawned block, a catch handler, a generic function, a method, a `while`, a `match` arm, a test block; holding a record, a frozen dict, a set; a module constant read by a lambda and as a default |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 9 rows | an empty list and text, the largest `Int`, the smallest `Int8`, `none`, Unicode, `_draft`, a module constant read above it and made from another |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 2 rows | a module constant that panics stops the program before `main`; a local one panics where it is |
| [misuse-compound-assignment](misuse-compound-assignment.kav) | misuse | negative | `+=` gives a new value, so it can't be used on a const. |
| [misuse-push](misuse-push.kav) | misuse | negative | push changes a list, so it can't be called on a const list. |
| [misuse-set-field](misuse-set-field.kav) | misuse | negative | A field of a record held in a const can't be set. |
| [misuse-changed-in-other-constructs.cases.toml](misuse-changed-in-other-constructs.cases.toml) | misuse | negative, 3 rows | a const given to an `inout` parameter, set by a tuple assignment, changed in a `catch` handler |
| n/a | layout | | made by the tool from the cases above; a value written over lines follows 1.1 as any expression does |
| [recipes-free-seats](recipes-free-seats.kav) | recipes | positive | Consts name a hall's size and its bookings, and a last const works out the free seats. |
| [stages-set-by-a-call](stages-set-by-a-call.kav) | stages | failure | A const set to a call's result is not a known value, so dividing by it is not refused while compiling and panics while running when the call gives 0. |
| [conformance: division-by-a-known-zero-is-an-error](../../../conformance/01-basics/division-by-a-known-zero-is-an-error.kav) | stages | conformance | dividing by a const set to `0` is refused while compiling; already a conformance test, linked, not copied |
