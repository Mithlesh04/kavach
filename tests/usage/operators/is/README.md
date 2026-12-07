# operator.is

`x is T` gives a `Bool`: whether `x` holds a `T`, for an inline union, a declared union's variant, an interface value or an `Unknown`. Inside `if x is T`, `x` is a `T`.

Spec: [2.15 Interface values](../../../../docs/spec/02-types/15-interface-values.md). Usage cases written from the spec; the rules themselves are checked in [tests/conformance/02-types](../../../conformance/02-types/).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-count-numbers](basic-count-numbers.kav) | basic | positive | `x is T` checks which member of an inline union a value holds, and inside the if the value is that type. |
| [types-interface-value](types-interface-value.kav) | types | positive | `is` checks which type an interface value holds, and narrows it to read that type's fields. |
| [types-variant-in-filter](types-variant-in-filter.kav) | types | positive | `is` checks a declared union's variant, and gives a Bool a lambda can return. |
| [nest-not-in-parentheses](nest-not-in-parentheses.kav) | nest | positive | `not (x is T)` turns the check around; with parentheses the meaning is plain. |
| [edges-last-member-in-else](edges-last-member-in-else.kav) | edges | positive | After `is` has ruled out two members of a three-member union, the last else has the one left. |
| [misuse-member-method-outside](misuse-member-method-outside.kav) | misuse | negative | The narrowing from `is` holds only inside the if: outside it the value is the whole union again. |
| [recipes-split-a-row](recipes-split-a-row.kav) | recipes | positive | A row of mixed cells is split with `is`: numbers are added up and the else branch keeps the text. |
| [stages-known-type-warns](stages-known-type-warns.kav) | stages | warning | `is` on a value whose type the compiler knows is always true and warns; on an interface value it is checked while running. |
