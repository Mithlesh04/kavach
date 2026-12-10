# dict.remove

`d.remove(key: K)` takes `key` and its value out of the dict. It changes the dict, so like `push` it needs a `let`; on a dict entry it changes the value inside, and a missing key there panics ([2.2](../../../../docs/spec/02-types/02-collections.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-remove-a-key](basic-remove-a-key.kav) | basic | positive | one key out, the rest in order |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs-loop-variable](inputs-loop-variable.kav) | inputs | positive | keys from a `for` loop |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | keys of every built-in value type; empty, one key and two |
| [nest-on-dict-entry](nest-on-dict-entry.kav) | nest | positive | on a dict inside a dict |
| n/a | chain | | the spec gives remove no result to chain |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-tuple-keys-in-a-match.cases.toml](mix-tuple-keys-in-a-match.cases.toml) | mix | positive, 4 rows | tuple keys removed by a `match` guard in a `for` |
| [mix-test-block](mix-test-block.kav) | mix | positive | keys a set names removed, checked by a `test` block |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | the only key, -0.0, tuple and Unicode keys, a full dict |
| [edges-room-again](edges-room-again.kav) | edges | positive | room made in a full dict |
| [misuse-on-const](misuse-on-const.kav) | misuse | negative | on a `const` |
| [fails-missing-entry](fails-missing-entry.kav) | fails | failure | on the entry of a missing key |
| [recipes-drop-expired-sessions](recipes-drop-expired-sessions.kav) | recipes | positive | expired sessions removed |
| [recipes-cancel-orders](recipes-cancel-orders.kav) | recipes | positive | orders cancelled, unknown ids reported |
| [recipes-borrow-library-books](recipes-borrow-library-books.kav) | recipes | positive | a book taken off the shelf with its last copy |
| n/a | stages | | a change is checked only while running: a missing entry panics whether the key is known or not (2.2; 1.8 lists no compile check for it) |
| [conformance: removing-a-key-keeps-the-order-of-the-rest](../../../conformance/02-types/removing-a-key-keeps-the-order-of-the-rest.kav) | edges | positive | order kept in a large dict |
| [conformance: map-methods-read-keys-and-values](../../../conformance/02-types/map-methods-read-keys-and-values.kav) | edges | positive | removing a missing key |
