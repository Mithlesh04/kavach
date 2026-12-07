# if let

`if let name = optional { … } else { … }` runs the block with the value when the optional holds one.

Spec: [4.2 if let](../../../../docs/spec/04-control-flow.md#42-if-let). Usage cases written from the spec; the rules themselves are checked in [tests/conformance/04-control-flow](../../../conformance/04-control-flow/).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-find-user](basic-find-user.kav) | basic | positive | if let runs its block with the value when an optional holds one, and else when it is none. |
| [forms-no-else](forms-no-else.kav) | forms | positive | if let with no else does nothing when the optional is none. |
| [places-loop-body](places-loop-body.kav) | places | positive | Inside a loop, if let picks out the items of a list of optionals that hold a value. |
| [mix-dict-lookup](mix-dict-lookup.kav) | mix | positive | if let reads a dict entry, which is an optional, and runs only for a key that is there. |
| [misuse-name-outside-block](misuse-name-outside-block.kav) | misuse | negative | The name if let gives lives only inside its block. |
| [recipes-first-late-invoice](recipes-first-late-invoice.kav) | recipes | positive | if let takes the first late invoice that find gives, or says all are paid on time. |
| n/a | stages | | whether the optional holds a value is a value of the run; the spec gives `if let` no rule that changes with the stage |
