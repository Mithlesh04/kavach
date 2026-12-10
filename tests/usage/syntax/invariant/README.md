# invariant

`invariant condition`, in a type's body, is always true for every value of the type. It is checked when a value is made and when it changes. A broken one is a panic, `contract failed: invariant …`, unless the value is made under `try` or `catch`, which give an `InvariantError`. Spec [7.3](../../../../docs/spec/07-contracts.md#73-invariant-always-true-for-a-type), [7.4](../../../../docs/spec/07-contracts.md#74-how-contracts-are-checked).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-holds-when-made](basic-holds-when-made.kav) | basic | positive | a value whose invariant holds |
| [forms-several-invariants](forms-several-invariants.kav) | forms | failure | several invariants; the panic names the one that broke |
| [places-a-record-in-a-list](places-a-record-in-a-list.kav) | places | failure | a change to a record in a list |
| [mix-a-copy-made-with-with](mix-a-copy-made-with-with.kav) | mix | failure | a copy made with `with` |
| [fails-a-compound-assignment](fails-a-compound-assignment.kav) | fails | failure | `-=` in a loop breaks it |
| [misuse-not-a-condition](misuse-not-a-condition.kav) | misuse | negative | an invariant that is a number |
| [misuse-place-in-a-function-body](misuse-place-in-a-function-body.kav) | misuse | negative | an invariant in a function's body (`contract`, 7.8); fix: `assert` |
| [misuse-place-in-a-signature](misuse-place-in-a-signature.kav) | misuse | negative | an invariant in a function's signature; fix: `require` |
| [misuse-place-in-a-method](misuse-place-in-a-method.kav) | misuse | negative | an invariant in a method's body; fix: in the type, after the fields |
| [misuse-place-before-the-fields](misuse-place-before-the-fields.kav) | misuse | negative | an invariant before the type's fields |
| [edges-exactly-at-the-limit](edges-exactly-at-the-limit.kav) | edges | positive | values exactly at the limit |
| [recipes-volume-typed-by-a-user](recipes-volume-typed-by-a-user.kav) | recipes | positive | a level typed by the user, made with `catch`, gives an `InvariantError` |
| [invariant-checked-on-create](../../../conformance/07-contracts/invariant-checked-on-create.kav) | fails | conformance | checked when made |
| [invariant-checked-on-change](../../../conformance/07-contracts/invariant-checked-on-change.kav) | fails | conformance | checked when changed |
| [invariant-checked-on-every-path-of-a-change](../../../conformance/07-contracts/invariant-checked-on-every-path-of-a-change.kav) | places | conformance | through `inout` and a record inside another |
| [a-generic-type-checks-its-invariant](../../../conformance/07-contracts/a-generic-type-checks-its-invariant.kav) | places | conformance | a generic type |
| [try-makes-a-value-whose-invariant-may-not-hold](../../../conformance/07-contracts/try-makes-a-value-whose-invariant-may-not-hold.kav) | mix | conformance | `try` and `catch` give an `InvariantError` |
| [a-costly-invariant-changed-in-a-loop-warns](../../../conformance/07-contracts/a-costly-invariant-changed-in-a-loop-warns.kav) | edges | conformance | a walk of a collection in a loop warns |
| [invariants-call-no-function-that-uses-capabilities](../../../conformance/07-contracts/invariants-call-no-function-that-uses-capabilities.kav) | misuse | conformance | an invariant that uses a capability |
| [stages-test-finds-a-change-past-the-limit](stages-test-finds-a-change-past-the-limit.kav) | stages | positive; failure under test | main's basket has room; `kavach test` makes the full basket, which keeps the invariant, and the method breaks it |
| n/a | layout | | made by the tool from other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 9 rows | an invariant made of a comparison, two fields, a chained comparison, `not`/`and`, a field's method, a pure function, a module constant, a walk of a list, an optional field |
| [types.matrix.toml](types.matrix.toml) | types | positive; matrix, pairwise | a generic type made with every type of values.toml, its invariant on another field or on a list of `T` |
| [types-ordered.matrix.toml](types-ordered.matrix.toml) | types | positive; matrix, pairwise | `low <= high` over the number types and `String`, made and changed |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 5 rows | a record with an invariant inside another, its inner field changed, a list of them, an optional one, `with` inside `with` |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 4 rows | methods that copy with `with` chained, `with`s in a row, made with `catch` then a method, down to zero and back |
| [mix-combo-kept-across-methods](mix-combo-kept-across-methods.kav) | mix | failure; failure under test | kept by methods that give changed copies, broken by one; the panic points at the invariant |
| [mix-combo-broken-in-a-task](mix-combo-broken-in-a-task.kav) | mix | positive, panic in a task | a copy made in a spawned task breaks it; `wait` gives `panicked: …` |
| [edges-combo-limits-of-a-field.cases.toml](edges-combo-limits-of-a-field.cases.toml) | edges | failure, rows from values.toml | a field below the largest value of each sized number type, made with the smallest, then the largest |
| [misuse-combo-a-field-the-type-lacks](misuse-combo-a-field-the-type-lacks.kav) | misuse | negative | `self.count` on a type with no such field |
