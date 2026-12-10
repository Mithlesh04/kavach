# bytes.write

`b.write<T>(at: Int, n: T, big_endian: Bool = false)`: writes the bytes of `n` over `b`'s from `at` on, in place; panics when they don't all fit. Spec [2.13](../../../../docs/spec/02-types/13-bytes.md).

Conformance: [bytes-write-numbers-in-place](../../../conformance/02-types/bytes-write-numbers-in-place.kav), [bytes-write-needs-a-let](../../../conformance/02-types/bytes-write-needs-a-let.kav), [bytes-write-out-of-range-panics](../../../conformance/02-types/bytes-write-out-of-range-panics.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-uint16](basic-uint16.kav) | basic | positive | write puts a number's bytes over a let's bytes from a place on. |
| n/a | forms | | One form; `big_endian:` by name is in inputs-variables |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-variables](inputs-variables.kav) | inputs | positive | write takes its place and value from variables, big-endian by name. |
| n/a | types | | Each number type `T` is covered by the edges rows and the conformance test linked above |
| n/a | nest | | It gives nothing, so it can't be used inside an expression |
| n/a | chain | | It gives nothing, so nothing can follow it |
| n/a | places | | A method call works the same wherever it is written; the inputs and recipes cases put it in functions and loops |
| [mix-with-loops-and-unions.cases.toml](mix-with-loops-and-unions.cases.toml) | mix | positive, 5 rows | write filling in a length and a checksum, at places from a dict keyed by text, chosen by a match on a union, and in a function with a require |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | one row per case; each row says what it shows |
| [misuse-text-value](misuse-text-value.kav) | misuse | negative | write's value is a number of the type it names, not text. |
| [fails-past-the-end](fails-past-the-end.kav) | fails | failure | A write whose bytes don't all fit panics: it never makes the Bytes longer. |
| [recipes-length-prefix](recipes-length-prefix.kav) | recipes | positive | Build a message whose first two bytes give the length of its body. |
| [recipes-fill-in-a-checksum](recipes-fill-in-a-checksum.kav) | recipes | positive | Leave room for a 16-bit checksum at a packet's end, then write it in once the body is known. |
| [recipes-bump-a-stored-counter](recipes-bump-a-stored-counter.kav) | recipes | positive | Bump a visit counter kept inside a small binary record, reading it and writing it back in place. |
| n/a | stages | | The spec gives it no check while compiling: the same values give the same result at every stage |
