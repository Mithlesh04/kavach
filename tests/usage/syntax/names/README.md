# names

Names are letters of any script, digits and `_`, not starting with a digit: `snake_case` for values and functions, `PascalCase` for types. A name in the wrong style is a compile error.

Spec: [1.5 Names](../../../../docs/spec/01-basics/05-names.md). Usage cases written from the spec; the rules themselves are checked in [tests/conformance/01-basics](../../../conformance/01-basics/).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-snake-case](basic-snake-case.kav) | basic | positive | Values and functions are named in snake_case, types in PascalCase. |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 9 rows | name shapes that are allowed, contextual keywords among them |
| [forms-names-you-may-reuse.cases.toml](forms-names-you-may-reuse.cases.toml) | forms | positive, 14 rows | contextual keywords, a built-in function's name for a value, a method or a field, `Task`, `Range` and `ParseError` as the file's own types, an outer name in an inner scope, `_` twice |
| [forms-your-own-channel-and-shared.cases.toml](forms-your-own-channel-and-shared.cases.toml) | forms | positive, 7 rows | a program's own `Channel` or `Shared`: a record, an enum, with methods, with a type parameter, an interface, both |
| n/a | layout | | a name is one token: no space or line break can fall inside it (1.1, 1.5) |
| n/a | inputs | | a name takes no value; what each kind of declaration may be named is in the forms and types tables |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix, pairwise | a `const` or `let` of every type in values.toml, named in four snake_case shapes |
| [types-declared.cases.toml](types-declared.cases.toml) | types | positive, 6 rows | a record, a union and its variants, a distinct type, an interface, a type parameter, named in PascalCase |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 6 rows | an inner name hides the outer one in an `if`, an `if` in an `if`, a `for` name, a `match` arm's name, a lambda's parameter, a loop body |
| n/a | chain | | a name gives the value it names; what follows is that value's method, as in every chain case |
| [places-unicode-in-a-template](places-unicode-in-a-template.kav) | places | positive | A name in Hangul works as a parameter and inside a template. |
| [places-your-own-task-in-its-own-module](places-your-own-task-in-its-own-module.kav) | places | positive | `todo.Task` beside the `Task` that `spawn` gives |
| [places-a-modules-own-print](places-a-modules-own-print.kav) | places | positive | `pub use … as print`, called as `receipt.print` |
| [places-your-own-shared-in-its-own-module](places-your-own-shared-in-its-own-module.kav) | places | positive | an own `Shared` in its module, the built-in one beside it |
| [mix-same-name-inner-scope](mix-same-name-inner-scope.kav) | mix | positive | An inner block may declare a name the outer block has; outside it, the outer one is seen again. |
| [mix-a-channels-ends-beside-your-own-channel](mix-a-channels-ends-beside-your-own-channel.kav) | mix | positive | a file with its own `Channel` takes a `Sender` and a `Receiver` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | a very long name, digits at the end and between words, Chinese, Arabic, one Greek letter |
| [misuse-camel-case-variable](misuse-camel-case-variable.kav) | misuse | negative | A value named in camelCase is refused, and the fix renames it to snake_case. |
| [misuse-snake-case-type](misuse-snake-case-type.kav) | misuse | negative | A union named in snake_case is refused: types use PascalCase. |
| [misuse-styles.cases.toml](misuse-styles.cases.toml) | misuse | negative, 6 rows | a function, record, variant, interface, module constant and parameter in the wrong style, each with its fix |
| [misuse-built-in-names.cases.toml](misuse-built-in-names.cases.toml) | misuse | negative, 11 rows | a function, type, interface, capability, type parameter or function-holding parameter with a built-in name |
| [misuse-one-name-twice.cases.toml](misuse-one-name-twice.cases.toml) | misuse | negative, 4 rows | a constant and a function, two functions, two parameters, one pattern |
| [misuse-the-hidden-name-is-meant.cases.toml](misuse-the-hidden-name-is-meant.cases.toml) | misuse | negative, 5 rows | a hidden module, function, built-in function or `Task` used as if it weren't |
| [misuse-print-through-a-use](misuse-print-through-a-use.kav) | misuse | negative | `use receipt.{print}` |
| [misuse-making-the-built-in-one-beside-your-own.cases.toml](misuse-making-the-built-in-one-beside-your-own.cases.toml) | misuse | negative, 4 rows | the built-in `Channel` or `Shared` made in a file with its own |
| [misuse-a-use-brings-your-own-channel-in](misuse-a-use-brings-your-own-channel-in.kav) | misuse | negative | `use tv.{Channel}` takes the bare name; `use tv` leaves it |
| n/a | fails | | a name's style is checked only while compiling (1.5); nothing about a name happens while the program runs |
| [recipes-order-total](recipes-order-total.kav) | recipes | positive | An order's total is worked out with snake_case values and functions and a PascalCase record type. |
| n/a | stages | | a name's style is checked only while compiling, the same for every stage; see the misuse cases |
