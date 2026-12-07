# kavach-toml/c

`[c]`: a package's C files (`sources`) and their `-D` values (`defines`), compiled and linked into the program ([10.7](../../../../docs/spec/10-modules-and-packages/07-interop.md#c-files-in-a-package)). The interpreter stops at the first C call, so the positive case is native only.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-sources](basic-sources.kav) | basic | positive | a C file and two defines |
| [misuse-sources-need-unsafe](misuse-sources-need-unsafe.kav) | misuse | negative | `sources` without `unsafe = true` |
| [misuse-unknown-key.cases.toml](misuse-unknown-key.cases.toml) | misuse | negative, 4 rows | keys `[c]` doesn't have |
| [stages-no-c-call-runs-in-the-interpreter](stages-no-c-call-runs-in-the-interpreter.kav) | stages | positive | no C call made: run and build print the same |
| n/a | stages | | the interpreter stopping at a C call: the spec gives no exit code or message |
