# unknown.match

A `match` on an `Unknown` takes type arms (`n: Int =>`, with or without a guard, several types joined by `|`) and a `_ =>` arm. Value, variant and record patterns are compile errors there. See spec [2.23](../../../../docs/spec/02-types/23-unknown.md) and [4.3](../../../../docs/spec/04-control-flow.md#43-match).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-type-arms](basic-type-arms.kav) | basic | positive | Type arms and `_` |
| [forms-type-without-a-name](forms-type-without-a-name.kav) | forms | positive | `_: Float` and `_: String \| Char` |
| [conformance: a-match-on-an-unknown-takes-type-arms](../../../conformance/02-types/a-match-on-an-unknown-takes-type-arms.kav) | forms | conformance | A guard and several types: already a conformance test, linked, not copied |
| n/a | layout | | Made by the tool from the other cases |
| [inputs-a-calls-result](inputs-a-calls-result.kav) | inputs | positive | A call's result matched straight away |
| [types-generic-and-tuple-arms](types-generic-and-tuple-arms.kav) | types | positive | `Box<Int>`, `Box<String>` and `(Int, Int)` arms |
| [nest-a-match-in-an-arm](nest-a-match-in-an-arm.kav) | nest | positive | A union taken out, then matched by variant |
| [chain-methods-in-an-arm](chain-methods-in-an-arm.kav) | chain | positive | Text methods on the arm's value |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | Inside a lambda |
| [mix-sum-payloads](mix-sum-payloads.kav) | mix | positive | In a loop over records |
| [mix-guards-on-type-arms.cases.toml](mix-guards-on-type-arms.cases.toml) | mix | positive, 8 rows | Type arms with guards, a record's field and two members in one arm |
| [mix-arms-that-fail](mix-arms-that-fail.kav) | mix | positive | Arms that `fail`, caught in a `for` loop |
| [mix-break-in-an-arm](mix-break-in-an-arm.kav) | mix | positive | A guarded arm that `break`s a `while` loop |
| [mix-values-of-a-dict](mix-values-of-a-dict.kav) | mix | positive | On a dict's values, after the dict is printed |
| [edges-an-optional-arm](edges-an-optional-arm.kav) | edges | positive | An `Int?` matches `Int?`, not `Int` |
| [misuse-record-pattern](misuse-record-pattern.kav) | misuse | negative | A record pattern |
| [conformance: a-match-on-an-unknown-needs-a-wildcard-arm](../../../conformance/02-types/a-match-on-an-unknown-needs-a-wildcard-arm.kav) | misuse | conformance | Already a conformance test, linked, not copied |
| [conformance: a-value-pattern-on-an-unknown-is-an-error](../../../conformance/02-types/a-value-pattern-on-an-unknown-is-an-error.kav) | misuse | conformance | Already a conformance test, linked, not copied |
| n/a | fails | | The `_` arm every such `match` has takes any value, so it never fails while running |
| [recipes-cells-of-a-row](recipes-cells-of-a-row.kav) | recipes | positive | A row of mixed values as text cells |
| [recipes-route-event-payloads](recipes-route-event-payloads.kav) | recipes | positive | event payloads matched by their type |
| [recipes-plugin-setting-as-a-number](recipes-plugin-setting-as-a-number.kav) | recipes | positive | a plugin setting read as a number from any type |
| n/a | stages | | Which arm an `Unknown` takes is only known while running, and `check`, `build` and `test` add nothing |
