# pub(read)

`pub(read)` before a record's field: other modules read it, but only the module that declares the type changes it, so that module keeps the type's invariants. Spec [10.1](../../../../docs/spec/10-modules-and-packages/01-modules.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-read-from-another-module](basic-read-from-another-module.kav) | basic | positive | read elsewhere, changed with `with` in its own module |
| n/a | forms | | it has one form, before a field |
| n/a | layout | | `pub(read)` is one modifier before a field; no line break changes its meaning (1.1) |
| n/a | inputs | | `pub(read)` takes no value |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix, pairwise | a pub(read) field of every type in values.toml, set with `with` in its module, read elsewhere: printed, into a `const`, in a lambda |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 5 rows | a pub(read) field holding a record with its own pub(read) field, read through both, whole, in arithmetic, through a method, in a template |
| n/a | chain | | `pub(read)` gives no value; the field's value chains as any value does, as the nest rows show |
| [places-read-in-a-lambda](places-read-in-a-lambda.kav) | places | positive | read inside a lambda given to `sum` |
| [places-inout-in-its-module](places-inout-in-its-module.kav) | places | positive | changed in place through `inout` by its own module |
| [mix-if-on-a-pub-read-field](mix-if-on-a-pub-read-field.kav) | mix | positive | read in an `if` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | changed through `inout` by its own module, its invariant kept, the largest `Int`, read in a loop |
| [misuse-nested.cases.toml](misuse-nested.cases.toml) | misuse | negative, 5 rows | another module assigns a field inside it, the whole inner record, `+=`, an `inout` argument, `with` |
| [misuse-assign-from-another-module](misuse-assign-from-another-module.kav) | misuse | negative | assigned from another module |
| n/a | fails | | who may change the field is checked only while compiling (10.1); nothing about it happens while running |
| [recipes-wallet-that-cannot-go-below-zero](recipes-wallet-that-cannot-go-below-zero.kav) | recipes | positive | only the wallet module changes the balance |
| [stages-assign-in-a-function-never-called](stages-assign-in-a-function-never-called.kav) | stages | negative | the assignment in a function never called |

Conformance tests already cover every way to change it from outside: [pub-read-fields-change-only-in-their-module](../../../conformance/10-modules/pub-read-fields-change-only-in-their-module/src/main.kav), [decoding-sets-no-pub-read-fields](../../../conformance/10-modules/decoding-sets-no-pub-read-fields/src/main.kav).
