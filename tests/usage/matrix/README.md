# matrix

A matrix is a tensor of two dimensions, `Tensor<T, dims: 2>`, from `std.tensor` ([2.17](../../../docs/spec/02-types/17-matrices.md), [14.33](../../../docs/spec/14-standard-library/33-tensor/README.md)). It is made with `tensor.of_rows(rows)`, `zeros`, `ones`, `eye`, `full` or a `reshape`, read with `m[i, j]`, slices and `to_rows()`, and multiplied with `a @ b`. `T` is a number type, or `Bool` for a mask. The old `Matrix<T>` type and `std.matrix` are gone. These cases write `Tensor<T>`; `dims:` and `shape:` in a type are the `std-tensor` group's (`tensor/`). A tensor's own methods belong to the `std-tensor` group; this group checks the matrix as a type.

| Item or file | Category or dimension | Cases | About |
|---|---|---|---|
| [limits.cases.toml](limits.cases.toml) | limits | positive, rows from values | each whole-number type's smallest and largest value in one row |
| [limits-empty.cases.toml](limits-empty.cases.toml) | limits | positive, 4 rows | shapes with 0 rows or 0 columns, and 1 by 1 |
| [limits-past.cases.toml](limits-past.cases.toml) | limits | failure, 4 rows | products and items past Int8, UInt8 and Int |
| [literals.cases.toml](literals.cases.toml) | literals | positive, 9 rows | every way to make one, with its rows and shape |
| [literals-past.cases.toml](literals-past.cases.toml) | literals | failure, 3 rows | ragged rows, negative sizes |
| [literals-refused.cases.toml](literals-refused.cases.toml) | literals | negative, 3 rows | text items, `zeros<String>`, `eye<Bool>` |
| [declare.cases.toml](declare.cases.toml) | declare | positive, 6 rows | `let` and `const`, with and without `Tensor<Int>` |
| [convert.cases.toml](convert.cases.toml) | convert | positive, 14 rows | `Tensor<U>(m)`, `items`, `shape`, `reshape`, `map`, `get`, `item` |
| [ops.cases.toml](ops.cases.toml) | ops | positive, 27 rows | `@`, item by item, numbers, indexing, slices, sums by axis, masks |
| [ops-change.cases.toml](ops-change.cases.toml) | ops | positive, 9 rows | setting numbers, rows, columns, `+=`, `@=`, masks |
| [ops-panics.cases.toml](ops-panics.cases.toml) | ops | failure, 5 rows | sizes that don't fit, indexes out of range, `det` of a non-square matrix |
| [ops-refused.cases.toml](ops-refused.cases.toml) | ops | negative, 4 rows | Int and Float matrices mixed, `mean` and `det` of Ints |
| [ops-number-on-the-left](ops-number-on-the-left.kav) | ops | negative | `2.0 * m` |
| [ops-set-on-const](ops-set-on-const.kav) | ops | negative | setting a number of a `const` matrix |
| [shapes.matrix.toml](shapes.matrix.toml) | shapes | positive, matrix | number types × shape × nesting × let/const, pairwise; ragged rows are in literals-past |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 13 rows | returned and shown in a template, rows summed in `for`, its shape in `match` with a guard, a generic `Number` bound, a record field and method, `@` in `while`, `solve` with `try` and `catch`, tasks, dict values, a mask in `if`, an example, a `require` and a test block, printed inside a record |
| [conformance: the-matrix-type-is-gone](../../conformance/02-types/the-matrix-type-is-gone.kav) | declare | negative | `Matrix<T>` names `Tensor` |
| [conformance: std-matrix-is-gone](../../conformance/02-types/std-matrix-is-gone.kav) | declare | negative | `use std.matrix` names `std.tensor` |
| [conformance: tensor-index-set-changes-one-number](../../conformance/14-standard-library/tensor-index-set-changes-one-number.kav) | ops | positive | `m[i, j] = v` |
| [conformance: tensor-setting-a-slice-broadcasts](../../conformance/14-standard-library/tensor-setting-a-slice-broadcasts.kav) | ops | positive | setting a slice |
| [conformance: tensor-setting-a-slice-of-another-shape-panics](../../conformance/14-standard-library/tensor-setting-a-slice-of-another-shape-panics.kav) | ops | failure | a slice set from a misfit shape |
| [conformance: tensor-sum-along-an-axis](../../conformance/14-standard-library/tensor-sum-along-an-axis.kav) | ops | positive | sums by axis |
