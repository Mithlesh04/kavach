# match (on optionals)

`match` on a `T?`: a `none` arm, and arms for the value: a name, exact values, ranges, guards, or the variants of the union inside. Every case, `none` included, must be covered. See spec [4.3](../../../../docs/spec/04-control-flow.md#43-match) and [2.7](../../../../docs/spec/02-types/07-optionals.md). `match` on unions is in [union/match](../../union/match/README.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-none-and-a-value](basic-none-and-a-value.kav) | basic | positive | A `none` arm and a name arm |
| [forms-values-and-ranges](forms-values-and-ranges.kav) | forms | positive | A value, a range, `none`, `_` |
| [conformance: match-on-an-optional-may-list-its-variants](../../../conformance/04-control-flow/match-on-an-optional-may-list-its-variants.kav) | forms | conformance | The inner union's variants and `none` |
| [conformance: a-record-pattern-matches-a-present-optional](../../../conformance/04-control-flow/a-record-pattern-matches-a-present-optional.kav) | forms | conformance | A record pattern and `none` |
| n/a | layout | | Made by the tool from other cases |
| n/a | inputs | | `match` takes any value; the arms are what change |
| [conformance: none-in-an-inline-union-makes-it-optional](../../../conformance/02-types/none-in-an-inline-union-makes-it-optional.kav) | types | conformance | An inline union with `none` as a member |
| [conformance: match-with-a-none-arm-is-optional](../../../conformance/02-types/match-with-a-none-arm-is-optional.kav) | types | conformance | An arm that gives `none` makes the result optional |
| [types-name-after-none-is-plain](types-name-after-none-is-plain.kav) | types | positive | In a match on an Int?, a name arm after the none arm binds a plain Int, so it adds without a default |
| n/a | nest | | Covered by `places`: a `match` inside a lambda's call |
| n/a | chain | | A `match` gives a value, not a call to chain |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | Inside a lambda, by the variants inside |
| [mix-dict-read-in-a-loop](mix-dict-read-in-a-loop.kav) | mix | positive | In a loop over dict reads |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 9 rows | ranges in a `for`, a `none` arm that fails, a record pattern with a guard, `pop` in a `while`, text from `?.`, a task's result, a generic function, examples, `Char` guards |
| n/a | edges | | The edge values of the value inside are in [forms-values-and-ranges](forms-values-and-ranges.kav) |
| [misuse-none-not-covered](misuse-none-not-covered.kav) | misuse | negative | No `none` arm |
| n/a | fails | | Every case is covered when compiling, so it can't fail while running |
| [recipes-greeting](recipes-greeting.kav) | recipes | positive | A greeting by nickname or full name |
| [recipes-port-from-settings](recipes-port-from-settings.kav) | recipes | positive | a port read from settings, matched for none, low and other ports |
| [recipes-last-seen](recipes-last-seen.kav) | recipes | positive | when a user was last seen, or never |
| n/a | stages | | As [union/match](../../union/match/README.md): covering is checked when compiling, whatever the value |
