# bytes.plus

`a + b` gives a new `Bytes`: the bytes of `a`, then the bytes of `b`. Both sides are `Bytes`, of any length their types fix, and the result is a plain `Bytes`. `a += b` on a `let` is `a = a + b`. Spec [2.13](../../../../docs/spec/02-types/13-bytes.md), [1.8](../../../../docs/spec/01-basics/08-operators.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-join-two](basic-join-two.kav) | basic | positive | `"hi".bytes() + "!".bytes()` |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 4 rows | `+=` on a `let`, three in a row, two numbers' bytes, a number then text |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | two `const`s, a call's result, two slices, a `let` grown in a loop, a parameter |
| [types.cases.toml](types.cases.toml) | types | positive, 4 rows | plain and fixed lengths on either side give a plain `Bytes` |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 5 rows | in a comparison, a template, a list literal, an `if`, a tuple |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 5 rows | then `len`, `text`, `to_list`, `index_of`, an index |
| [places.cases.toml](places.cases.toml) | places | positive, 5 rows | a function, a lambda, a `for` loop, a `match` arm, a spawned task |
| [mix-frames-of-records](mix-frames-of-records.kav) | mix | positive | records written as frames in a `for` loop, kinds from a `match` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | empty and empty, empty on the left, bytes 0 and 255, two halves of one character, two characters, 100 000 bytes twice |
| [misuse.cases.toml](misuse.cases.toml) | misuse | negative, 2 rows | the result kept as a fixed length, `-` |
| [recipes-length-prefixed-frame](recipes-length-prefixed-frame.kav) | recipes | positive | a two-byte big-endian length, then the body |
| [recipes-http-request](recipes-http-request.kav) | recipes | positive | a request's parts joined with `+` and `+=` |
| [recipes-reassemble-chunks](recipes-reassemble-chunks.kav) | recipes | positive | chunks sorted and joined with `+`, then checked |
| n/a | layout | | made by the tool from the cases above; no line break changes `+` |
| n/a | fails | | joining two `Bytes` never fails while running (2.13); running out of memory is [5.10](../../../../docs/spec/05-errors.md#510-running-out-of-memory)'s, not this operator's |
| n/a | stages | | `+` has no rule of its own that one stage checks and another doesn't: the same result in `check`, `run` and `build` |

Also in the bytes tables: `+` and `+` with empty bytes in [ops.cases.toml](../ops.cases.toml), and `+` with a list or a number refused in [ops-refused.cases.toml](../ops-refused.cases.toml). Text joined to bytes is refused in the conformance test [bytes-join-only-with-bytes](../../../conformance/02-types/bytes-join-only-with-bytes.kav).
