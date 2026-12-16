# operator.range

`a..b` leaves `b` out and `a..=b` includes it. A range is a value of whole numbers with the list methods that read, and prints as its start and the end it leaves out, or with `..=` when that end wouldn't fit its type.

Spec: [1.8 Operators](../../../../docs/spec/01-basics/08-operators.md). Usage cases written from the spec; the rules themselves are checked in [tests/conformance/01-basics](../../../conformance/01-basics/).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-up-to-and-through](basic-up-to-and-through.kav) | basic | positive | `a..b` leaves b out and `a..=b` takes it in. |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 10 rows | `..` and `..=` for the same numbers, the list written out, a `for`, a slice of `2..infinity`, `Range<Int>` in a const and a parameter, how both print, their equality |
| [layout.cases.toml](layout.cases.toml) | layout | positive, 5 rows | broken after `..` and `..=`, before `..` inside parentheses, no spaces around worked-out ends, a block comment between |
| [inputs.matrix.toml](inputs.matrix.toml) | inputs | positive; matrix, pairwise | `..`, `..=` × the start from a literal, const, let, call, field, item, arithmetic, `??`, method × the end from a literal, const, let, call, item, arithmetic, `if`, method |
| [types-as-values](types-as-values.kav) | types | positive | A range is a value: a list holds ranges, and each prints as its start and the end it leaves out. |
| [types.cases.toml](types.cases.toml) | types | positive, 4 rows | ranges of each whole-number type |
| [types-written.matrix.toml](types-written.matrix.toml) | types | positive, full | `Range<T>` written for whole-number types from 1 bit to 64, as a parameter, a result, a field, a list item and a dict value |
| [types-written-wide.matrix.toml](types-written-wide.matrix.toml) | types | positive, full | the same for an `Int<bits: 128>`; native code has no such range yet |
| [types-in-a-record-and-json](types-in-a-record-and-json.kav) | types | positive | A record's field of type Range<Int> holds a range that a function sums, and JSON writes it as its printed form |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 5 rows | precedence and the list methods of a range |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 7 rows | the range feeds `map`, `filter`, `sum`, `len`, `map` then `join`, `to_list`, a slice then `sum` |
| [places.matrix.toml](places.matrix.toml) | places | positive; matrix, pairwise | `..`, `..=` × a module constant, function result, record field, method, lambda, task, `for`, match arm, list item, default, template |
| [mix.cases.toml](mix.cases.toml) | mix | positive, 4 rows | `match` range patterns, a list's indexes, `0..infinity` with `break`, slicing by the same ends |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 2 rows | counting past `Int`'s largest value, a slice step worked out as 0 |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | empty, one number, the largest Int |
| [edges-end-at-the-largest-value](edges-end-at-the-largest-value.kav) | edges | positive | A range that ends at its type's largest value prints with `..=`, as the end it leaves out wouldn't fit the type |
| [misuse-float-range](misuse-float-range.kav) | misuse | negative | A range counts whole numbers only, so a range of Floats is refused. |
| [misuse-float-range-type](misuse-float-range-type.kav) | misuse | negative | A range counts whole numbers only, so the type Range<Float> is refused |
| [misuse-a-line-starts-with-it](misuse-a-line-starts-with-it.kav) | misuse | negative | a line that starts with `..` is a syntax error |
| [recipes-page-of-items](recipes-page-of-items.kav) | recipes | positive | The item numbers on one page of results are a range from the page's first item. |
| [recipes-times-table](recipes-times-table.kav) | recipes | positive | a times table from two ranges |
| [recipes-countdown-and-an-empty-range](recipes-countdown-and-an-empty-range.kav) | recipes | positive | a countdown, and a range that holds nothing |
| [stages-step-worked-out-below-one](stages-step-worked-out-below-one.kav) | stages | failure | A slice of an endless range with a written step gives its numbers; the same slice with a step worked out to 0 while running panics. |
