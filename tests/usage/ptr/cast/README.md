# ptr.cast

`p.cast<U>()` is the same address as a `Ptr<U>`, as C's `(U*)p`: the memory read as another type. `U` is a type a `Ptr` may point at. It is allowed only inside `unsafe { … }`, in a package with `unsafe = true`, and runs in native code, so every case here is `Only: native`. Spec [6.4](../../../../docs/spec/06-memory.md#64-level-4-unsafe).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-bytes-of-a-word](basic-bytes-of-a-word.kav) | basic | positive | the bytes of a `UInt32` |
| n/a | forms | | one way to write it: a method call |
| n/a | layout | | made by the tool from other cases |
| n/a | inputs | | it takes only a type |
| [types.cases.toml](types.cases.toml) | types | positive, 5 rows | signed to unsigned, whole numbers to floats |
| n/a | nest | | it gives a pointer, used inside a call by the recipes case |
| [types.cases.toml](types.cases.toml) | chain | positive, 5 rows | `.read(0)` on the cast pointer |
| n/a | places | | it goes only inside `unsafe`; where an `unsafe` block may go (a safe function, a loop) is in [syntax/unsafe](../../syntax/unsafe/README.md) |
| [mix-loops-records-and-templates.cases.toml](mix-loops-records-and-templates.cases.toml) | mix | positive, 4 rows | bytes counted in a `for` loop, two words as a record, a template, bytes as `Bool` in an `if` |
| [basic-bytes-of-a-word](basic-bytes-of-a-word.kav) | edges | positive | a wider type read one byte at a time |
| [misuse-given-an-argument](misuse-given-an-argument.kav) | misuse | negative | an offset given to it |
| n/a | fails | | an index or count past the memory `alloc` gave is undefined behaviour, which no case may check (6.4) |
| [recipes-read-a-packed-record](../offset/recipes-read-a-packed-record.kav) | recipes | positive | a `UInt32` four bytes into a message |
| [recipes-bytes-of-a-float](recipes-bytes-of-a-float.kav) | recipes | positive | a Float's bytes through a cast |
| [recipes-a-pixel-read-as-a-record](recipes-a-pixel-read-as-a-record.kav) | recipes | positive | a pixel read as a record of channels |
| n/a | stages | | nothing in it is known while compiling; under `kavach run` the interpreter stops at the first pointer operation, as [read-volatile](../read-volatile/README.md)'s stages case shows, and `kavach test` runs raw memory in native code |
