# bytes.push_varint

`b.push_varint(n: UInt64)`: adds `n` in unsigned LEB128 to the end of `b`, in place; `b` is a `let`. Spec [2.13](../../../../docs/spec/02-types/13-bytes.md).

Conformance: [bytes-push-varints](../../../conformance/02-types/bytes-push-varints.kav), [bytes-push-varint-needs-a-let](../../../conformance/02-types/bytes-push-varint-needs-a-let.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-three-hundred](basic-three-hundred.kav) | basic | positive | push_varint adds a number in unsigned LEB128 to the end of a let's bytes. |
| n/a | forms | | One form: `b.push_varint(n)` |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-from-a-list](inputs-from-a-list.kav) | inputs | positive | push_varint takes each number of a list in a loop, after a header already there. |
| n/a | types | | It takes a `UInt64` only, as misuse-text-number shows |
| n/a | nest | | It gives nothing, so it can't be used inside an expression |
| n/a | chain | | It gives nothing, so nothing can follow it |
| [places-in-a-function](places-in-a-function.kav) | places | positive | push_varint runs inside a function that builds a message and gives it back. |
| [mix-with-words-and-loops.cases.toml](mix-with-words-and-loops.cases.toml) | mix | positive, 5 rows | push_varint before each word, in loops over a list and a dict keyed by text, read back in a while loop, and in a lambda |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | push_varint of numbers at the edges of one, two and ten bytes. |
| [misuse-text-number](misuse-text-number.kav) | misuse | negative | push_varint takes a UInt64, not text. |
| n/a | fails | | It never fails: every `UInt64` has an unsigned LEB128 form |
| [recipes-length-prefixed-words](recipes-length-prefixed-words.kav) | recipes | positive | Pack words as a varint length followed by the word's bytes, as Protocol Buffers does. |
| [recipes-protobuf-message](recipes-protobuf-message.kav) | recipes | positive | Write a small Protocol Buffers message by hand: a number, a text and a flag, each after its field key. |
| [recipes-compress-sorted-ids](recipes-compress-sorted-ids.kav) | recipes | positive | Store a set of ids in few bytes: sort them, then write the gaps between them as varints. |
| n/a | stages | | The spec gives it no check while compiling: the same values give the same result at every stage |
