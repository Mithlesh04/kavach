# bytes.of

`Bytes.of<T>(n: T, big_endian: Bool = false) -> Bytes`: the bytes of one number. Spec [2.13](../../../../docs/spec/02-types/13-bytes.md).

Conformance: [bytes-of-gives-a-numbers-bytes](../../../conformance/02-types/bytes-of-gives-a-numbers-bytes.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-uint32](basic-uint32.kav) | basic | positive | Bytes.of gives the bytes of one number, little-endian. |
| n/a | forms | | One form; `big_endian:` by name is in inputs-parameter |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-parameter](inputs-parameter.kav) | inputs | positive | Bytes.of takes its number from a parameter and big_endian from a variable. |
| n/a | types | | Each number type `T` is covered by the edges rows and the conformance test linked above |
| [nest-in-a-join](nest-in-a-join.kav) | nest | positive | Bytes.of is joined with + to the bytes of a text. |
| [chain-then-to-list](chain-then-to-list.kav) | chain | positive | to_list works on what Bytes.of gives. |
| n/a | places | | A method call works the same wherever it is written; the inputs and recipes cases put it in functions and loops |
| [mix-with-records-and-unions.cases.toml](mix-with-records-and-unions.cases.toml) | mix | positive, 6 rows | Bytes.of joined in a loop, in a record method, in the arms of a match on a union, in a template, in a dict keyed by text, and behind a named argument |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | one row per case; each row says what it shows |
| [misuse-text-value](misuse-text-value.kav) | misuse | negative | Bytes.of takes a number; text becomes bytes with bytes(). |
| n/a | fails | | It never fails: the number's type is checked while compiling |
| [recipes-build-a-header](recipes-build-a-header.kav) | recipes | positive | Build a file header: a magic text, a version and a size, big-endian. |
| [recipes-tag-length-value](recipes-tag-length-value.kav) | recipes | positive | Encode fields as tag, length and value, the layout many binary protocols use. |
| [recipes-sensor-message](recipes-sensor-message.kav) | recipes | positive | Build a sensor's message from a time, a temperature and a station number, each in its own binary type. |
| n/a | stages | | The spec gives it no check while compiling: the same values give the same result at every stage |
