# use

`use` brings a module, names from a module, a standard library module or a dependency into a file: `use orders`, `use billing.invoice.{Invoice, create}`, `use std.json`, `use stripe`, `use std.collections.Set as HashSet`. Local modules are looked up first, then `std`, then dependencies. Spec [10.2](../../../../docs/spec/10-modules-and-packages/02-use.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-module](basic-module.kav) | basic | positive | a project module's pub function, called through the module's name |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 3 rows | a folder module brought in whole, renamed, and one function renamed |
| [forms-names](forms-names.kav) | forms | positive | a type and a function brought in by name with braces |
| [forms-std-module](forms-std-module.kav) | forms | positive | `use std.math`, then `math.sqrt` |
| [forms-std-names](forms-std-names.kav) | forms | positive | `use std.math.{sqrt}`, then `sqrt` |
| [forms-package](forms-package.kav) | forms | positive | a dependency by its package name |
| [places-in-another-module](places-in-another-module.kav) | places | positive | a folder module uses a module at the top of `src/` |
| [places-in-a-script](places-in-a-script.kav) | places | positive | `use` at the top of an entry file with no `main` |
| [mix-match-on-imported-union](mix-match-on-imported-union.kav) | mix | positive | a union brought in by name, matched on |
| [mix-constant-in-a-loop](mix-constant-in-a-loop.kav) | mix | positive | another module's pub constant read in a `for` loop |
| [misuse-name-without-module](misuse-name-without-module.kav) | misuse | negative | a name used without the module's name after `use cart` |
| [misuse-unknown-module](misuse-unknown-module.kav) | misuse | negative | a misspelled module |
| [misuse-unknown-name-in-braces](misuse-unknown-name-in-braces.kav) | misuse | negative | a name in braces the module doesn't declare |
| [recipes-receipt-from-two-modules](recipes-receipt-from-two-modules.kav) | recipes | positive | a receipt written by two modules |
| [stages-unknown-module-in-another-module](stages-unknown-module-in-another-module.kav) | stages | negative | a missing module, needed only by a function never called, found by `check` |

Re-exports (`pub use`) are in [../pub-use](../pub-use/README.md). Conformance tests already cover: [modules-share-pub-names](../../../conformance/10-modules/modules-share-pub-names/src/main.kav), [a-standard-module-is-not-a-value](../../../conformance/10-modules/a-standard-module-is-not-a-value.kav), [types-named-through-a-standard-module](../../../conformance/10-modules/types-named-through-a-standard-module.kav).
