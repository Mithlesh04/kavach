# operator.default

`a ?? b` gives the optional `a`'s value, or `b` when `a` is `none`. It binds loosest of all and groups from the right.

Spec: [2.7 Optionals](../../../../docs/spec/02-types/07-optionals.md). Usage cases written from the spec; the rules themselves are checked in [tests/conformance/02-types](../../../conformance/02-types/).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-guest-name](basic-guest-name.kav) | basic | positive | `a ?? b` gives the optional's value when it has one, else the default on the right. |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 6 rows | `??` and the `if let` and `match` it stands for, a chain and its parentheses, a chain that ends with an optional |
| [layout.cases.toml](layout.cases.toml) | layout | positive, 5 rows | broken before and after `??` inside parentheses, over lines in an argument list, no spaces, a block comment between |
| [layout-types.matrix.toml](layout-types.matrix.toml) | layout | positive, matrix | every type of values.toml × `a ?? b ?? c` in 5 layouts (broken before or after each inside parentheses, each part alone, a comment line, a block comment over lines), pairwise |
| n/a | layout | | a line that ends with `??`, or starts with it, outside parentheses: 1.1 says `?` doesn't continue a line, and doesn't say whether `??` is that `?`: an open question |
| [inputs.matrix.toml](inputs.matrix.toml) | inputs | positive; matrix, pairwise | `none` or a value × the optional from a const, let, call, field, list item, `?.` × the default from a literal, const, call, item, arithmetic, another `??` |
| [types.cases.toml](types.cases.toml) | types | positive, 10 rows | `??` on an optional of each type |
| [nest-chain-right-to-left](nest-chain-right-to-left.kav) | nest | positive | `a ?? b ?? c` groups from the right, so the first value present wins. |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 5 rows | `??` binds loosest |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 5 rows | the value feeds `upper`, `len`, `abs`, a comparison; `?.` then `??` |
| [places.cases.toml](places.cases.toml) | places | positive, 11 rows | a module constant, function, method, lambda, task, loop, match arm, if condition, template, argument, a parameter's default |
| [mix.cases.toml](mix.cases.toml) | mix | positive, 4 rows | `get` on a dict in a loop, `first` of an empty list, `map` over optionals, `find` |
| [mix-types-and-places.matrix.toml](mix-types-and-places.matrix.toml) | mix | positive; matrix, pairwise | every type in values.toml × `none` or a value × an if and a while condition, a template, a generic and a named argument, a `return`, a lambda, a match guard |
| [mix-compound-assignment.cases.toml](mix-compound-assignment.cases.toml) | mix | positive, 17 rows | the whole `??` is the right side of every `op=`, on numbers, text, bytes and lists |
| [mix-precedence.cases.toml](mix-precedence.cases.toml) | mix | positive, 15 rows | `??` against `*`, `**`, unary minus, `or`, `and`, a comparison chain, `?.`, `+` on text, another `??`, a range |
| [misuse-precedence.cases.toml](misuse-precedence.cases.toml) | misuse | negative, 5 rows | a comparison, unary minus, `*` or `..` takes the optional itself without parentheses |
| [mix-features.cases.toml](mix-features.cases.toml) | mix | positive, 16 rows | `try` and `catch` around a call that can fail, `for` with `break`, `while`, a dict in match arms, a method, a closure, a generic bound, a tuple and a list taken apart, a variant's payload, a frozen dict, `Shared`, tasks, a module constant |
| [mix-contracts-and-tests](mix-contracts-and-tests.kav) | mix | positive | `??` inside require lines, example lines and a test block, beside the body that uses it too. |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 2 rows | `?? panic("…")` on a missing value |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | 0, false, empty text and an empty list are values |
| [misuse-default-of-another-type](misuse-default-of-another-type.kav) | misuse | negative | The default after `??` must fit the optional's type: an Int can't stand in for a String. |
| [recipes-port-setting](recipes-port-setting.kav) | recipes | positive | A setting read from a dict falls back to a default port when the key is missing. |
| [recipes-display-name-fallbacks](recipes-display-name-fallbacks.kav) | recipes | positive | nickname, else full name, else guest |
| [recipes-count-words](recipes-count-words.kav) | recipes | positive | word counts starting from 0 |
| n/a | stages | | whether the left side is `none` is a value of the run; the spec gives `??` no rule that changes with the stage (2.7) |
