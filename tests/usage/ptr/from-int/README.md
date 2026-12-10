# ptr.from_int

`Ptr.from_int(n)` is the pointer to the address `n`, for values C defines as numbers cast to pointers; its type comes from where it goes. It is allowed only inside `unsafe { … }`, in a package with `unsafe = true`, and runs in native code, so every case here is `Only: native`. Spec [6.4](../../../../docs/spec/06-memory.md#64-level-4-unsafe).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-same-memory-by-its-address](basic-same-memory-by-its-address.kav) | basic | positive | a pointer made from another's address |
| n/a | forms | | one way to write it; `Ptr.at(address)` of 6.5 is for a device's registers: [at](../at/README.md) |
| n/a | layout | | made by the tool from other cases |
| [basic-call-through-an-address](../call/basic-call-through-an-address.kav) | inputs | positive | the address of a C symbol |
| [types.cases.toml](../call/types.cases.toml) | types | positive, 3 rows | pointers to C functions of three types |
| n/a | nest | | it is a pointer, used inside other calls by the call and recipes cases |
| n/a | chain | | it gives a `Ptr<T>`, whose methods are the items of this group |
| n/a | places | | it goes only inside `unsafe`; where an `unsafe` block may go (a safe function, a loop) is in [syntax/unsafe](../../syntax/unsafe/README.md) |
| [mix-addresses-kept-and-checked.cases.toml](mix-addresses-kept-and-checked.cases.toml) | mix | positive, 4 rows | the null pointer told by an `if` or a `match`, addresses kept in a list or a record's field |
| [edges-null-pointer](../address/edges-null-pointer.kav) | edges | positive | the null pointer, address 0 |
| [mix-text-from-c-memory](../../syntax/unsafe/mix-text-from-c-memory.kav) | edges | positive | `text()` of the null pointer is `none` |
| [misuse-address-as-text](misuse-address-as-text.kav) | misuse | negative | an address as text |
| n/a | fails | | it only makes a pointer; reading an address nothing owns is undefined behaviour, which no case may check |
| [recipes-a-table-of-c-functions](../call/recipes-a-table-of-c-functions.kav) | recipes | positive | a table of C functions |
| [recipes-special-addresses-a-c-library-uses](recipes-special-addresses-a-c-library-uses.kav) | recipes | positive | special addresses told apart |
| [recipes-addresses-kept-as-numbers](recipes-addresses-kept-as-numbers.kav) | recipes | positive | addresses kept as numbers, read again |
| n/a | stages | | nothing in it is known while compiling; under `kavach run` the interpreter stops at the first pointer operation, as [read-volatile](../read-volatile/README.md)'s stages case shows, and `kavach test` runs raw memory in native code |
