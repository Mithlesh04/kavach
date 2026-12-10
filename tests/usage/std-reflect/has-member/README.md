# std.reflect.has_member

`x.has_member(name) -> Bool`: whether `x`'s type has a field or method `name`; `name` is a text literal, as the answer is worked out while compiling. For an interface value, whether the interface has it. Needs no `use std.reflect`. Spec [14.32](../../../../docs/spec/14-standard-library/32-reflect.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-text-method](basic-a-text-method.kav) | basic | positive | `upper` yes, `shout` no |
| n/a | forms | | one way to write it: `x.has_member(name)` |
| n/a | layout | | made by the tool from other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | a record's field and method, a list, a call's result |
| n/a | types | | it takes a value of any type; an interface value is in `edges` |
| [nest-in-a-condition](nest-in-a-condition.kav) | nest | positive | in an `if` |
| n/a | chain | | it gives a `Bool`; nothing follows it that isn't `Bool`'s own |
| [places-inside-a-lambda](places-inside-a-lambda.kav) | places | positive | in a lambda given to `map` |
| [mix-a-match-on-the-answer](mix-a-match-on-the-answer.kav) | mix | positive | a `match` on the `Bool` |
| [mix-records-checked-in-a-loop](mix-records-checked-in-a-loop.kav) | mix | positive | answers for two records kept in tuples, printed by a `for` loop with an `if` in a template |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | empty, another case, another language's name |
| [edges-an-interface-value](edges-an-interface-value.kav) | edges | positive | asks the interface |
| [misuse-a-number-for-a-name](misuse-a-number-for-a-name.kav) | misuse | negative | a number |
| n/a | fails | | known while compiling: it never fails |
| [recipes-check-a-plugin-before-calling](recipes-check-a-plugin-before-calling.kav) | recipes | positive | a plugin's hooks checked |
| [recipes-plugins-ready-to-run](recipes-plugins-ready-to-run.kav) | recipes | positive | which plugins have a run method, kept in a dict |
| [recipes-an-interface-asks-the-interface](recipes-an-interface-asks-the-interface.kav) | recipes | positive | an interface value is asked about the interface |
| n/a | stages | | always worked out while compiling, as its name must be a literal; a name only known while running is refused (`misuse`, conformance below), not answered later |

A name in a variable, and members an `extend` adds: conformance [has-member-takes-a-literal](../../../conformance/14-standard-library/has-member-takes-a-literal.kav), [reflect-lists-members](../../../conformance/14-standard-library/reflect-lists-members.kav).
