# list.pop

`xs.pop() -> T?` takes the last item out of the list and gives it, or gives `none` for an empty list. It changes the list, so it needs a `let`; it works on an item or a dict entry too ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md), [2.2](../../../../docs/spec/02-types/02-collections.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-take-last](basic-take-last.kav) | basic | positive | the last plate comes off |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 3 rows | a variable, an item, the last item |
| [inputs-dict-entry](inputs-dict-entry.kav) | inputs | positive | pop on a dict entry |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | every built-in value type, empty, one and many items |
| [nest-in-while](nest-in-while.kav) | nest | positive | inside print, in a while loop |
| [chain-optional-method](chain-optional-method.kav) | chain | positive | `pop()?.upper()` |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 10 rows | `if let` in `while`, a `match` with a guard, a record's field, an error function with `try`, dict entries in `for`, a generic function, a task, a tuple taken apart, a default argument, a test block |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | one, Unicode, nested, full limited list |
| [misuse-position-argument](misuse-position-argument.kav) | misuse | negative | `pop(0)` is refused |
| [fails-missing-dict-key](fails-missing-dict-key.kav) | fails | failure | pop on a missing dict entry panics |
| [recipes-undo-the-last-edit](recipes-undo-the-last-edit.kav) | recipes | positive | undo the last edit |
| [recipes-balanced-brackets](recipes-balanced-brackets.kav) | recipes | positive | brackets checked with a stack |
| [recipes-deal-cards](recipes-deal-cards.kav) | recipes | positive | one card from the top of the deck to each player |
| n/a | stages | | pop never fails on a list: an empty one gives none; 1.8 gives no compile-time check for a missing dict key |
| [conformance: pop-takes-the-last-item](../../../conformance/14-standard-library/pop-takes-the-last-item.kav) | basic | positive | pop, empty list, copies |
| [conformance: pop-on-a-const-list-is-an-error](../../../conformance/14-standard-library/pop-on-a-const-list-is-an-error.kav) | misuse | negative | pop on a const |
