# unknown.is

`x is T` checks the type of the value an `Unknown` holds, exactly; inside `if x is T { … }` the value is a `T`. Several types joined by `|` give that inline union. See spec [2.23](../../../../docs/spec/02-types/23-unknown.md). `is` on other values is in [operators/is](../../operators/is/README.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-narrow-to-int](basic-narrow-to-int.kav) | basic | positive | Narrowed to `Int` |
| [forms-exact-type](forms-exact-type.kav) | forms | positive | A generic type's arguments count |
| [conformance: is-narrows-an-unknown](../../../conformance/02-types/is-narrows-an-unknown.kav) | forms | conformance | `String \| Bool`: already a conformance test, linked, not copied |
| n/a | layout | | Made by the tool from the other cases |
| [inputs-field-item-and-call](inputs-field-item-and-call.kav) | inputs | positive | A field, a list item and a call's result |
| [types.cases.toml](types.cases.toml) | types | positive, 9 rows | Numbers, text, tuples, dicts and nested lists, matched or not |
| [nest-in-an-and-condition](nest-in-an-and-condition.kav) | nest | positive | Narrowed in the rest of an `and` |
| [chain-methods-after-the-check](chain-methods-after-the-check.kav) | chain | positive | Text methods after `is String` |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | Inside a lambda |
| [mix-settings-dict](mix-settings-dict.kav) | mix | positive | A dict of settings, with `if let` |
| [mix-fail-on-the-wrong-type](mix-fail-on-the-wrong-type.kav) | mix | positive | In a function that `fail`s, with `try` and `catch` |
| [mix-generic-function-fills-a-dict](mix-generic-function-fills-a-dict.kav) | mix | positive | Lists a generic function put in a dict, told apart by item type |
| [mix-results-of-tasks](mix-results-of-tasks.kav) | mix | positive | On what spawned tasks give, added after `wait()` |
| [mix-test-block](mix-test-block.kav) | mix | positive | In a `test` block's `assert` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | `none` in an optional, empty lists and dicts, empty text, deep nesting |
| [conformance: a-check-on-an-unknown-is-exact](../../../conformance/02-types/a-check-on-an-unknown-is-exact.kav) | edges | conformance | Already a conformance test, linked, not copied |
| [conformance: a-check-on-an-unknown-keeps-a-functions-limit](../../../conformance/02-types/a-check-on-an-unknown-keeps-a-functions-limit.kav) | edges | conformance | Already a conformance test, linked, not copied |
| [misuse-use-after-the-if](misuse-use-after-the-if.kav) | misuse | negative | Used as an `Int` after the `if` |
| [conformance: else-does-not-narrow-an-unknown](../../../conformance/02-types/else-does-not-narrow-an-unknown.kav) | misuse | conformance | Already a conformance test, linked, not copied |
| [conformance: an-unknown-is-not-checked-against-an-interface-yet](../../../conformance/02-types/an-unknown-is-not-checked-against-an-interface-yet.kav) | misuse | conformance | Already a conformance test, linked, not copied |
| [conformance: a-variant-check-on-an-unknown-is-an-error](../../../conformance/02-types/a-variant-check-on-an-unknown-is-an-error.kav) | misuse | conformance | Already a conformance test, linked, not copied |
| n/a | fails | | A check never fails while running: it gives `true` or `false` |
| [recipes-format-log-fields](recipes-format-log-fields.kav) | recipes | positive | Log fields of any type on one line |
| [recipes-read-a-count-from-a-cache](recipes-read-a-count-from-a-cache.kav) | recipes | positive | a count read from a cache only when it holds an Int |
| [recipes-sum-numbers-in-a-payload](recipes-sum-numbers-in-a-payload.kav) | recipes | positive | numbers and number lists added, the rest skipped |
| [stages-known-type-warns](stages-known-type-warns.kav) | stages | warning | Checked while running on an `Unknown`, answered while compiling on a known type |
