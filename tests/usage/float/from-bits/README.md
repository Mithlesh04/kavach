# float.from_bits

`Float.from_bits(n)` gives the `Float` whose IEEE 754 bits are `n`, a `UInt64` ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)). It undoes [`x.bits()`](../bits/README.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-half](basic-half.kav) | basic | positive | the bits of 0.5 read back |
| n/a | forms | | one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs-expression](inputs-expression.kav) | inputs | positive | an expression as the argument: the next `Float` after 1.0 |
| n/a | types | | for a `Float` only |
| [nest-in-product](nest-in-product.kav) | nest | positive | inside a product |
| [chain-then-fract](chain-then-fract.kav) | chain | positive | from_bits, then fract |
| [places-lambda](places-lambda.kav) | places | positive | inside a lambda |
| [mix-flip-sign](mix-flip-sign.kav) | mix | positive | flipping the sign bit with ^ and reading the bits back gives the negative |
| [mix-record-method.cases.toml](../mix-record-method.cases.toml) | mix | positive, 1 row | the row `from-bits`: inside a record's method |
| [mix-dict-of-tuples.cases.toml](../mix-dict-of-tuples.cases.toml) | mix | positive, 1 row | the row `from-bits`: in tuples kept in a dict, printed whole |
| [mix-lambda-closure.cases.toml](../mix-lambda-closure.cases.toml) | mix | positive, 1 row | the row `from-bits`: in a lambda that closes over a local |
| [mix-spawn-wait.cases.toml](../mix-spawn-wait.cases.toml) | mix | positive, 1 row | the row `from-bits`: in two spawned tasks, waited for in order |
| [mix-if-let.cases.toml](../mix-if-let.cases.toml) | mix | positive, 1 row | the row `from-bits`: under an `if let` with an `else` |
| [mix-union-payload.cases.toml](../mix-union-payload.cases.toml) | mix | positive, 1 row | the row `from-bits`: on a union variant's payload in a `match` |
| [mix-named-default.cases.toml](../mix-named-default.cases.toml) | mix | positive, 1 row | the row `from-bits`: with default and named arguments |
| [mix-module-constant-example.cases.toml](../mix-module-constant-example.cases.toml) | mix | positive, 1 row | the row `from-bits`: a module constant in an `example` |
| [mix-frozen-list.cases.toml](../mix-frozen-list.cases.toml) | mix | positive, 1 row | the row `from-bits`: mapped over a frozen list |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | zero, the smallest and largest values, the sign bit alone |
| [misuse-text-argument](misuse-text-argument.kav) | misuse | negative | text is not a `UInt64` |
| n/a | fails | | every `UInt64` is some `Float`, so it never panics |
| [recipes-read-saved-values](recipes-read-saved-values.kav) | recipes | positive | values saved as raw bits are read back and added up |
| [recipes-decode-gps-fixes](recipes-decode-gps-fixes.kav) | recipes | positive | GPS fixes decoded from raw bits |
| [recipes-special-values](recipes-special-values.kav) | recipes | positive | special float values from their bits |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row (`from-bits`) | the same result for a constant and for a parameter |
| [conformance: float-bits-round-trip](../../../conformance/14-standard-library/float-bits-round-trip.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: float-bits-of-infinity-and-nan](../../../conformance/14-standard-library/float-bits-of-infinity-and-nan.kav) | edges | conformance | already a conformance test, linked, not copied |
| [conformance: float-from-bits-needs-a-uint64](../../../conformance/14-standard-library/float-from-bits-needs-a-uint64.kav) | misuse | conformance | already a conformance test, linked, not copied |
