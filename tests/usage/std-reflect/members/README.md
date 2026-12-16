# std.reflect.members

`T.members() -> [Member]` and `m.members() -> [Member]`: every field and method of type `T`, or what module `m` offers, sorted by name. Each `Member` has `name`, `kind` (`Method`, `Field`, `Function`, `Type`, `Constant`), `params` (without `self`), `result` (`Nothing` for none) and `origin` (`BuiltIn`, `Declared`, `Extended(module)`). Known while compiling. Needs no `use std.reflect`, except to name `MemberKind` and the other types. Spec [14.32](../../../../docs/spec/14-standard-library/32-reflect.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-fields-of-a-record](basic-fields-of-a-record.kav) | basic | positive | a record's fields |
| [forms-a-type-and-a-module](forms-a-type-and-a-module.kav) | forms | positive | `T.members()` and `m.members()` of the program's own module |
| n/a | layout | | made by the tool from other cases |
| [inputs-a-generic-type-with-methods](inputs-a-generic-type-with-methods.kav) | inputs | positive | a generic type, parameters |
| [types-a-collection](types-a-collection.kav) | types | positive | `List.members()` has `join` and `sort` |
| [types.cases.toml](types.cases.toml) | types | positive, 5 rows | `Set`, `Ring`, `String`, `Int` and `Unknown` |
| [nest-the-count-in-a-message](nest-the-count-in-a-message.kav) | nest | positive | its length in a message |
| [chain-only-the-methods](chain-only-the-methods.kav) | chain | positive | `filter`, then `map` |
| [places-in-a-module-constant](places-in-a-module-constant.kav) | places | positive | a module constant |
| [mix-match-on-the-kind](mix-match-on-the-kind.kav) | mix | positive | a `match` on `kind` |
| [mix-fields-into-a-dict](mix-fields-into-a-dict.kav) | mix | positive | fields filtered by a closure into a dict, the method found with `if let` |
| [edges-empty-and-nothing](edges-empty-and-nothing.kav) | edges | positive | no members, a result of `Nothing` |
| [edges-unknown-has-none](edges-unknown-has-none.kav) | edges | positive | `Unknown.members()` is empty |
| [edges-methods-only-looked-at](edges-methods-only-looked-at.kav) | edges | positive | methods a program only looks at get no warning |
| [misuse-a-name-as-an-argument](misuse-a-name-as-an-argument.kav) | misuse | negative | an argument given |
| n/a | fails | | known while compiling: it never fails |
| [recipes-a-csv-header-from-a-record](recipes-a-csv-header-from-a-record.kav) | recipes | positive | a CSV header from the fields |
| [recipes-methods-added-by-extend](recipes-methods-added-by-extend.kav) | recipes | positive | the methods an extend added |
| [recipes-fields-a-form-asks-for](recipes-fields-a-form-asks-for.kav) | recipes | positive | a form's fields checked against a record |
| n/a | stages | | always worked out while compiling, so every stage gives the same list |

Extended members, collections' members, modules' members and built-ins: conformance [reflect-lists-members](../../../conformance/14-standard-library/reflect-lists-members.kav), [reflect-std-members-include-built-ins](../../../conformance/14-standard-library/reflect-std-members-include-built-ins.kav), [reflect-std-members-leave-out-hooks](../../../conformance/14-standard-library/reflect-std-members-leave-out-hooks.kav).
