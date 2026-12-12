# unsafe

`unsafe { … }` turns off safety checks for a block, to work with raw memory: `Ptr<T>`, `alloc`, `free`, `read`, `write`, C's pointer syntax (`*p`, `p[i]`, `p + n`), `offset`, `cast`, `text` and calls to C. The block is an expression. A package needs `unsafe = true` in `kavach.toml` to use it. Pointers run in native code only, so every case here is `Only: native`. Spec [6.4](../../../../docs/spec/06-memory.md#64-level-4-unsafe).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-record-through-a-pointer](basic-record-through-a-pointer.kav) | basic | positive | alloc, write, read and free a C-style record |
| [forms-c-pointer-syntax](forms-c-pointer-syntax.kav) | forms | positive | `*p`, `p[i]` and `p + n` |
| [forms-block-gives-a-value](forms-block-gives-a-value.kav) | forms | positive | the block's last line is its value |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 6 rows | the index as a literal, a `const`, a `let`, an expression, a call, a value read from the same memory |
| [types.cases.toml](types.cases.toml) | types | positive, 11 rows | a `Ptr` of every number type and `Bool`: zero from `alloc`, then the value written |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 6 rows | in an `if` branch, as a `match` arm, in a lambda; a pointer to pointers, a record holding records, a loop inside |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 5 rows | the block's value then `abs`, `cast` there and back, `p + 1` then `read`, `bytes` then `text` or `len` |
| [places-in-a-safe-function](places-in-a-safe-function.kav) | places | positive | wrapped in a safe function |
| [places-in-a-loop](places-in-a-loop.kav) | places | positive | its own memory each round |
| [mix-text-from-c-memory](mix-text-from-c-memory.kav) | mix | positive | `p.text()`, and `none` for a null pointer |
| [edges-offset-counts-bytes](edges-offset-counts-bytes.kav) | edges | positive | `offset` counts bytes, `+` counts values |
| [fails-record-read-breaks-its-invariant](fails-record-read-breaks-its-invariant.kav) | fails | failure | a record read through a pointer is checked |
| [misuse-write-outside-unsafe](misuse-write-outside-unsafe.kav) | misuse | negative | writing through a pointer outside the block |
| [conformance: unsafe-needs-opt-in](../../../conformance/06-memory/unsafe-needs-opt-in.kav) | misuse | conformance | a package without `unsafe = true` |
| [../../kavach-toml/package/misuse-unsafe-false](../../kavach-toml/package/misuse-unsafe-false.kav) | misuse | negative | `unsafe = false` written out |
| [recipes-running-totals-in-a-buffer](recipes-running-totals-in-a-buffer.kav) | recipes | positive | running totals in a C-style buffer |
| [stages-an-example-runs-in-native-code](stages-an-example-runs-in-native-code.kav) | stages | positive; passes under test | no generated values for raw memory; `kavach test` runs the example in native code |
| n/a | layout | | made by the tool from other cases |
