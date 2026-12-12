# pub use

A re-export. `pub use` in a module makes the names it brings in part of that module too, for the package's other modules; `pub(out) use` offers them to other packages as well. A re-exported name is the same declaration, and may be re-exported again; only names are re-exported, each `pub` where it is declared. Spec [10.2](../../../../docs/spec/10-modules-and-packages/02-use.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-within-the-package](basic-within-the-package.kav) | basic | positive | `pub use prices.{total}` in `shop`, then `shop.total` |
| [forms-one-declaration-two-paths](forms-one-declaration-two-paths.kav) | forms | positive | `store.Client` and `store.client.Client` are one type |
| [forms-names-from-a-reexport](forms-names-from-a-reexport.kav) | forms | positive | a re-exported name brought in with braces on the package |
| n/a | layout | | a `pub use` is one line; inside its braces a line break never ends it (1.1), which [use](../use/README.md) covers |
| n/a | inputs | | `pub use` takes names, not values; the forms of what it names are in the forms and edges cases |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix, pairwise | a value of every type in values.toml through a re-exported constant, function and record, also written as a type |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 4 rows | re-exported once, twice through two modules, twice then brought in by name, by two modules from one source |
| n/a | chain | | `pub use` gives no value; a re-exported name's value chains as any value does |
| [places-folder-module](places-folder-module.kav) | places | positive | a folder module re-exports its sibling's type |
| [mix-reexport-again](mix-reexport-again.kav) | mix | positive | re-exported twice, called in a `for` loop |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | several names at once, a type with the function that makes it, beside the module's own names, a Devanagari name |
| [misuse-reexport-a-private-name](misuse-reexport-a-private-name.kav) | misuse | negative | a private name re-exported |
| n/a | fails | | re-exports are worked out while compiling (10.2); nothing about them happens while running |
| [recipes-one-file-per-shape](recipes-one-file-per-shape.kav) | recipes | positive | a library shows each file's function from its root |
| [stages-reexport-nothing-uses](stages-reexport-nothing-uses.kav) | stages | negative | a private name re-exported and never used |

Conformance tests already cover: [re-exports-show-names-from-other-files](../../../conformance/10-modules/re-exports-show-names-from-other-files/src/main.kav), [re-exports-name-items](../../../conformance/10-modules/re-exports-name-items.kav).
