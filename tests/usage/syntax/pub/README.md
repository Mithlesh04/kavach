# pub

`pub` before a function, type, field, method or module constant lets the package's other modules use it; without it, the name is private to its module. A method without `pub` can still be called anywhere in its own package. Spec [10.1](../../../../docs/spec/10-modules-and-packages/01-modules.md), [3.6](../../../../docs/spec/03-functions.md#36-visibility).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-pub-function](basic-pub-function.kav) | basic | positive | a pub function called from the entry file |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 4 rows | pub before a function, a module constant, a record and its field, a method on the type |
| [places-private-field-stays-inside](places-private-field-stays-inside.kav) | places | positive | a record with a private field, made and read through pub functions |
| [places-method-without-pub-in-the-package](places-method-without-pub-in-the-package.kav) | places | positive | a method without pub, called from another module of the package |
| [mix-pub-function-in-a-lambda](mix-pub-function-in-a-lambda.kav) | mix | positive | another module's pub function inside a lambda |
| [misuse-private-constant](misuse-private-constant.kav) | misuse | negative | a module constant without pub, read from another module |
| [misuse-private-type](misuse-private-type.kav) | misuse | negative | a type without pub, made in another module |
| [recipes-account-with-a-hidden-pin](recipes-account-with-a-hidden-pin.kav) | recipes | positive | the owner is pub, the PIN stays private |
| [stages-private-name-on-a-path-never-taken](stages-private-name-on-a-path-never-taken.kav) | stages | negative | a private name in a branch that never runs |

`pub(read)`, `pub(out)` and `pub use` have their own folders: [../pub-read](../pub-read/README.md), [../pub-out](../pub-out/README.md), [../pub-use](../pub-use/README.md). Conformance tests already cover: [private-names-stay-private](../../../conformance/10-modules/private-names-stay-private/src/main.kav), [private-fields-stay-private](../../../conformance/10-modules/private-fields-stay-private/src/main.kav), [private-methods-stay-in-their-package](../../../conformance/10-modules/private-methods-stay-in-their-package/src/main.kav), [records-with-private-fields-stay-in-their-module](../../../conformance/10-modules/records-with-private-fields-stay-in-their-module/src/main.kav), [unused-functions-and-types-are-warned](../../../conformance/10-modules/unused-functions-and-types-are-warned.kav).
