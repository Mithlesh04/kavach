# ptr.text

`p.text()` copies the text at `p`, up to the first zero, as C keeps text: UTF-8 for a `Ptr<UInt8>`, UTF-16 for a `Ptr<UInt16>`. It gives `none` for a null pointer, and bytes that aren't UTF-8 panic. It is allowed only inside `unsafe { … }`, in a package with `unsafe = true`, and runs in native code, so every case here is `Only: native`. Spec [6.4](../../../../docs/spec/06-memory.md#64-level-4-unsafe), [10.7](../../../../docs/spec/10-modules-and-packages/07-interop.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-text-up-to-the-zero](basic-text-up-to-the-zero.kav) | basic | positive | four letters, then a zero |
| n/a | forms | | one way to write it: a method call |
| n/a | layout | | made by the tool from other cases |
| n/a | inputs | | it takes no argument |
| [edges.cases.toml](edges.cases.toml) | types | positive, rows `utf16`, `utf16-devanagari` | a `Ptr<UInt16>` reads UTF-16 |
| n/a | nest | | it gives a `String?`; the chain case reads it through `?.` |
| [chain-then-upper](chain-then-upper.kav) | chain | positive | `?.upper()` on what it gives |
| n/a | places | | it goes only inside `unsafe`; where an `unsafe` block may go (a safe function, a loop) is in [syntax/unsafe](../../syntax/unsafe/README.md) |
| [mix-text-from-c-memory](../../syntax/unsafe/mix-text-from-c-memory.kav) | mix | positive | `none` for a null pointer |
| [mix-optionals-matches-and-lists.cases.toml](mix-optionals-matches-and-lists.cases.toml) | mix | positive, 6 rows | `if let`, a `match` on the text, a template, UTF-16 from a list, texts collected in a list, `?.` to a length |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | empty, a zero in the middle, Devanagari in UTF-8 and UTF-16 |
| [misuse-given-a-count](misuse-given-a-count.kav) | misuse | negative | a count, which `bytes` takes |
| [fails-bytes-not-utf8](fails-bytes-not-utf8.kav) | fails | failure | bytes that aren't UTF-8 panic |
| [edges-null-pointer-result](../../syntax/extern-c/edges-null-pointer-result.kav) | recipes | positive | a setting read with C's `getenv` |
| [recipes-names-in-fixed-slots](recipes-names-in-fixed-slots.kav) | recipes | positive | names read from fixed slots |
| [recipes-text-cut-to-a-c-field](recipes-text-cut-to-a-c-field.kav) | recipes | positive | text cut to fit a C field |
| n/a | stages | | nothing in it is known while compiling; under `kavach run` the interpreter stops at the first pointer operation, as [read-volatile](../read-volatile/README.md)'s stages case shows, and `kavach test` runs raw memory in native code |
