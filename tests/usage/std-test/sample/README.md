# std.test.Sample

`Sample` is the interface of a type that makes its own generated values: `fn sample(gen: Gen) -> Self`. Whenever `kavach test` needs a value of the type, it calls `sample` with a `Gen` it seeds, so a run can be repeated. A value that breaks the type's `invariant` is not used, and `sample` is called again. `sample` needs no `uses`, and `Sample` and `Gen` need no `use`. Spec [11.3](../../../../docs/spec/11-testing/03-generated-values.md#113-generated-values), [14.7](../../../../docs/spec/14-standard-library/07-test.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-points-in-a-square](basic-points-in-a-square.kav) | basic | positive | the spec's `Point`, with an `ensure` on its distance |
| [forms-extend-a-union](forms-extend-a-union.kav) | forms | positive | a union implements it with `extend` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the declaration means |
| n/a | inputs | | `sample` always takes the run's `Gen`; what it draws from it is in the `Gen` methods' own folders ([gen-int](../gen-int/README.md), [gen-pick](../gen-pick/README.md)) |
| [types.cases.toml](types.cases.toml) | types | positive, 5 rows | a field of `Int`, `Bool`, `String`, `[Int]` and `String?` |
| [nest-in-a-list-parameter](nest-in-a-list-parameter.kav) | nest | positive | a list of sampled values as the parameter |
| n/a | chain | | `sample` is called by `kavach test`, not by the program, so nothing chains on it |
| [places-a-require-every-sample-meets](places-a-require-every-sample-meets.kav) | places | positive | values for a function with a `require` |
| [mix-invariant-skips-a-sample](mix-invariant-skips-a-sample.kav) | mix | positive | a value that breaks the `invariant` is not used |
| [mix-a-ticket-with-a-union-field](mix-a-ticket-with-a-union-field.kav) | mix | positive | a union field picked, then matched |
| [edges-every-sample-is-the-same](edges-every-sample-is-the-same.kav) | edges | positive | a sample with one possible value |
| [fails-ensure-broken-by-a-sampled-value](fails-ensure-broken-by-a-sampled-value.kav) | fails | failure | every sampled value breaks the `ensure` |
| [misuse-no-sample-method](misuse-no-sample-method.kav) | misuse | negative | `: Sample` without `fn sample` |
| [recipes-email-addresses](recipes-email-addresses.kav) | recipes | positive | the spec's `Email` |
| [recipes-a-basket-with-free-delivery](recipes-a-basket-with-free-delivery.kav) | recipes | positive | a list of prices filled in a `for` loop, and a delivery fee |
| [recipes-meetings-in-office-hours](recipes-meetings-in-office-hours.kav) | recipes | positive | an `invariant` keeps every meeting inside office hours |
| [stages-only-kavach-test-calls-it](stages-only-kavach-test-calls-it.kav) | stages | positive | `kavach run` doesn't call `sample`; `kavach test` does |

Not written: a sample whose every value breaks the invariant (11.3 says the value isn't used and `sample` is called again, but not when the run gives up). The `Gen` methods' cases each use `Sample` too.
