# record.methods

Methods declared in a type's body with `self`, functions without `self` called on the type, and methods added later with `extend`. See spec [2.5](../../../../docs/spec/02-types/05-methods.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-method-with-a-parameter](basic-method-with-a-parameter.kav) | basic | positive | A method with `self` and a parameter |
| [forms-method-calls-another-method](forms-method-calls-another-method.kav) | forms | positive | `self.area()` inside another method |
| [forms-extend-a-record](forms-extend-a-record.kav) | forms | positive | `extend Rect { … }` |
| [layout.matrix.toml](layout.matrix.toml) | layout | positive, pairwise | Parameters and arguments over lines, with comments and blank lines; `.join` starting the next line; positional, named and mixed arguments; every type; 0, 1, 2 and 4 parameters (1.1) |
| n/a | inputs | | A method's arguments are a function's (chapter 3) |
| [conformance: generic-types-have-methods](../../../conformance/02-types/generic-types-have-methods.kav) | types | conformance | Methods of a generic record, linked, not copied |
| [nest-in-an-expression](nest-in-an-expression.kav) | nest | positive | Two results added in one expression |
| [chain-copy-then-area](chain-copy-then-area.kav) | chain | positive | A method that gives a record, then more methods |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | Called inside a lambda |
| [places-in-a-match-arm](places-in-a-match-arm.kav) | places | positive | Called on a value a `match` arm takes |
| [mix-method-gives-a-changed-copy](mix-method-gives-a-changed-copy.kav) | mix | positive | A method that returns `self with { … }` |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 12 rows | Through a generic interface bound, in match guards, one that fails with `try`, a type function with a default, through `?.`, records in a dict, a union's added method, a task, a module constant, example lines, a test block, a `while` condition |
| [edges-on-an-empty-list-field](edges-on-an-empty-list-field.kav) | edges | positive | A sum over an empty list field is 0 |
| [misuse-method-the-type-lacks](misuse-method-the-type-lacks.kav) | misuse | negative | A method the type doesn't have |
| [misuse-a-method-nobody-calls](misuse-a-method-nobody-calls.kav) | misuse | warning | a method never called gets a warning |
| [misuse-used-without-its-parentheses](misuse-used-without-its-parentheses.kav) | misuse | negative | `door.area` for `door.area()` |
| n/a | fails | | A method fails only as its body does (chapter 5) |
| [recipes-invoice](recipes-invoice.kav) | recipes | positive | Lines, tax and total of an invoice |
| [recipes-shopping-cart](recipes-shopping-cart.kav) | recipes | positive | a cart type that adds items and totals itself |
| [recipes-temperature-conversions](recipes-temperature-conversions.kav) | recipes | positive | a temperature type that converts and labels itself |
| [stages-known-argument-breaks-require](stages-known-argument-breaks-require.kav) | stages | negative | A known argument that always breaks `require`: a compile error (7.7) |
| [stages-worked-out-argument-breaks-require](stages-worked-out-argument-breaks-require.kav) | stages | failure; failure under test | The same argument worked out while running: a panic |

Covered by conformance, not repeated: a function without `self` called on the type ([methods](../../../conformance/02-types/methods.kav)), `extend String` ([extend-adds-methods](../../../conformance/02-types/extend-adds-methods.kav)), methods for every item type of a collection ([collections-take-added-methods](../../../conformance/02-types/collections-take-added-methods.kav)), an item type written out ([collection-extend-names-its-item-types](../../../conformance/02-types/collection-extend-names-its-item-types.kav)), a built-in name ([added-methods-keep-built-in-names](../../../conformance/02-types/added-methods-keep-built-in-names.kav)), generic types extended in other files ([generic-types-are-extended-elsewhere](../../../conformance/02-types/generic-types-are-extended-elsewhere)).
