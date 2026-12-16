# extend

`extend Type { fn … }` adds methods to a type declared elsewhere: a union, a type from another module, or a built-in type such as `String` or `Int`. A generic type names its parameters after `extend`, as `extend<S> App<S>`; lists, dicts, sets and rings name each item type, as `extend<T> [T]`, `extend<K, V> {K: V}`, `extend<T> Set<T>` and `extend<T> Ring<T>`, and a range has a list's added methods. `extend Rect: Describe { … }` says the type implements an interface. Methods are added, never changed or taken away. Spec [2.5](../../../../docs/spec/02-types/05-methods.md), [2.8](../../../../docs/spec/02-types/08-interfaces.md), [2.9](../../../../docs/spec/02-types/09-generics.md), [10.1](../../../../docs/spec/10-modules-and-packages/01-modules.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-shout-on-string](basic-shout-on-string.kav) | basic | positive | a method added to `String` |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 10 rows | a record, a union, a function without `self`, `extend<T> Box<T>`, `extend<A, B> Pair<A, B>`, `extend<T> [T]`, `extend<K, V> {K: V}`, `extend<T> Set<T>`, `extend Rect: Describe`, `extend Int: Describe` |
| [forms-a-generic-type-from-another-module](forms-a-generic-type-from-another-module.kav) | forms | positive | `extend<S> App<S>` in another module, as 2.5 shows |
| [types.cases.toml](types.cases.toml) | types | positive, 16 rows | every number type, `Bool`, `Char`, `String` and `Bytes` given a method that gives back its value |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 5 rows | on a list of lists and its item, one added method calling another, inside `map`'s lambda, through `?.`, a `String` method inside list methods |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 6 rows | before and after built-in methods, twice, with `?.`, after `??`, after `split` |
| [places.cases.toml](places.cases.toml) | places | positive, 8 rows | called in a module constant, a lambda, a task, a `match` arm, a `for`, another type's method, a template, a default argument |
| [places-in-another-module](places-in-another-module.kav) | places | positive | the `extend` block in another module of the package |
| [mix-interface-bound-on-a-built-in-type](mix-interface-bound-on-a-built-in-type.kav) | mix | positive | `extend Int: Describe` makes `Int` meet `<T: Describe>` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | a range, an empty list, two blocks for one type, Chinese text, many parameters, the largest `Int8` |
| [misuse.cases.toml](misuse.cases.toml) | misuse | negative, 4 rows | `extend Set<Int>` and `extend {String: Int}` name item types; added methods named `push` and `contains` |
| [recipes-euros-on-a-receipt](recipes-euros-on-a-receipt.kav) | recipes | positive | `euros` on whole numbers and `total_by` on lists for a receipt |
| [record/methods: forms-extend-a-record](../../record/methods/forms-extend-a-record.kav) | forms | positive | a method added to a record declared earlier |
| [interface/implements: misuse-promise-not-kept](../../interface/implements/misuse-promise-not-kept.kav) | misuse | negative | `extend Status: Describe` without the method |
| [example: places-on-a-method-and-in-extend](../example/places-on-a-method-and-in-extend.kav) | places | positive | an `example` on a method in an `extend` block |
| [require: places-in-an-extend-block](../require/places-in-an-extend-block.kav) | places | positive | a `require` on a method in an `extend` block |
| [places-there-with-a-use.cases.toml](places-there-with-a-use.cases.toml) | places | positive, 2 rows | the module used whole, or one name of it |
| [places-the-types-own-file-uses-it](places-the-types-own-file-uses-it.kav) | places | positive | the type's own file uses the module that adds its methods |
| [recursion: forms-method-on-a-tree](../recursion/forms-method-on-a-tree.kav) | mix | positive | a method added to a union calls itself |
| [conformance: collection-extend-names-its-item-types](../../../conformance/02-types/collection-extend-names-its-item-types.kav) | misuse | conformance | `extend [Int]` |
| [conformance: added-methods-keep-built-in-names](../../../conformance/02-types/added-methods-keep-built-in-names.kav) | misuse | conformance | a list method named `len` |
| [conformance: extend-names-only-the-types-parameters](../../../conformance/02-types/extend-names-only-the-types-parameters.kav) | misuse | conformance | `extend<T, U> Box<T>` |
| [misuse-its-module-is-not-used](misuse-its-module-is-not-used.kav) | misuse | negative | a module used in another file only |
| [misuse-a-name-the-type-has.cases.toml](misuse-a-name-the-type-has.cases.toml) | misuse | negative, 4 rows | a name from the type's body, another `extend`, the language |
| [conformance: collections-take-added-methods](../../../conformance/02-types/collections-take-added-methods.kav) | forms | conformance | lists, dicts, sets, rings and ranges take added methods |
| [layout.matrix.toml](layout.matrix.toml) | layout | positive, pairwise | Methods and bodies on one line or over lines, comments and doc comments, braces on a method's line, a comment before the type; every type; 1, 2 and 4 methods (1.1) |
| n/a | inputs | | `extend` takes a type, never a value; the arguments of the methods it adds are those of any method ([record/methods](../../record/methods/README.md)) |
| n/a | fails | | methods are added while compiling (2.5); an added method fails while running only as its own body does |
| n/a | stages | | methods are added while compiling and are the same at every stage; the mistakes are compile errors (misuse) |
