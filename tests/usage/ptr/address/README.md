# ptr.address

`p.address() -> Int` gives the address `p` holds: `Ptr.at(p.address() + 4)` is the register 4 bytes on, whatever its size. It is allowed only inside `unsafe { … }` and runs in native code, so every case here is `Only: native`. Spec [6.5](../../../../docs/spec/06-memory.md#65-hardware-registers-volatile-memory).

Where `alloc` puts memory changes from run to run, so the cases print differences of addresses, never an address `alloc` gave.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-step-between-values](basic-step-between-values.kav) | basic | positive | two `UInt32`s are 4 apart |
| [nest-in-a-difference-of-offsets](nest-in-a-difference-of-offsets.kav) | nest | positive | `offset(8)` moves 8 bytes |
| [../at/inputs-address-from-a-hex-literal](../at/inputs-address-from-a-hex-literal.kav) | edges | positive | the address `Ptr.at` was given |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | the step of each number type |
| [edges-null-pointer](edges-null-pointer.kav) | edges | positive | the null pointer is 0 |
| [misuse-kept-as-text](misuse-kept-as-text.kav) | misuse | negative | kept in a `String` |
| [conformance: pointer-address-needs-unsafe](../../../conformance/06-memory/pointer-address-needs-unsafe.kav) | misuse | conformance | outside `unsafe` |
| [recipes-registers-of-mixed-sizes](recipes-registers-of-mixed-sizes.kav) | recipes | positive | a `UInt8` register 4 bytes after a `UInt32` |
| [recipes-size-of-a-c-record](recipes-size-of-a-c-record.kav) | recipes | positive | a record's size from two addresses |
| [recipes-where-a-float-may-start](recipes-where-a-float-may-start.kav) | recipes | positive | offsets checked for a Float's alignment |
| n/a | inputs | | it takes no arguments |
| n/a | chain | | it gives an `Int`; its uses with `Ptr.at` are in [../at](../at/README.md) |
| n/a | layout | | made by the tool from other cases |
| n/a | stages | | it reads the address a pointer holds and touches no memory; how `kavach test` runs raw memory is in [read-volatile](../read-volatile/stages-a-test-block-runs-in-native-code.kav) |
| n/a | forms | | one way to write it: a method call |
| [edges.cases.toml](edges.cases.toml) | types | positive, 7 rows | a pointer to each number type |
| n/a | places | | it goes only inside `unsafe`; where an `unsafe` block may go (a safe function, a loop) is in [syntax/unsafe](../../syntax/unsafe/README.md), and the recipes case calls it from a safe function |
| [mix-templates-lambdas-and-dicts.cases.toml](mix-templates-lambdas-and-dicts.cases.toml) | mix | positive, 4 rows | a template, an `if`, a lambda in a `map`, a dict's computed keys |
| n/a | fails | | it reads the address a pointer holds and touches no memory, so it never fails |
