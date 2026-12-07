# const

`const` names a value that never changes: `const limit = 10`. Assigning to it, or calling a method that changes it, is a compile error that says to use `let`.

Spec: [1.4 Variables](../../../../docs/spec/01-basics/04-variables.md). Usage cases written from the spec; the rules themselves are checked in [tests/conformance/01-basics](../../../conformance/01-basics/).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-name-a-rate](basic-name-a-rate.kav) | basic | positive | Two consts name values that never change, and an expression reads them. |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 10 rows | ways to write a const |
| [types-binding.matrix.toml](types-binding.matrix.toml) | types | positive, negative, matrix | a const of every built-in type, annotated or inferred, in main or at the top, read or refused a new value |
| [places-lambda-body](places-lambda-body.kav) | places | positive | A const inside a lambda's block names a value for that call. |
| [places-loop-body](places-loop-body.kav) | places | positive | A const inside a loop body is made anew on every round. |
| [mix-match-value](mix-match-value.kav) | mix | positive | A const takes the value of a match over a union. |
| [misuse-compound-assignment](misuse-compound-assignment.kav) | misuse | negative | `+=` gives a new value, so it can't be used on a const. |
| [misuse-push](misuse-push.kav) | misuse | negative | push changes a list, so it can't be called on a const list. |
| [misuse-set-field](misuse-set-field.kav) | misuse | negative | A field of a record held in a const can't be set. |
| [recipes-free-seats](recipes-free-seats.kav) | recipes | positive | Consts name a hall's size and its bookings, and a last const works out the free seats. |
| [stages-set-by-a-call](stages-set-by-a-call.kav) | stages | failure | A const set to a call's result is not a known value, so dividing by it is not refused while compiling and panics while running when the call gives 0. |
| [conformance: division-by-a-known-zero-is-an-error](../../../conformance/01-basics/division-by-a-known-zero-is-an-error.kav) | stages | conformance | dividing by a const set to `0` is refused while compiling; already a conformance test, linked, not copied |
