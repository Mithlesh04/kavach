# ptr.write

`p.write(i, v)` sets the `i`th value `p` points at to `v`; `p[i] = v` and `*p = v` are C's forms of it. It is allowed only inside `unsafe { … }`, in a package with `unsafe = true`, and runs in native code, so every case here is `Only: native`. Spec [6.4](../../../../docs/spec/06-memory.md#64-level-4-unsafe).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-set-one-value](basic-set-one-value.kav) | basic | positive | one value set, the others zero |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 3 rows | `p.write(i, v)`, `p[i] = v`, `*(p + i) = v` |
| n/a | layout | | made by the tool from other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | a literal, an expression, a converted call, a read |
| [types.cases.toml](../read/types.cases.toml) | types | positive, 11 rows | every number type and `Bool`, written then read |
| n/a | nest | | it gives nothing |
| n/a | chain | | it gives nothing |
| [places-in-a-loop](../../syntax/unsafe/places-in-a-loop.kav) | places | positive | in a loop, its own memory each round |
| [mix-loops-matches-and-functions.cases.toml](mix-loops-matches-and-functions.cases.toml) | mix | positive, 7 rows | a list with its indexes, a value from an `if` or a `match` on a union, `*p += 1`, a named argument's default, a record copied `with` a change, a `while` loop |
| [edges-written-twice](edges-written-twice.kav) | edges | positive | the second write wins |
| [misuse-value-of-another-type](misuse-value-of-another-type.kav) | misuse | negative | text into a `Ptr<Int32>` |
| [misuse-write-outside-unsafe](../../syntax/unsafe/misuse-write-outside-unsafe.kav) | misuse | negative | outside `unsafe` |
| n/a | fails | | an index or count past the memory `alloc` gave is undefined behaviour, which no case may check (6.4) |
| [recipes-running-totals-in-a-buffer](../../syntax/unsafe/recipes-running-totals-in-a-buffer.kav) | recipes | positive | running totals in a C buffer |
| [recipes-sort-with-c-qsort](recipes-sort-with-c-qsort.kav) | recipes | positive | numbers written for C's qsort |
| [recipes-pixels-copied-by-memcpy](recipes-pixels-copied-by-memcpy.kav) | recipes | positive | records written, copied by C |
| n/a | stages | | nothing in it is known while compiling; under `kavach run` the interpreter stops at the first pointer operation, as [read-volatile](../read-volatile/README.md)'s stages case shows, and `kavach test` runs raw memory in native code |
