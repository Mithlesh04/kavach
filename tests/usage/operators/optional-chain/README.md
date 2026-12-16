# operator.optional-chain

`x?.field` and `x?.method(args)` read through an optional: `none` when `x` is `none`, else the result as an optional. Optionals don't nest.

Spec: [2.7 Optionals](../../../../docs/spec/02-types/07-optionals.md). Usage cases written from the spec; the rules themselves are checked in [tests/conformance/02-types](../../../conformance/02-types/).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-field](basic-field.kav) | basic | positive | `x?.field` reads a field through an optional: none when x is none. |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 8 rows | a field, and the `if let` and `match` it stands for; a method at each step, with an argument, with `??`, an own method, a call on its own line |
| [forms-the-rest-of-the-chain.cases.toml](forms-the-rest-of-the-chain.cases.toml) | forms | positive, 8 rows | fields, methods, an index, a slice, a tuple's part and a lambda after one `?.`; `??` and `==` end the chain |
| [layout.cases.toml](layout.cases.toml) | layout | positive, 4 rows | broken before `?.` inside parentheses, a chain over lines, over lines in an argument list, a block comment before it |
| n/a | layout | | a line that starts with `?.` outside parentheses: 1.1 continues a line that starts with `.`, and doesn't say whether `?.` is one: an open question |
| [layout-starts-a-line.cases.toml](layout-starts-a-line.cases.toml) | layout | positive, 4 rows | a line that starts with `?.`, with comments between, with `??` at the end |
| [inputs.matrix.toml](inputs.matrix.toml) | inputs | positive; matrix, pairwise | `none` or a value × the optional from a const, let, call, optional field, list item, dict read, parentheses |
| [types-method-on-text](types-method-on-text.kav) | types | positive | `?.` calls a method on an optional String, giving an optional result. |
| [types-optional-field](types-optional-field.kav) | types | positive | Optionals don't nest: `?.` on a field that is itself optional gives one optional, none when either is. |
| [nest-into-dicts](nest-into-dicts.kav) | nest | positive | A chain of `?.` reads into nested dicts, and `??` gives a default at the end. |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 5 rows | `?.` after `?.`, three steps, `none` stopping the chain, `??` then a plain call, a comparison |
| [places.cases.toml](places.cases.toml) | places | positive, 10 rows | a module constant, function, method, lambda, task, loop, match arm, if condition, template, a parameter's default |
| [mix.cases.toml](mix.cases.toml) | mix | positive, 4 rows | `map` over records, `if let` on a chain, a dict read, a count in a `for` loop |
| [mix-unwrap-ends-the-chain](mix-unwrap-ends-the-chain.kav) | mix | warning | `unwrap` reads what the whole chain gives |
| n/a | fails | | `?.` gives `none` where the value is missing, and doesn't work out the arguments then (2.7): it never fails while running |
| [edges-empty-text](edges-empty-text.kav) | edges | positive | An optional that holds empty text is present, so `?.len()` gives 0, not none. |
| [misuse-optional-to-plain](misuse-optional-to-plain.kav) | misuse | negative | `user?.name` is an optional, so it can't go where a plain String is wanted without a default. |
| [misuse-change-through-it.cases.toml](misuse-change-through-it.cases.toml) | misuse | negative, 3 rows | `push`, `remove` and `remove_many` through `?.` |
| [misuse-on-a-value-never-missing.cases.toml](misuse-on-a-value-never-missing.cases.toml) | misuse | negative, 4 rows | a chain's second `?.`, a field after one, a list's item, what `??` gives |
| [recipes-shipping-city](recipes-shipping-city.kav) | recipes | positive | A chain of `?.` reads a customer's city when both the customer and the address may be missing. |
| [recipes-city-of-a-user-by-id](recipes-city-of-a-user-by-id.kav) | recipes | positive | a city through a dict and an optional address |
| [recipes-length-of-a-delivery-note](recipes-length-of-a-delivery-note.kav) | recipes | positive | an optional note's length through `?.` calls |
| n/a | stages | | whether the value is `none` is a value of the run; the spec gives `?.` no rule that changes with the stage (2.7) |
