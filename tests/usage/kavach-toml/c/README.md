# kavach-toml/c

`[c]`: a package's C and C++ files (`sources`), their `-D` values (`defines`), include folders (`includes`), one file's flags (`flags`), prebuilt libraries for each system (`libraries`) and the C++ runtime (`cpp`), compiled and linked into the program ([10.7](../../../../docs/spec/10-modules-and-packages/07-interop.md#c-files-in-a-package)). The interpreter stops at the first C call, so the positive cases are native only. A prebuilt library is a binary file, which a `File:` can't hold, so `libraries` has no case that links one.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-sources](basic-sources.kav) | basic | positive | a C file and two defines |
| [misuse-sources-need-unsafe](misuse-sources-need-unsafe.kav) | misuse | negative | `sources` without `unsafe = true` |
| [misuse-unknown-key.cases.toml](misuse-unknown-key.cases.toml) | misuse | negative, 4 rows | keys `[c]` doesn't have: `source`, `include`, `library`, `define` |
| [basic-includes](basic-includes.kav) | basic | positive | `includes`: `#include <calc/answer.h>` found in `include/calc/` |
| [basic-flags](basic-flags.kav) | basic | positive | `flags` gives one file a `-D` |
| [misuse-flags-key-not-a-source.cases.toml](misuse-flags-key-not-a-source.cases.toml) | misuse | negative, 3 rows | a `flags` key that isn't a file of `sources` as written there |
| [inputs-cpp-sources.cases.toml](inputs-cpp-sources.cases.toml) | inputs | positive, 2 rows | a `.cpp` and a `.cc` file compiled as C++, its `extern "C"` function called |
| [basic-cpp](basic-cpp.kav) | basic | positive | `cpp = true` with C files only |
| [misuse-libraries-need-unsafe](misuse-libraries-need-unsafe.kav) | misuse | negative | `libraries` without `unsafe = true` |
| [stages-libraries-checked-without-the-file](stages-libraries-checked-without-the-file.kav) | stages | positive | `kavach check` needs no library |
| [fails-libraries-no-entry-for-this-system](fails-libraries-no-entry-for-this-system.kav) | fails | failure | `kavach build` stops when `libraries` lacks this system, exit code 1 |
| [mix-defines-includes-flags](mix-defines-includes-flags.kav) | mix | positive | `defines`, `includes` and one file's `flags` together |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 5 rows | under a header, as dotted keys, an inline table, literal strings, lists over lines |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 8 rows | `NAME` and `NAME=value` defines, none or several, one or two sources, in other folders |
| [places-dependency-c-sources](places-dependency-c-sources.kav) | places | positive | `[c]` in a dependency's own `kavach.toml`, allowed by its entry |
| [mix-c-files-not-counted-by-limits](mix-c-files-not-counted-by-limits.kav) | mix | positive | `[limits]` doesn't count a C file |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | an empty `[c]`, empty lists, defines with no sources |
| [edges-path-with-a-space](edges-path-with-a-space.kav) | edges | positive | a source path with a space |
| [recipes-tax-in-c](recipes-tax-in-c.kav) | recipes | positive | a C tax routine whose rate is a define |
| [recipes-a-discount-rule-in-a-header](recipes-a-discount-rule-in-a-header.kav) | recipes | positive | a rate from a header in `includes` |
| [recipes-rounding-flags-for-one-file](recipes-rounding-flags-for-one-file.kav) | recipes | positive | a flag for one of two C files |
| n/a | types | | `sources`, `defines` and `includes` take a list of text, `flags` and `libraries` a table, `cpp` a boolean (10.11); another type isn't covered (group README) |
| n/a | nest | | `[c]` has no sub-section (10.11) |
| n/a | chain | | a setting gives no value that feeds a next call |
| n/a | fails | | what a C function does wrong is C's, which the spec doesn't describe; the interpreter stopping at a C call is [stages-c-call-panics-in-the-interpreter](stages-c-call-panics-in-the-interpreter.kav) |
| n/a | layout | | TOML's own layout (spaces, comments, blank lines) is read by the TOML reader; the tool's layout variants rewrite Kavach code only |
| [stages-no-c-call-runs-in-the-interpreter](stages-no-c-call-runs-in-the-interpreter.kav) | stages | positive | no C call made: run and build print the same |
| [stages-c-call-panics-in-the-interpreter](stages-c-call-panics-in-the-interpreter.kav) | stages | failure | the interpreter stops at the first C call with a panic, exit code 101, naming `kavach run --native` |
