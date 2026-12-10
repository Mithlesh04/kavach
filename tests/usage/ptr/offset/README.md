# ptr.offset

`p.offset(n)` is the address `n` bytes further on (back for a negative `n`), as the same `Ptr<T>`; `p + n` counts whole values of `T` instead. It is allowed only inside `unsafe { … }`, in a package with `unsafe = true`, and runs in native code, so every case here is `Only: native`. Spec [6.4](../../../../docs/spec/06-memory.md#64-level-4-unsafe).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-bytes-further-on](basic-bytes-further-on.kav) | basic | positive | five bytes on |
| n/a | forms | | one way to write it; `p + n`, which counts values, is in the edges table |
| n/a | layout | | made by the tool from other cases |
| n/a | inputs | | it takes one `Int`; the edges table gives 0, 1, 4 and -3 |
| n/a | types | | it gives the same `Ptr<T>` for every `T`; the edges table shows it on `UInt8` and `Int` |
| [nest-in-a-difference-of-offsets](../address/nest-in-a-difference-of-offsets.kav) | nest | positive | inside a difference of addresses |
| [edges-offset-counts-bytes](../../syntax/unsafe/edges-offset-counts-bytes.kav) | chain | positive | `offset(4).read(0)` |
| n/a | places | | it goes only inside `unsafe`; where an `unsafe` block may go (a safe function, a loop) is in [syntax/unsafe](../../syntax/unsafe/README.md) |
| [mix-loops-records-and-constants.cases.toml](mix-loops-records-and-constants.cases.toml) | mix | positive, 4 rows | byte steps in a `for` loop, fields described by records and a `match`, a module constant, going back |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | 0, back, bytes on a `Ptr<Int>`, and `+` beside it |
| [misuse-float-offset](misuse-float-offset.kav) | misuse | negative | a float offset |
| n/a | fails | | an index or count past the memory `alloc` gave is undefined behaviour, which no case may check (6.4) |
| [recipes-read-a-packed-record](recipes-read-a-packed-record.kav) | recipes | positive | a kind byte and a length four bytes on |
| [recipes-walk-messages-of-different-sizes](recipes-walk-messages-of-different-sizes.kav) | recipes | positive | messages of different sizes walked with offset |
| [recipes-fields-of-a-c-struct-by-offset](recipes-fields-of-a-c-struct-by-offset.kav) | recipes | positive | a struct's fields read by their offsets |
| n/a | stages | | nothing in it is known while compiling; under `kavach run` the interpreter stops at the first pointer operation, as [read-volatile](../read-volatile/README.md)'s stages case shows, and `kavach test` runs raw memory in native code |
