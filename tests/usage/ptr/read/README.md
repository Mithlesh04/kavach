# ptr.read

`p.read(i)` gives the `i`th value `p` points at, counted from 0; `p[i]` and `*p` are C's forms of it. A record read through a pointer is checked against its `invariant`s. It is allowed only inside `unsafe { … }`, in a package with `unsafe = true`, and runs in native code, so every case here is `Only: native`. Spec [6.4](../../../../docs/spec/06-memory.md#64-level-4-unsafe).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-read-what-was-written](basic-read-what-was-written.kav) | basic | positive | the value written at 1 |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 3 rows | `p.read(i)`, `p[i]`, `*(p + i)` |
| n/a | layout | | made by the tool from other cases |
| n/a | inputs | | it takes one `Int`; an index worked out is in the recipes loop and in [places-in-a-safe-function](../../syntax/unsafe/places-in-a-safe-function.kav) |
| [types.cases.toml](types.cases.toml) | types | positive, 11 rows | every number type and `Bool` |
| [nest-sum-of-two](nest-sum-of-two.kav) | nest | positive | two reads in one sum |
| [chain-field-of-a-record](chain-field-of-a-record.kav) | chain | positive | a record's field |
| [places-in-a-safe-function](../../syntax/unsafe/places-in-a-safe-function.kav) | places | positive | inside a safe function |
| [mix-loops-matches-and-functions.cases.toml](mix-loops-matches-and-functions.cases.toml) | mix | positive, 8 rows | a `match` with a guard, `while` with `break`, a record's method, a template, an optional result, a function that can fail, a lambda, a tuple taken apart |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | memory never written reads as zero |
| [misuse-outside-unsafe](misuse-outside-unsafe.kav) | misuse | negative | outside `unsafe` |
| [fails-record-read-breaks-its-invariant](../../syntax/unsafe/fails-record-read-breaks-its-invariant.kav) | fails | failure | a record read that breaks its `invariant` |
| [recipes-average-of-samples](recipes-average-of-samples.kav) | recipes | positive | the average of samples in a C buffer |
| [recipes-largest-in-a-ring-buffer](recipes-largest-in-a-ring-buffer.kav) | recipes | positive | the largest reading in a ring buffer |
| [recipes-bounds-of-points](recipes-bounds-of-points.kav) | recipes | positive | the box around points read from C memory |
| n/a | stages | | nothing in it is known while compiling; under `kavach run` the interpreter stops at the first pointer operation, as [read-volatile](../read-volatile/README.md)'s stages case shows, and `kavach test` runs raw memory in native code |
