# ptr.read_volatile

`p.read_volatile() -> T` gives the value at `p`, read from memory each time it runs, in program order with the other volatile reads and writes. A record is read field by field. It is allowed only inside `unsafe { … }` and runs in native code, so every case here is `Only: native`, but the stages case where the interpreter stops at the pointer (6.4). Spec [6.5](../../../../docs/spec/06-memory.md#65-hardware-registers-volatile-memory).

The cases read memory from `alloc`, never a real device's address: that would change the host.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-read-a-status-word](basic-read-a-status-word.kav) | basic | positive | read a `UInt32` |
| [inputs-pointer-made-from-an-address](inputs-pointer-made-from-an-address.kav) | inputs | positive | a pointer from `Ptr.at` |
| [nest-in-a-bit-test](nest-in-a-bit-test.kav) | nest | positive | masked and compared in one condition |
| [chain-field-of-a-record](chain-field-of-a-record.kav) | chain | positive | a field of a record read field by field |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | zeroed memory, `Bool`, the largest `UInt64`, the smallest `Int8` |
| [misuse-given-an-index](misuse-given-an-index.kav) | misuse | negative | an index, which it doesn't take |
| [conformance: read-volatile-needs-unsafe](../../../conformance/06-memory/read-volatile-needs-unsafe.kav) | misuse | conformance | outside `unsafe` |
| [recipes-decode-a-status-register](recipes-decode-a-status-register.kav) | recipes | positive | a status register's bits as a word |
| [recipes-wait-for-a-ready-bit](recipes-wait-for-a-ready-bit.kav) | recipes | positive | a status register polled until ready |
| [recipes-steps-of-a-counter-register](recipes-steps-of-a-counter-register.kav) | recipes | positive | a counter sampled and its steps worked out |
| [stages-a-test-block-runs-in-native-code](stages-a-test-block-runs-in-native-code.kav) | stages | positive; passes under test | a test block reads memory of its own, and `kavach test` runs it in native code |
| [stages-the-interpreter-stops-at-the-pointer](stages-the-interpreter-stops-at-the-pointer.kav) | stages | failure | Under kavach run the interpreter stops at the first pointer operation as a panic does, exit code 101, and names kavach run --native |
| n/a | fails | | a misaligned address is undefined behaviour, which no case may check |
| n/a | layout | | made by the tool from other cases |
| n/a | forms | | one way to write it: a method call |
| [edges.cases.toml](edges.cases.toml) | types | positive, 5 rows | `UInt32`, `Bool`, `UInt64` and `Int8` registers |
| n/a | places | | it goes only inside `unsafe`; where an `unsafe` block may go (a safe function, a loop) is in [syntax/unsafe](../../syntax/unsafe/README.md), and the recipes case calls it from a safe function |
| [mix-matches-lambdas-and-optionals.cases.toml](mix-matches-lambdas-and-optionals.cases.toml) | mix | positive, 4 rows | a `match` on bits in a loop, a lambda in a `sum`, an optional from a function, a record in a template |
