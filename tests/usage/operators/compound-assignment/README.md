# operator.compound-assignment

`x op= v` is `x = x op v` for `+= -= *= /= %= **= &= |= ^= <<= >>=`, checked as that operator is. It is a statement and needs a `let`.

Spec: [1.8 Operators](../../../../docs/spec/01-basics/08-operators.md). Usage cases written from the spec; the rules themselves are checked in [tests/conformance/01-basics](../../../conformance/01-basics/).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-running-total](basic-running-total.kav) | basic | positive | `total += price` adds to a let in place, as `total = total + price` does. |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 11 rows | each `op=` and the `x = x op v` it stands for give the same value |
| [layout.cases.toml](layout.cases.toml) | layout | positive, 5 rows | broken after `+=` and `*=`, the value over lines in parentheses, no spaces, a block comment between |
| [inputs.matrix.toml](inputs.matrix.toml) | inputs | positive; matrix, pairwise | eight `op=` × the place: a let, list item, dict entry, field, nested field, item of a field × the value from a literal, const, call, item, arithmetic, method, `??` |
| [types-own-sub](types-own-sub.kav) | types | positive | `-=` on a let of a type with Sub calls its sub method and stores the result. |
| [types.cases.toml](types.cases.toml) | types | positive, 19 rows | every `op=` on each type it takes |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 4 rows | the whole right side is worked out first |
| n/a | chain | | assignment is a statement, not an expression (1.8): it gives no value to chain |
| [places.cases.toml](places.cases.toml) | places | positive, 8 rows | in a function, method, lambda, task, `for` and `while` bodies, a match arm's block, an if branch |
| [mix.cases.toml](mix.cases.toml) | mix | positive, 5 rows | a sum `on cores`, counts in a dict, a `match` choosing the step, indexes from `enumerate`, an own type with `Add` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | zero, one, and the variable itself on the right |
| [misuse-another-type](misuse-another-type.kav) | misuse | negative | `x += v` is checked as `x = x + v`, so a Float can't be added into an Int let. |
| [misuse-on-parameter](misuse-on-parameter.kav) | misuse | negative | A parameter can't be changed with `+=`; work on a let copy and give it back. |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 4 rows | overflow and division by zero while running |
| [recipes-stock-count](recipes-stock-count.kav) | recipes | positive | A shop's stock goes down with `-=` for each sale and up with `+=` for a delivery. |
| [recipes-years-to-double-savings](recipes-years-to-double-savings.kav) | recipes | positive | years until savings double |
| [recipes-build-a-report-line](recipes-build-a-report-line.kav) | recipes | positive | text and a total grown with `+=` |
| [stages-generated-delivery](stages-generated-delivery.kav) | stages | positive, test fail | A run that adds 30 to a stock of 20 prints 50, but kavach test also tries the largest Int8 and finds that `+=` overflows. |
| [conformance: a-let-that-always-overflows-is-an-error](../../../conformance/01-basics/a-let-that-always-overflows-is-an-error.kav) | stages | conformance | `+=` on a let of known values that always overflows is refused while compiling; already a conformance test, linked, not copied |
