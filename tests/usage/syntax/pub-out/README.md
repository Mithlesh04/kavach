# pub(out)

`pub(out)` before `fn`, `type`, `const`, `interface`, `capability`, `agent`, `literal` or `use` offers a library's name to other packages. Another package may use only the `pub(out)` names; in an application, `pub(out)` is a compile error. Spec [10.1](../../../../docs/spec/10-modules-and-packages/01-modules.md), [10.12](../../../../docs/spec/10-modules-and-packages/12-dependencies.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-library-function](basic-library-function.kav) | basic | positive | a dependency's pub(out) function |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 3 rows | pub(out) before a function, a module constant, a record |
| [places-library-module](places-library-module.kav) | places | positive | pub(out) in a library's other module, `money.rates` |
| [places-pub-method-of-an-offered-type](places-pub-method-of-an-offered-type.kav) | places | positive | the pub method of a pub(out) type |
| [mix-offered-type-in-a-record](mix-offered-type-in-a-record.kav) | mix | positive | a dependency's type as a field of the program's record |
| [misuse-plain-pub-type](misuse-plain-pub-type.kav) | misuse | negative | a type the library marks only pub |
| [recipes-slug-library](recipes-slug-library.kav) | recipes | positive | a library offers one function, its helper stays inside |
| [stages-plain-pub-in-a-function-never-called](stages-plain-pub-in-a-function-never-called.kav) | stages | negative | a dependency's plain `pub` name in a function never called |

`pub(out) use` is in [../pub-use](../pub-use/README.md), `pub(out) literal` in [../literal](../literal/README.md). Conformance tests already cover: [pub-out-is-only-for-libraries](../../../conformance/10-modules/pub-out-is-only-for-libraries.kav), [other-packages-use-only-pub-out-names](../../../conformance/10-modules/other-packages-use-only-pub-out-names/src/main.kav).
