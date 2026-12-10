# ptr.free

`free(p)` gives the memory back with C's `free`, so C code may free what Kavach allocated and the other way round, when both use the same C library. It is allowed only inside `unsafe { … }`, in a package with `unsafe = true`, and runs in native code, so every case here is `Only: native`. Spec [6.4](../../../../docs/spec/06-memory.md#64-level-4-unsafe).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-give-the-memory-back](basic-give-the-memory-back.kav) | basic | positive | after the last read |
| n/a | forms | | one way to write it: a function call |
| n/a | layout | | made by the tool from other cases |
| n/a | inputs | | it takes one pointer: from `alloc` in most cases, from C in the recipes case |
| n/a | types | | it takes a `Ptr<T>` of any `T`; the cases free `Int`, `UInt8` and record pointers |
| n/a | nest | | it gives nothing |
| n/a | chain | | it gives nothing |
| [places-in-a-loop](../../syntax/unsafe/places-in-a-loop.kav) | places | positive | each round of a loop |
| [mix-on-every-way-out.cases.toml](mix-on-every-way-out.cases.toml) | mix | positive, 4 rows | before a block's value, a `break`, a `fail` handled by `catch`, and in a record's method |
| n/a | edges | | freeing twice, or what C didn't allocate, is undefined behaviour, which no case may check |
| [misuse-not-a-pointer](misuse-not-a-pointer.kav) | misuse | negative | an address, not a pointer |
| n/a | fails | | freeing twice is undefined behaviour, which no case may check |
| [recipes-free-what-c-allocated](recipes-free-what-c-allocated.kav) | recipes | positive | what C's `strdup` gave |
| [recipes-a-guard-frees-on-every-way-out](recipes-a-guard-frees-on-every-way-out.kav) | recipes | positive | a Drop guard frees on every way out |
| [recipes-a-list-of-c-strings](recipes-a-list-of-c-strings.kav) | recipes | positive | each string freed, then the list |
| n/a | stages | | nothing in it is known while compiling; under `kavach run` the interpreter stops at the first pointer operation, as [read-volatile](../read-volatile/README.md)'s stages case shows, and `kavach test` runs raw memory in native code |
