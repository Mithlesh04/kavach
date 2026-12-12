# package

A project uses another Kavach package, a library (`src/lib.kav`), by naming it in `[dependencies]`. These cases use folder (`path`) dependencies only, so they need no network. The dependency's `src/lib.kav` is the module of its name, its `src/shapes.kav` is `name.shapes`, and its own dependencies are used too. Spec [10.12](../../../../docs/spec/10-modules-and-packages/12-dependencies.md), [10.3](../../../../docs/spec/10-modules-and-packages/03-project-layout.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-path-dependency](basic-path-dependency.kav) | basic | positive | a path dependency's `src/lib.kav` |
| [forms-folder-in-a-subfolder](forms-folder-in-a-subfolder.kav) | forms | positive | a dependency in `libs/geometry` |
| [forms-names-from-the-root](forms-names-from-the-root.kav) | forms | positive | a type and a function brought in by name from the package |
| n/a | layout | | a dependency is one entry of `[dependencies]`, written as TOML (10.12), and brought in by `use`, whose layout is [use](../use/README.md)'s; no line break changes either |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 6 rows | the path written plain, with `./`, two folders deep; brought in whole, by names in braces, by a module, by a name of a module |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix, pairwise | every type in values.toml through a dependency's generic function, generic record and its method |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 7 rows | a dependency's call inside another of its calls, three deep, in a lambda, a template, a module constant, the program's own function, a list |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 5 rows | a dependency's text, list and record results, then their methods |
| [places-dependency-of-a-dependency](places-dependency-of-a-dependency.kav) | places | positive | a dependency's own path dependency |
| [places-used-from-a-module](places-used-from-a-module.kav) | places | positive | a module of the program uses the dependency |
| [mix-match-on-a-dependency-union](mix-match-on-a-dependency-union.kav) | mix | positive | a dependency's union, matched on |
| [edges-dependency-main-is-not-compiled](edges-dependency-main-is-not-compiled.kav) | edges | positive | a mistake in a dependency's `src/main.kav` doesn't stop the program |
| [misuse-unknown-package-name](misuse-unknown-package-name.kav) | misuse | negative | a misspelled package name |
| [fails-dependency-divides-by-zero](fails-dependency-divides-by-zero.kav) | fails | failure | a dependency's division by a count worked out as zero panics, with code 101 |
| [recipes-prices-shown-by-a-money-library](recipes-prices-shown-by-a-money-library.kav) | recipes | positive | prices shown through a dependency |
| [stages-dependency-error-never-called](stages-dependency-error-never-called.kav) | stages | negative | an error in a dependency's function never called |

Not written: git dependencies (they need the network), and wrong `[dependencies]` entries, which belong to the `kavach-toml` group. Conformance tests already cover: [dependencies-come-from-a-folder](../../../conformance/10-modules/dependencies-come-from-a-folder/src/main.kav), [a-package-names-its-own-root](../../../conformance/10-modules/a-package-names-its-own-root/src/main.kav), [dependencies-use-only-granted-capabilities](../../../conformance/10-modules/dependencies-use-only-granted-capabilities/src/main.kav), [granted-capabilities-let-a-dependency-act](../../../conformance/10-modules/granted-capabilities-let-a-dependency-act/src/main.kav), [grants-can-be-part-of-a-capability](../../../conformance/10-modules/grants-can-be-part-of-a-capability/src/main.kav), [dependencies-of-dependencies-get-no-more](../../../conformance/10-modules/dependencies-of-dependencies-get-no-more/src/main.kav).
