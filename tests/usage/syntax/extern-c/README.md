# extern c

`extern c "library" { fn name(…) -> T }` declares functions of a C library by their C names, with C's types written as Kavach types. A call is `unsafe`: it goes inside `unsafe { … }`, so the package needs `unsafe = true`. C functions run in native code only, so every case here is `Only: native`, except the one that shows the interpreter stopping at the first call. Spec [10.7](../../../../docs/spec/10-modules-and-packages/07-interop.md#c-phase-2).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-call-a-c-function](basic-call-a-c-function.kav) | basic | positive | `llabs` from the C library |
| [forms-text-parameter](forms-text-parameter.kav) | forms | positive | a `String` parameter, behind a safe function |
| [forms-math-library](forms-math-library.kav) | forms | positive | `sqrt` from `"m"` |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 8 rows | a literal, a const, a let, an expression, a call, a module constant, a field, a named argument |
| [types.cases.toml](types.cases.toml) | types | positive, 8 rows | `Int`, `Int32`, `Float`, `String` to `UInt64`, `Bytes`, `Ptr<UInt8>`, a record by value |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 7 rows | in a C call's argument, arithmetic, a template, an if, a safe function, a for loop, a match arm |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 4 rows | `min` on the result; a conversion; `text()` then `??` or `?.upper()` |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | called inside a lambda |
| [mix-fill-a-buffer-with-memset](mix-fill-a-buffer-with-memset.kav) | mix | positive | C writes into memory from `alloc` |
| [edges-null-pointer-result](edges-null-pointer-result.kav) | edges | positive | a null pointer from C reads as `none` |
| [misuse-call-outside-unsafe](misuse-call-outside-unsafe.kav) | misuse | negative | a call outside `unsafe` |
| [../../kavach-toml/c/misuse-sources-need-unsafe](../../kavach-toml/c/misuse-sources-need-unsafe.kav) | misuse | negative | a package's C files without `unsafe = true` |
| [../../kavach-toml/c/basic-sources](../../kavach-toml/c/basic-sources.kav) | places | positive | a block naming the package's own C files |
| [fails-interpreter-stops-at-the-first-call](fails-interpreter-stops-at-the-first-call.kav) | fails | failure | `kavach run` panics at the first C call, exit code 101 |
| [fails-zero-character-in-text](fails-zero-character-in-text.kav) | fails | failure | a `String` holding a zero character, given to C |
| [recipes-sort-with-qsort](recipes-sort-with-qsort.kav) | recipes | positive | `qsort` with a Kavach callback |
| [stages-an-example-calls-c-in-native-code](stages-an-example-calls-c-in-native-code.kav) | stages | positive; passes under test | no generated values for a C call; `kavach test` runs the example in native code |
| n/a | layout | | made by the tool from other cases |

Not written: `extern c library Name { … }` (a library loaded while running) needs a library file at a known path on each system; C unions, records by value and functions with `...`.
