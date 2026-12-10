# bytes.read

`b.read<T>(at: Int, big_endian: Bool = false) -> T?`: the number whose bytes start at `at`, or `none` when they don't all fit. Spec [2.13](../../../../docs/spec/02-types/13-bytes.md).

Conformance: [bytes-read-numbers-at-a-place](../../../conformance/02-types/bytes-read-numbers-at-a-place.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-uint16](basic-uint16.kav) | basic | positive | read gives the number whose bytes start at a place, little-endian. |
| n/a | forms | | One form; `big_endian:` by name is in inputs-variable-and-named |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-variable-and-named](inputs-variable-and-named.kav) | inputs | positive | read takes its place from a variable and big_endian by name. |
| n/a | types | | Each number type `T` is covered by the edges rows and the conformance test linked above |
| [nest-in-arithmetic](nest-in-arithmetic.kav) | nest | positive | Two numbers read from a header are multiplied. |
| [chain-after-of](chain-after-of.kav) | chain | positive | read gives back the number Bytes.of wrote. |
| n/a | places | | A method call works the same wherever it is written; the inputs and recipes cases put it in functions and loops |
| [mix-with-loops-and-matches.cases.toml](mix-with-loops-and-matches.cases.toml) | mix | positive, 6 rows | read at places from a dict keyed by text, in a while loop until none, in a match with a guard, in a record method, with a module constant, and in lambdas |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | one row per case; each row says what it shows |
| [misuse-arithmetic-on-optional](misuse-arithmetic-on-optional.kav) | misuse | negative | read gives a number?, so it needs a default before arithmetic. |
| n/a | fails | | It never fails: bytes that don't all fit give `none` |
| [recipes-png-image-size](recipes-png-image-size.kav) | recipes | positive | Read an image's width and height from a PNG IHDR chunk, big-endian. |
| [recipes-wav-format](recipes-wav-format.kav) | recipes | positive | Read the channel count, sample rate and sample size from a WAV file's header. |
| [recipes-fixed-size-records](recipes-fixed-size-records.kav) | recipes | positive | Read 6-byte records, a big-endian sensor id and value each, until no whole record is left. |
| n/a | stages | | The spec gives it no check while compiling: the same values give the same result at every stage |
