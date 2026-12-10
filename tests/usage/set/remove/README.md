# set.remove

`s.remove(x: T)` takes `x` out of the set; the other values keep their order. It changes the set, so like `push` it needs a `let`, and it works on a dict entry or a record's field too ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md), [2.2](../../../../docs/spec/02-types/02-collections.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-remove-tag](basic-remove-tag.kav) | basic | positive | one tag out, the rest in order |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs-other-set](inputs-other-set.kav) | inputs | positive | values from walking another set |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | every built-in value type; the sample alone, with another, and missing |
| [nest-on-dict-entry](nest-on-dict-entry.kav) | nest | positive | on the set under a dict key |
| n/a | chain | | the spec gives remove no result to chain |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-in-a-record-method.cases.toml](mix-in-a-record-method.cases.toml) | mix | positive, 4 rows | in a record's method, with `with` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | the only value, -0.0, dicts and lists, Unicode |
| [edges-room-again](edges-room-again.kav) | edges | positive | room made in a full set |
| [misuse-wrong-type](misuse-wrong-type.kav) | misuse | negative | a value of another type |
| n/a | fails | | it never fails while running |
| [recipes-unsubscribe](recipes-unsubscribe.kav) | recipes | positive | unsubscribed addresses removed |
| [recipes-shopping-list](recipes-shopping-list.kav) | recipes | positive | items crossed off a shopping list |
| [recipes-build-order](recipes-build-order.kav) | recipes | positive | tasks run once what they wait on is done |
| n/a | stages | | the spec checks none of its values while compiling (1.8 covers operators, indexes and `unwrap`, not this method), so values known while compiling and values worked out while running give the same result in every stage |
| [conformance: set-methods-on-empty-and-missing-values](../../../conformance/14-standard-library/set-methods-on-empty-and-missing-values.kav) | edges | positive | removing a value the set doesn't hold |
| [conformance: set-readded-value-goes-last](../../../conformance/14-standard-library/set-readded-value-goes-last.kav) | edges | positive | removed and added again goes last |
