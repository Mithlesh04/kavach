# ptr.at

`Ptr.at(address: Int) -> Ptr<T>` gives the pointer to `address`, such as a register's address from a chip's manual; it is the same as `Ptr.from_int`. `T` comes from where the pointer goes. It is allowed only inside `unsafe { … }` and runs in native code, so every case here is `Only: native`. Spec [6.5](../../../../docs/spec/06-memory.md#65-hardware-registers-volatile-memory).

Making a pointer reads nothing, so a case may make one to any address; it reads and writes only memory from `alloc`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-same-memory-as-an-address](basic-same-memory-as-an-address.kav) | basic | positive | the same memory as the pointer whose address it was |
| [inputs-address-from-a-hex-literal](inputs-address-from-a-hex-literal.kav) | inputs | positive | an address from a chip's manual |
| [../read-volatile/inputs-pointer-made-from-an-address](../read-volatile/inputs-pointer-made-from-an-address.kav) | inputs | positive | an address worked out from another pointer |
| [nest-in-a-loop-over-registers](nest-in-a-loop-over-registers.kav) | nest | positive | a new address each round |
| [edges-address-zero](edges-address-zero.kav) | edges | positive | the null pointer |
| [edges-same-as-from-int](edges-same-as-from-int.kav) | edges | positive | the same as `Ptr.from_int` |
| [misuse-address-as-text](misuse-address-as-text.kav) | misuse | negative | the address as text |
| [conformance: ptr-at-needs-unsafe](../../../conformance/06-memory/ptr-at-needs-unsafe.kav) | misuse | conformance | outside `unsafe` |
| [recipes-registers-at-offsets](recipes-registers-at-offsets.kav) | recipes | positive | a timer's registers at fixed offsets |
| [recipes-a-serial-port-on-fake-registers](recipes-a-serial-port-on-fake-registers.kav) | recipes | positive | a serial port's registers by address |
| [recipes-registers-from-a-table-of-offsets](recipes-registers-from-a-table-of-offsets.kav) | recipes | positive | registers named in a dict of offsets |
| n/a | chain | | its type comes from where it goes, so a chain starts from a declared pointer |
| n/a | layout | | made by the tool from other cases |
| n/a | stages | | making a pointer touches no memory, and a literal address tells the compiler nothing more than one worked out; how `kavach test` runs raw memory is in [read-volatile](../read-volatile/stages-a-test-block-runs-in-native-code.kav) |
| n/a | forms | | one way to write it; `Ptr.from_int` gives the same pointer, in [edges-same-as-from-int](edges-same-as-from-int.kav) |
| n/a | types | | its type comes from where it goes: the recipes case makes `UInt32` and `UInt8` pointers, and [../address/edges.cases.toml](../address/edges.cases.toml) one of each number type |
| n/a | places | | it goes only inside `unsafe`; where an `unsafe` block may go (a safe function, a loop) is in [syntax/unsafe](../../syntax/unsafe/README.md), and the recipes case calls it from a safe function |
| [mix-registers-in-loops-records-and-dicts.cases.toml](mix-registers-in-loops-records-and-dicts.cases.toml) | mix | positive, 4 rows | polled in a `while`, registers as a record's fields or a dict's values, an offset with a default |
| n/a | fails | | it only makes a pointer and touches no memory; an address no device answers is undefined behaviour, which no case may check |
