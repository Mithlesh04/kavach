# bytes.as_list

`b.as_list<T>() -> [T]?`: the bytes read as little-endian numbers of the fixed-size type `T`, or `none` when their length isn't a whole number of them. Spec [2.13](../../../../docs/spec/02-types/13-bytes.md).

Conformance: [bytes-read-as-numbers](../../../conformance/02-types/bytes-read-as-numbers.kav) covers every number type.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-uint16](basic-uint16.kav) | basic | positive | as_list reads the bytes as little-endian numbers of one type. |
| n/a | forms | | One form: `b.as_list<T>()` |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-parameter](inputs-parameter.kav) | inputs | positive | as_list reads a chunk of samples given to a function. |
| [types-floats-and-an-int-from-the-same-bytes](types-floats-and-an-int-from-the-same-bytes.kav) | types | positive | the same bytes as `Float32`, as `Int`, and three of them as no whole `Int32`; every other number type is in the edges rows and the conformance test linked above |
| [nest-in-a-sum](nest-in-a-sum.kav) | nest | positive | as_list's numbers are added inside sum. |
| [chain-after-of-list](chain-after-of-list.kav) | chain | positive | as_list reads back what Bytes.of_list wrote. |
| n/a | places | | A method call works the same wherever it is written; the inputs and recipes cases put it in functions and loops |
| [mix-with-optionals-and-lambdas.cases.toml](mix-with-optionals-and-lambdas.cases.toml) | mix | positive, 6 rows | as_list through if let, `??`, a match with a guard, an optional chain in a dict keyed by text, and lambdas given to sum, filter and max |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | one row per case; each row says what it shows |
| [misuse-optional-as-list](misuse-optional-as-list.kav) | misuse | negative | as_list gives an optional list, so it needs a default. |
| n/a | fails | | It never fails: a length that isn't whole gives `none`, as the edges rows show |
| [recipes-loudest-sample](recipes-loudest-sample.kav) | recipes | positive | Find the loudest sample in a chunk of 16-bit audio. |
| [recipes-sensor-packet-stats](recipes-sensor-packet-stats.kav) | recipes | positive | Read a sensor packet of 16-bit readings as numbers and report their range and mean. |
| [recipes-check-chunk-lengths](recipes-check-chunk-lengths.kav) | recipes | positive | Add up the 32-bit numbers in each chunk of a file, and report a chunk whose length is no whole number of them. |
| n/a | stages | | The spec gives it no check while compiling: the same values give the same result at every stage |
