# float.bits

`x.bits()` gives a `Float`'s 64 bits in IEEE 754 form, as a `UInt64`, for binary formats ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)). [`Float.from_bits`](../from-bits/README.md) gives the `Float` back.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-half](basic-half.kav) | basic | positive | the bits of 0.5 |
| n/a | forms | | one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs-call-result](inputs-call-result.kav) | inputs | positive | on a call's result |
| n/a | types | | for a `Float` only |
| [nest-sign-bit](nest-sign-bit.kav) | nest | positive | inside a shift that keeps the sign bit |
| [chain-then-count-ones](chain-then-count-ones.kav) | chain | positive | bits, then count_ones |
| [places-lambda](places-lambda.kav) | places | positive | inside a lambda |
| [mix-bit-and](mix-bit-and.kav) | mix | positive | a shift and a mask take the exponent field out of 1.0's bits |
| [mix-record-method.cases.toml](../mix-record-method.cases.toml) | mix | positive, 1 row | the row `bits`: inside a record's method |
| [mix-dict-of-tuples.cases.toml](../mix-dict-of-tuples.cases.toml) | mix | positive, 1 row | the row `bits`: in tuples kept in a dict, printed whole |
| [mix-lambda-closure.cases.toml](../mix-lambda-closure.cases.toml) | mix | positive, 1 row | the row `bits`: in a lambda that closes over a local |
| [mix-spawn-wait.cases.toml](../mix-spawn-wait.cases.toml) | mix | positive, 1 row | the row `bits`: in two spawned tasks, waited for in order |
| [mix-if-let.cases.toml](../mix-if-let.cases.toml) | mix | positive, 1 row | the row `bits`: under an `if let` with an `else` |
| [mix-optional-chain.cases.toml](../mix-optional-chain.cases.toml) | mix | positive, 1 row | the row `bits`: called through `?.`, with `??` for none |
| [mix-union-payload.cases.toml](../mix-union-payload.cases.toml) | mix | positive, 1 row | the row `bits`: on a union variant's payload in a `match` |
| [mix-named-default.cases.toml](../mix-named-default.cases.toml) | mix | positive, 1 row | the row `bits`: with default and named arguments |
| [mix-module-constant-example.cases.toml](../mix-module-constant-example.cases.toml) | mix | positive, 1 row | the row `bits`: a module constant in an `example` |
| [mix-frozen-list.cases.toml](../mix-frozen-list.cases.toml) | mix | positive, 1 row | the row `bits`: mapped over a frozen list |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | the smallest, smallest normal and largest values, zero |
| [misuse-into-int](misuse-into-int.kav) | misuse | negative | the result is a `UInt64`, not an `Int` |
| n/a | fails | | bits never panics |
| [recipes-negative-zero](recipes-negative-zero.kav) | recipes | positive | negative zero equals zero, so its sign bit tells the two apart |
| [recipes-float-fields](recipes-float-fields.kav) | recipes | positive | a float split into sign, exponent and fraction |
| [recipes-settings-changed](recipes-settings-changed.kav) | recipes | positive | settings compared by their bits |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row (`bits`) | the same result for a constant and for a parameter |
| [conformance: float-bits-round-trip](../../../conformance/14-standard-library/float-bits-round-trip.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: float-bits-of-negative-zero](../../../conformance/14-standard-library/float-bits-of-negative-zero.kav) | edges | conformance | already a conformance test, linked, not copied |
| [conformance: float-bits-of-infinity-and-nan](../../../conformance/14-standard-library/float-bits-of-infinity-and-nan.kav) | edges | conformance | already a conformance test, linked, not copied |
