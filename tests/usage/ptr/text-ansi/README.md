# ptr.text_ansi

`p.text_ansi()` copies the text at a `Ptr<UInt8>` in the system's ANSI code page, as Windows' `A` functions and C library keep it; on other systems it is `p.text()`. It is allowed only inside `unsafe { … }`, in a package with `unsafe = true`, and runs in native code, so every case here is `Only: native`. Spec [6.4](../../../../docs/spec/06-memory.md#64-level-4-unsafe), [10.7](../../../../docs/spec/10-modules-and-packages/07-interop.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-ascii-reads-the-same](basic-ascii-reads-the-same.kav) | basic | positive | ASCII reads the same everywhere |
| n/a | forms | | one way to write it: a method call |
| n/a | layout | | made by the tool from other cases |
| n/a | inputs | | it takes no argument |
| n/a | types | | only a `Ptr<UInt8>` has it (6.4) |
| n/a | nest | | it gives a `String?`, used as `text`'s is; see [text](../text/README.md) |
| n/a | chain | | it gives a `String?`, chained as `text`'s is: [text/chain-then-upper](../text/chain-then-upper.kav) |
| n/a | places | | it goes only inside `unsafe`; where an `unsafe` block may go (a safe function, a loop) is in [syntax/unsafe](../../syntax/unsafe/README.md) |
| [mix-optionals-and-templates.cases.toml](mix-optionals-and-templates.cases.toml) | mix | positive, 3 rows | `if let` with the null pointer, `?.` in a safe function, a template |
| [edges-utf8-off-windows](edges-utf8-off-windows.kav) | edges | positive | off Windows, UTF-8 reads as UTF-8 |
| [misuse-given-a-count](misuse-given-a-count.kav) | misuse | negative | a count it doesn't take |
| n/a | fails | | it never panics: a byte the code page has no character for becomes a stand-in character (10.7), and which one depends on the machine's code page, which no case may depend on |
| [recipes-read-a-setting](recipes-read-a-setting.kav) | recipes | positive | an environment variable through `getenv` |
| [recipes-settings-with-defaults](recipes-settings-with-defaults.kav) | recipes | positive | settings from getenv, with defaults |
| [recipes-a-list-of-folders-in-one-setting](recipes-a-list-of-folders-in-one-setting.kav) | recipes | positive | folders split from one setting |
| n/a | stages | | nothing in it is known while compiling; under `kavach run` the interpreter stops at the first pointer operation, as [read-volatile](../read-volatile/README.md)'s stages case shows, and `kavach test` runs raw memory in native code |
