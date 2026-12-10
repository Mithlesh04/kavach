# ptr.bytes

`p.bytes(n)` copies the `n` bytes a `Ptr<UInt8>` points at into a `Bytes` value; `.text()` on them gives `none` for bytes that aren't UTF-8, where `p.text()` panics. It is allowed only inside `unsafe { … }`, in a package with `unsafe = true`, and runs in native code, so every case here is `Only: native`. Spec [6.4](../../../../docs/spec/06-memory.md#64-level-4-unsafe).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-copy-two-bytes](basic-copy-two-bytes.kav) | basic | positive | two bytes copied |
| n/a | forms | | one way to write it: a method call |
| n/a | layout | | made by the tool from other cases |
| n/a | inputs | | it takes one count; the edges table gives 0, 1, 3 and 4 |
| n/a | types | | only a `Ptr<UInt8>` has it (6.4) |
| n/a | nest | | it gives `Bytes`; the recipes case compares them inside `print` |
| [chain-then-text](chain-then-text.kav) | chain | positive | `.text()` on the copy |
| n/a | places | | it goes only inside `unsafe`; where an `unsafe` block may go (a safe function, a loop) is in [syntax/unsafe](../../syntax/unsafe/README.md) |
| [mix-optionals-loops-and-templates.cases.toml](mix-optionals-loops-and-templates.cases.toml) | mix | positive, 5 rows | `if let` on bytes that aren't UTF-8, a `for` loop with `if`, `index_of` in a template, `get` with `??`, two copies joined |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | a count of 0, zeros kept, fresh memory, not UTF-8 |
| [misuse-no-count](misuse-no-count.kav) | misuse | negative | no count |
| n/a | fails | | an index or count past the memory `alloc` gave is undefined behaviour, which no case may check (6.4) |
| [recipes-check-a-header](recipes-check-a-header.kav) | recipes | positive | a PNG signature compared |
| [recipes-checksum-of-a-c-buffer](recipes-checksum-of-a-c-buffer.kav) | recipes | positive | a buffer C filled, copied and added up |
| [recipes-a-name-that-may-not-be-utf8](recipes-a-name-that-may-not-be-utf8.kav) | recipes | positive | bytes that aren't UTF-8 read without a panic |
| n/a | stages | | nothing in it is known while compiling; under `kavach run` the interpreter stops at the first pointer operation, as [read-volatile](../read-volatile/README.md)'s stages case shows, and `kavach test` runs raw memory in native code |
