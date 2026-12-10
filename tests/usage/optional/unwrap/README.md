# optional.unwrap

`x.unwrap()` gives the value an optional holds, or panics on `none`. Outside `test` blocks and `example` clauses it gets a warning; on a value known to be `none` it is a compile error. See spec [2.7](../../../../docs/spec/02-types/07-optionals.md) and [1.8](../../../../docs/spec/01-basics/08-operators.md).

The warning's code is `unwrap` (13.6).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-present-value](basic-present-value.kav) | basic | warning | The value, with a warning |
| n/a | forms | | There is one way to write it: `x.unwrap()` |
| n/a | layout | | Made by the tool from other cases |
| n/a | inputs | | It takes no argument |
| [conformance: unwrap-gives-the-value-of-every-kind](../../../conformance/02-types/unwrap-gives-the-value-of-every-kind.kav) | types | conformance | On an optional of every kind of value |
| [nest-in-arithmetic](nest-in-arithmetic.kav) | nest | warning | In arithmetic |
| [chain-into-a-field](chain-into-a-field.kav) | chain | warning | A field and a method after it |
| [conformance: unwrap-outside-tests-warns](../../../conformance/02-types/unwrap-outside-tests-warns.kav) | places | conformance | In a function and an `example` clause |
| [conformance: unwrap-in-a-test-does-not-warn](../../../conformance/02-types/unwrap-in-a-test-does-not-warn.kav) | places | conformance | In a `test` block, with no warning |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 8 rows | in `test` blocks and `example` lines: a found record's field, a dict read, a `for` over optionals, a task's result, a generic function, a field set by `with`, `first` and `pop`, a module constant |
| [edges-zero-and-empty-are-values](edges-zero-and-empty-are-values.kav) | edges | warning | `0` and `""` are values, not `none` |
| [misuse-known-none](misuse-known-none.kav) | misuse | negative | On a value known to be `none` |
| [fails-dict-key-not-there](fails-dict-key-not-there.kav) | fails | failure | A missing key panics |
| [conformance: unwrap-none-panics](../../../conformance/02-types/unwrap-none-panics.kav) | fails | conformance | `none` from a call panics |
| [recipes-in-a-test](recipes-in-a-test.kav) | recipes | positive | A test reads a result it knows is there |
| [recipes-test-a-price-lookup](recipes-test-a-price-lookup.kav) | recipes | positive | a test reads looked-up prices with unwrap |
| [recipes-test-a-cookie-reader](recipes-test-a-cookie-reader.kav) | recipes | positive | a test unwraps values read from a cookie line |
| [stages-let-a-loop-may-set](stages-let-a-loop-may-set.kav) | stages | warning, failure | A `let` a loop may set is not known, so unwrap panics while running; [misuse-known-none](misuse-known-none.kav) is the known case |
