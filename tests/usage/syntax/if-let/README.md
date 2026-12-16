# if let

`if let name = optional { … } else { … }` runs the block with the value when the optional holds one.

Spec: [4.2 if let](../../../../docs/spec/04-control-flow.md#42-if-let). Usage cases written from the spec; the rules themselves are checked in [tests/conformance/04-control-flow](../../../conformance/04-control-flow/).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-find-user](basic-find-user.kav) | basic | positive | if let runs its block with the value when an optional holds one, and else when it is none. |
| [forms-no-else](forms-no-else.kav) | forms | positive | if let with no else does nothing when the optional is none. |
| [forms-takes-the-value-apart.cases.toml](forms-takes-the-value-apart.cases.toml) | forms | positive, 7 rows | a tuple's, a record's or a list's pattern, nested, with `_`, a renamed field, the rest |
| [places-loop-body](places-loop-body.kav) | places | positive | Inside a loop, if let picks out the items of a list of optionals that hold a value. |
| [mix-dict-lookup](mix-dict-lookup.kav) | mix | positive | if let reads a dict entry, which is an optional, and runs only for a key that is there. |
| [mix-patterns-from-calls.cases.toml](mix-patterns-from-calls.cases.toml) | mix | positive, 3 rows | the pair that `find`, `max_by` or `pop` gives |
| [misuse-name-outside-block](misuse-name-outside-block.kav) | misuse | negative | The name if let gives lives only inside its block. |
| [misuse-a-pattern-that-may-not-match.cases.toml](misuse-a-pattern-that-may-not-match.cases.toml) | misuse | negative, 2 rows | a union's variant, a number in a tuple |
| [recipes-first-late-invoice](recipes-first-late-invoice.kav) | recipes | positive | if let takes the first late invoice that find gives, or says all are paid on time. |
| n/a | stages | | whether the optional holds a value is a value of the run; the spec gives `if let` no rule that changes with the stage |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 15 rows | the optional from a call, a `const`, a `let` set to `none`, a dict entry there and missing, `get` in and past the end, `first`, `find`, `index_of`, `?.`, `??` of two optionals, a field, an `if`, a `match` |
| [types.matrix.toml](types.matrix.toml) | types | positive; matrix, pairwise | an optional of every type of values.toml, holding a value or `none`, from a typed `const`, a function's result, a parameter |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 9 rows | in an `if let` block and its `else`, an `if` branch, a `match` arm, a lambda, a `for` over a dict, a template; an `if` and a `match` in its block |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 4 rows | `(if let …)` then `upper`, `abs`, `len`, `first` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 8 rows | `0`, `""`, `false` and `[]` are values; the name reused inside; `Int??` is `Int?`; the smallest `Int`; an optional function |
| n/a | layout | | made by the tool from the cases above; no line break changes its meaning (1.1) |
| n/a | fails | | `if let` has no failure of its own: `none` runs the `else` block, never a panic (4.2, 2.7); a panic in the value comes first, as [if's fails](../if/fails.cases.toml) shows |
