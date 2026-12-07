# names

Names are letters of any script, digits and `_`, not starting with a digit: `snake_case` for values and functions, `PascalCase` for types. A name in the wrong style is a compile error.

Spec: [1.5 Names](../../../../docs/spec/01-basics/05-names.md). Usage cases written from the spec; the rules themselves are checked in [tests/conformance/01-basics](../../../conformance/01-basics/).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-snake-case](basic-snake-case.kav) | basic | positive | Values and functions are named in snake_case, types in PascalCase. |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 9 rows | name shapes that are allowed, contextual keywords among them |
| [places-unicode-in-a-template](places-unicode-in-a-template.kav) | places | positive | A name in Devanagari works as a parameter and inside a template. |
| [mix-same-name-inner-scope](mix-same-name-inner-scope.kav) | mix | positive | An inner block may declare a name the outer block has; outside it, the outer one is seen again. |
| [misuse-camel-case-variable](misuse-camel-case-variable.kav) | misuse | negative | A value named in camelCase is refused, and the fix renames it to snake_case. |
| [misuse-snake-case-type](misuse-snake-case-type.kav) | misuse | negative | A union named in snake_case is refused: types use PascalCase. |
| [recipes-order-total](recipes-order-total.kav) | recipes | positive | An order's total is worked out with snake_case values and functions and a PascalCase record type. |
| n/a | stages | | a name's style is checked only while compiling, the same for every stage; see the misuse cases |
