# ptr.write_volatile

`p.write_volatile(v)` stores `v` at `p` each time it runs, in program order with the other volatile reads and writes; the compiler never drops or merges one. A record is written field by field. It is allowed only inside `unsafe { … }` and runs in native code, so every case here is `Only: native`. Spec [6.5](../../../../docs/spec/06-memory.md#65-hardware-registers-volatile-memory).

The cases write memory from `alloc`, never a real device's address: that would change the host. That each write happens once can't be seen from a program's output, so no case checks it.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-send-a-byte](basic-send-a-byte.kav) | basic | positive | store a `UInt32` |
| [inputs-value-from-an-expression](inputs-value-from-an-expression.kav) | inputs | positive | a value worked out from the register |
| [edges-record-field-by-field](edges-record-field-by-field.kav) | edges | positive | a record written field by field |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | zero, the largest `UInt8` and `UInt64`, the smallest `Int`, `Bool` |
| [misuse-value-of-another-type](misuse-value-of-another-type.kav) | misuse | negative | text into a `UInt32` register |
| [conformance: write-volatile-needs-unsafe](../../../conformance/06-memory/write-volatile-needs-unsafe.kav) | misuse | conformance | outside `unsafe` |
| [recipes-blink-a-light-register](recipes-blink-a-light-register.kav) | recipes | positive | a light switched by a safe function |
| [recipes-dim-three-light-channels](recipes-dim-three-light-channels.kav) | recipes | positive | a brightness written to each PWM register |
| [recipes-turn-pins-on-and-off](recipes-turn-pins-on-and-off.kav) | recipes | positive | bits set and cleared by read, change, write |
| [stages-a-test-block-runs-in-native-code](stages-a-test-block-runs-in-native-code.kav) | stages | positive; passes under test | a test block gives the send function memory of its own, and `kavach test` runs it in native code |
| n/a | nest, chain | | it gives nothing, so it can't be nested or chained |
| n/a | fails | | a misaligned address is undefined behaviour, which no case may check |
| n/a | layout | | made by the tool from other cases |
| n/a | forms | | one way to write it: a method call |
| [edges.cases.toml](edges.cases.toml) | types | positive, 5 rows | `UInt8`, `UInt64`, `Int` and `Bool` registers |
| n/a | places | | it goes only inside `unsafe`; where an `unsafe` block may go (a safe function, a loop) is in [syntax/unsafe](../../syntax/unsafe/README.md), and the recipes case calls it from a safe function |
| [mix-loops-unions-and-errors.cases.toml](mix-loops-unions-and-errors.cases.toml) | mix | positive, 4 rows | each byte of a text in a `for` loop, a `match` on a union, a named argument's default, a function that can fail |
