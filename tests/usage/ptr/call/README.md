# ptr.call

`p.call(a, b)` calls the C function at a `Ptr<fn(A, B) -> R>`, as a C function declared with those types is called. Nothing checks that the function there has those types. It is allowed only inside `unsafe { … }`, in a package with `unsafe = true`, and runs in native code, so every case here is `Only: native`. Spec [10.7](../../../../docs/spec/10-modules-and-packages/07-interop.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-call-through-an-address](basic-call-through-an-address.kav) | basic | positive | C's `llabs` through its address |
| n/a | forms | | one way to write it: `p.call(…)`; a function declared in `extern c` is called by name, in [syntax/extern-c](../../syntax/extern-c/README.md) |
| n/a | layout | | made by the tool from other cases |
| [types.cases.toml](types.cases.toml) | inputs | positive, 3 rows | a number, two floats, text |
| [types.cases.toml](types.cases.toml) | types | positive, 3 rows | `Int32`, `Float` and `String` parameters |
| n/a | nest | | its result is used inside `print` by every case |
| n/a | chain | | its result is a C type's value; the recipes case feeds one call into the next |
| n/a | places | | it goes only inside `unsafe`; where an `unsafe` block may go (a safe function, a loop) is in [syntax/unsafe](../../syntax/unsafe/README.md) |
| [recipes-a-table-of-c-functions](recipes-a-table-of-c-functions.kav) | mix | positive | pointers kept in a list and called in a `for` |
| [mix-loops-lambdas-and-records.cases.toml](mix-loops-lambdas-and-records.cases.toml) | mix | positive, 4 rows | an `if` in a `for` loop, a lambda in a `map`, a record's field, a template |
| n/a | edges | | a C function's own edges are C's; what Kavach adds is the types, in the types table |
| [misuse-argument-of-another-type](misuse-argument-of-another-type.kav) | misuse | negative | text for an `Int` |
| [conformance: 10-modules/c-pointer-calls-need-unsafe/src/main.kav](../../../conformance/10-modules/c-pointer-calls-need-unsafe/src/main.kav) | misuse | conformance | outside `unsafe` |
| [conformance: 10-modules/c-function-pointers-take-c-types/src/main.kav](../../../conformance/10-modules/c-function-pointers-take-c-types/src/main.kav) | misuse | conformance | a parameter that isn't a C type |
| n/a | fails | | a pointer to a function of other types is undefined behaviour, which no case may check (10.7) |
| [recipes-a-table-of-c-functions](recipes-a-table-of-c-functions.kav) | recipes | positive | C functions called in turn |
| [recipes-c-functions-picked-by-name](recipes-c-functions-picked-by-name.kav) | recipes | positive | C functions looked up by name |
| [recipes-read-numbers-through-atoi](recipes-read-numbers-through-atoi.kav) | recipes | positive | a CSV row read with atoi through a pointer |
| n/a | stages | | nothing in it is known while compiling; under `kavach run` the interpreter stops at the first pointer operation, as [read-volatile](../read-volatile/README.md)'s stages case shows, and `kavach test` runs raw memory in native code |
