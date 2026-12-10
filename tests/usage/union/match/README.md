# match (on unions)

`match` on a declared union: an arm per variant, fields taken by name, renamed or ignored, guards, nested variants, and arms that leave. Every variant must be covered. See spec [4.3](../../../../docs/spec/04-control-flow.md#43-match) and [2.6](../../../../docs/spec/02-types/06-unions.md). `match` on optionals is in [optional/match](../../optional/match/README.md); type arms on `Unknown` are in [unknown/match](../../unknown/match/README.md), and `match` as a statement in [syntax/match](../../syntax/match/README.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-every-variant](basic-every-variant.kav) | basic | positive | One arm per enum variant |
| [conformance: match-variants](../../../conformance/04-control-flow/match-variants.kav) | forms | conformance | Fields by name, renamed, ignored, with guards |
| [conformance: match-covers-nested-variants](../../../conformance/04-control-flow/match-covers-nested-variants.kav) | forms | conformance | Nested variants cover the outer one |
| [forms-wildcard-covers-the-rest](forms-wildcard-covers-the-rest.kav) | forms | positive | A `_` arm covers the variants left |
| n/a | layout | | Made by the tool from other cases |
| n/a | inputs | | `match` takes any value; the arms are what change |
| [types-record-in-a-variant](types-record-in-a-variant.kav) | types | positive | A record pattern inside a variant |
| [conformance: match-on-variants-with-text](../../../conformance/02-types/match-on-variants-with-text.kav) | types | conformance | An enum whose variants carry text |
| [conformance: a-match-on-an-inline-union-covers-every-member](../../../conformance/02-types/a-match-on-an-inline-union-covers-every-member.kav) | types | conformance | An inline union, by member type |
| [conformance: an-arm-takes-several-members](../../../conformance/02-types/an-arm-takes-several-members.kav) | types | conformance | One arm for several members |
| n/a | nest | | Covered by `mix`: a `match` on the right of `+=` |
| n/a | chain | | A `match` gives a value, not a call to chain |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | Inside a lambda |
| [conformance: a-match-arm-may-leave](../../../conformance/04-control-flow/a-match-arm-may-leave.kav) | places | conformance | An arm that returns, breaks or continues |
| [mix-count-in-a-loop](mix-count-in-a-loop.kav) | mix | positive | In a `for` loop with `+=` |
| [mix-optional-from-a-dict-with-guards.cases.toml](mix-optional-from-a-dict-with-guards.cases.toml) | mix | positive, 5 rows | An optional from a dict lookup, with guards and a `none` arm |
| [mix-arm-fails-and-caller-catches](mix-arm-fails-and-caller-catches.kav) | mix | positive | An arm that `fail`s, caught in a `for` loop |
| [mix-record-field-in-a-method](mix-record-field-in-a-method.kav) | mix | positive | On a record's field, in its method, mapped by a lambda |
| [mix-example-and-module-constant](mix-example-and-module-constant.kav) | mix | positive | A function with `example` lines, counting a module constant |
| [mix-while-until-back-to-start](mix-while-until-back-to-start.kav) | mix | positive | In a `while` loop that `break`s |
| [conformance: match-arm-that-never-matches-warns](../../../conformance/04-control-flow/match-arm-that-never-matches-warns.kav) | edges | conformance | An arm after `_` warns |
| [misuse-guard-does-not-cover](misuse-guard-does-not-cover.kav) | misuse | negative | A guarded arm alone doesn't cover its variant |
| [conformance: match-must-cover-every-case](../../../conformance/04-control-flow/match-must-cover-every-case.kav) | misuse | conformance | A variant left out |
| [conformance: match-must-cover-variants-with-fields](../../../conformance/02-types/match-must-cover-variants-with-fields.kav) | misuse | conformance | A variant with fields left out |
| [conformance: match-cases-are-written-with-their-type](../../../conformance/04-control-flow/match-cases-are-written-with-their-type.kav) | misuse | conformance | A variant without its union's name |
| n/a | fails | | Every case is covered when compiling, so it can't fail while running |
| [recipes-delivery-cost](recipes-delivery-cost.kav) | recipes | positive | Delivery cost from the kind of delivery |
| [recipes-traffic-light](recipes-traffic-light.kav) | recipes | positive | A traffic light stepped through its states |
| [recipes-bank-account-events](recipes-bank-account-events.kav) | recipes | positive | A balance worked out from account events |
| [stages-known-value-must-still-cover](stages-known-value-must-still-cover.kav) | stages | negative | Every variant must be covered, even for a known value |
