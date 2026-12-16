# use

`use` brings a module, names from a module, a standard library module or a dependency into a file: `use orders`, `use billing.invoice.{Invoice, create}`, `use std.json`, `use stripe`, `use std.collections.Set as HashSet`. Local modules are looked up first, then `std`, then dependencies. Spec [10.2](../../../../docs/spec/10-modules-and-packages/02-use.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-module](basic-module.kav) | basic | positive | a project module's pub function, called through the module's name |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 3 rows | a folder module brought in whole, renamed, and one function renamed |
| [forms-names](forms-names.kav) | forms | positive | a type and a function brought in by name with braces |
| [forms-std-module](forms-std-module.kav) | forms | positive | `use std.math`, then `math.sqrt` |
| [forms-std-names](forms-std-names.kav) | forms | positive | `use std.image.{Image16}`, then `Image16` |
| [forms-package](forms-package.kav) | forms | positive | a dependency by its package name |
| [types.cases.toml](types.cases.toml) | types | positive, 7 rows | a function, a record, a union, an interface, a module constant, a generic function, a type with the function that makes it, each brought in by name |
| [nest-three-folders-deep](nest-three-folders-deep.kav) | nest | positive | `use shop.billing.tax.{…}` |
| [nest-a-chain-of-three-modules](nest-a-chain-of-three-modules.kav) | nest | positive | each module uses the next |
| [places-in-another-module](places-in-another-module.kav) | places | positive | a folder module uses a module at the top of `src/` |
| [places-in-a-script](places-in-a-script.kav) | places | positive | `use` at the top of an entry file with no `main` |
| [mix-match-on-imported-union](mix-match-on-imported-union.kav) | mix | positive | a union brought in by name, matched on |
| [mix-constant-in-a-loop](mix-constant-in-a-loop.kav) | mix | positive | another module's pub constant read in a `for` loop |
| [edges-local-module-before-std](edges-local-module-before-std.kav) | edges | positive | a local `time` module is found before `std.time` |
| [edges-one-name-in-braces](edges-one-name-in-braces.kav) | edges | positive | braces with one name |
| [misuse-name-without-module](misuse-name-without-module.kav) | misuse | negative | a name used without the module's name after `use cart` |
| [misuse-unknown-module](misuse-unknown-module.kav) | misuse | negative | a misspelled module |
| [misuse-unknown-name-in-braces](misuse-unknown-name-in-braces.kav) | misuse | negative | a name in braces the module doesn't declare |
| [misuse-a-name-the-file-has.cases.toml](misuse-a-name-the-file-has.cases.toml) | misuse | negative, 3 rows | the file's function, its constant, another `use` |
| [recipes-receipt-from-two-modules](recipes-receipt-from-two-modules.kav) | recipes | positive | a receipt written by two modules |
| [stages-unknown-module-in-another-module](stages-unknown-module-in-another-module.kav) | stages | negative | a missing module, needed only by a function never called, found by `check` |
| n/a | layout | | made by the tool from the cases above. Whether the names in `{ … }` may go over several lines is not settled: 1.1 ends a statement at a line break inside `{ … }` |
| [layout-names-over-lines.cases.toml](layout-names-over-lines.cases.toml) | layout | positive, 3 rows | the names in braces over lines, with and without a last comma, with a comment line |
| n/a | inputs | | `use` takes a module path, never a value; every kind of path (a module, a folder module, names, `as`, `std`, a dependency) is in the forms cases |
| n/a | chain | | `use` is a declaration and gives no value (10.2); calls through what it brings in are in the other cases |
| n/a | fails | | `use` is resolved while compiling (10.2): a missing module or name is a compile error ([misuse](misuse-unknown-module.kav), [stages](stages-unknown-module-in-another-module.kav)), and nothing of it runs |

Re-exports (`pub use`) are in [../pub-use](../pub-use/README.md). Conformance tests already cover: [modules-share-pub-names](../../../conformance/10-modules/modules-share-pub-names/src/main.kav), [a-standard-module-is-not-a-value](../../../conformance/10-modules/a-standard-module-is-not-a-value.kav), [types-named-through-a-standard-module](../../../conformance/10-modules/types-named-through-a-standard-module.kav).
