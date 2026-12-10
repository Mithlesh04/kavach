# match (on Json)

`Json` is a built-in union, so `match` sees its variants: `Null`, `Boolean`, `Number`, `Text`, `Array`, `Object`, each written with `Json.` in front. See spec [2.12](../../../../docs/spec/02-types/12-json.md) and [4.3](../../../../docs/spec/04-control-flow.md#43-match). `match` on declared unions is in [union/match](../../union/match/README.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-kind-of-value](basic-kind-of-value.kav) | basic | positive | Some variants and `_` |
| [forms-every-variant](forms-every-variant.kav) | forms | positive | Every variant, no `_` |
| n/a | layout | | No line break changes a `match`; the tool makes layout cases |
| n/a | inputs | | It takes any `Json` value: a parameter in basic, a loop's item in mix |
| n/a | types | | Only `Json` here; other unions are in [union/match](../../union/match/README.md) |
| n/a | nest | | A `match` on `Json` nests as any `match` does: [syntax/match](../../syntax/match/README.md) |
| n/a | chain | | A `match` is not a call; its value is used as any value is |
| [places-recursive-function](places-recursive-function.kav) | places | positive | In a function that calls itself on nested values |
| [mix-count-in-a-loop](mix-count-in-a-loop.kav) | mix | positive | In a `for` loop over an array |
| [mix-guards-and-fail.cases.toml](mix-guards-and-fail.cases.toml) | mix | positive, 4 rows | Guards on digits and text, `fail` for the rest, caught in a `for` loop |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | `Json.Number` gives its digits as written |
| [misuse-bare-variant](misuse-bare-variant.kav) | misuse | negative | A variant without `Json.` |
| n/a | fails | | A `match` covers every variant, so it can't fail while running |
| [recipes-flatten-paths](recipes-flatten-paths.kav) | recipes | positive | Write a config out as dotted paths |
| [recipes-describe-each-field](recipes-describe-each-field.kav) | recipes | positive | What kind of value each field of a row holds |
| [recipes-sum-every-number](recipes-sum-every-number.kav) | recipes | positive | Every whole number of a document added up |
| [stages-known-and-parsed](stages-known-and-parsed.kav) | stages | positive | The same arm for a known and a parsed `Json` |

Covered by conformance, not repeated: [variants-named-like-jsons-are-written-with-their-type](../../../conformance/02-types/variants-named-like-jsons-are-written-with-their-type.kav), [json-parsed-values-act-like-made-ones](../../../conformance/02-types/json-parsed-values-act-like-made-ones.kav).
