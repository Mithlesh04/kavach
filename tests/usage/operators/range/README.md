# operator.range

`a..b` leaves `b` out and `a..=b` includes it. A range is a value of whole numbers with the list methods that read, and prints as its start and the end it leaves out, or with `..=` when that end wouldn't fit its type.

Spec: [1.8 Operators](../../../../docs/spec/01-basics/08-operators.md). Usage cases written from the spec; the rules themselves are checked in [tests/conformance/01-basics](../../../conformance/01-basics/).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-up-to-and-through](basic-up-to-and-through.kav) | basic | positive | `a..b` leaves b out and `a..=b` takes it in. |
| [types-as-values](types-as-values.kav) | types | positive | A range is a value: a list holds ranges, and each prints as its start and the end it leaves out. |
| [types.cases.toml](types.cases.toml) | types | positive, 4 rows | ranges of each whole-number type |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 5 rows | precedence and the list methods of a range |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | empty, one number, the largest Int |
| [edges-end-at-the-largest-value](edges-end-at-the-largest-value.kav) | edges | positive | A range that ends at its type's largest value prints with `..=`, as the end it leaves out wouldn't fit the type (Known-bug) |
| [misuse-float-range](misuse-float-range.kav) | misuse | negative | A range counts whole numbers only, so a range of Floats is refused. |
| [recipes-page-of-items](recipes-page-of-items.kav) | recipes | positive | The item numbers on one page of results are a range from the page's first item. |
| [stages-step-worked-out-below-one](stages-step-worked-out-below-one.kav) | stages | failure | A slice of an endless range with a written step gives its numbers; the same slice with a step worked out to 0 while running panics. |
