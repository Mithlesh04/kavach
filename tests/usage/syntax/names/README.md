# names

Names are letters of any script, digits and `_`, not starting with a digit: `snake_case` for values and functions, `PascalCase` for types. A name in the wrong style is a compile error.

Spec: [1.5 Names](../../../../docs/spec/01-basics/05-names.md). Usage cases written from the spec; the rules themselves are checked in [tests/conformance/01-basics](../../../conformance/01-basics/).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-snake-case](basic-snake-case.kav) | basic | positive | Values and functions are named in snake_case, types in PascalCase. |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 9 rows | name shapes that are allowed, contextual keywords among them |
| n/a | layout | | a name is one token: no space or line break can fall inside it (1.1, 1.5) |
| n/a | inputs | | a name takes no value; what each kind of declaration may be named is in the forms and types tables |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix, pairwise | a `const` or `let` of every type in values.toml, named in four snake_case shapes |
| [types-declared.cases.toml](types-declared.cases.toml) | types | positive, 6 rows | a record, a union and its variants, a distinct type, an interface, a type parameter, named in PascalCase |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 6 rows | an inner name hides the outer one in an `if`, an `if` in an `if`, a `for` name, a `match` arm's name, a lambda's parameter, a loop body |
| n/a | chain | | a name gives the value it names; what follows is that value's method, as in every chain case |
| [places-unicode-in-a-template](places-unicode-in-a-template.kav) | places | positive | A name in Devanagari works as a parameter and inside a template. |
| [mix-same-name-inner-scope](mix-same-name-inner-scope.kav) | mix | positive | An inner block may declare a name the outer block has; outside it, the outer one is seen again. |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | a very long name, digits at the end and between words, Chinese, Arabic, one Greek letter |
| [misuse-camel-case-variable](misuse-camel-case-variable.kav) | misuse | negative | A value named in camelCase is refused, and the fix renames it to snake_case. |
| [misuse-snake-case-type](misuse-snake-case-type.kav) | misuse | negative | A union named in snake_case is refused: types use PascalCase. |
| [misuse-styles.cases.toml](misuse-styles.cases.toml) | misuse | negative, 6 rows | a function, record, variant, interface, module constant and parameter in the wrong style, each with its fix |
| n/a | fails | | a name's style is checked only while compiling (1.5); nothing about a name happens while the program runs |
| [recipes-order-total](recipes-order-total.kav) | recipes | positive | An order's total is worked out with snake_case values and functions and a PascalCase record type. |
| n/a | stages | | a name's style is checked only while compiling, the same for every stage; see the misuse cases |
