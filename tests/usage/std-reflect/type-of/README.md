# std.reflect.type_of

`reflect.type_of(x) -> Type`: `x`'s type: `t.kind`, a `reflect.Kind`, and `t.name`, the whole type as code writes it. A `Type` prints as its name and compares with a type name. An interface value gives the type it holds. Spec [14.32](../../../../docs/spec/14-standard-library/32-reflect.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-whole-number](basic-a-whole-number.kav) | basic | positive | `Int` |
| n/a | forms | | one way to write it: `reflect.type_of(x)` |
| n/a | layout | | made by the tool from other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 9 rows | each kind of literal and value |
| [types-a-list-in-generic-code](types-a-list-in-generic-code.kav) | types | positive | a list in a generic function is `[Int]`; more generic code and inline unions: conformance below |
| [nest-in-a-match](nest-in-a-match.kav) | nest | positive | matched on its kind |
| [chain-name-then-upper](chain-name-then-upper.kav) | chain | positive | `name`, then `upper` |
| [places-inside-a-lambda](places-inside-a-lambda.kav) | places | positive | in a lambda, over interface values |
| [mix-compare-with-a-type-name](mix-compare-with-a-type-name.kav) | mix | positive | `==` and `!=` with a type's name |
| [mix-a-generic-function-counts-into-a-dict](mix-a-generic-function-counts-into-a-dict.kav) | mix | positive | in a generic function bound to `Number`, its names counted into a dict in a `for` loop |
| [edges-optionals-and-wide-numbers](edges-optionals-and-wide-numbers.kav) | edges | positive | `none`, an empty list, `Int<bits: 128>` |
| [misuse-without-use](misuse-without-use.kav) | misuse | negative | no `use std.reflect` |
| n/a | fails | | it never fails |
| [recipes-count-shapes-by-type](recipes-count-shapes-by-type.kav) | recipes | positive | shapes counted by the type they hold |
| [recipes-sql-columns-from-sample-values](recipes-sql-columns-from-sample-values.kav) | recipes | positive | SQL column types from sample values |
| [recipes-same-shape-before-merging](recipes-same-shape-before-merging.kav) | recipes | positive | two values' types compared by name |
| n/a | stages | | known while compiling, except for interface values, inline unions and `Unknown`, worked out while running; both give the same answer at every stage |

A record, a union's member, and generic code: conformance [type-of-gives-a-kind-and-a-name](../../../conformance/14-standard-library/type-of-gives-a-kind-and-a-name.kav), [type-of-an-inline-union-gives-its-member](../../../conformance/14-standard-library/type-of-an-inline-union-gives-its-member.kav), [type-of-in-generic-code-gives-the-calls-type](../../../conformance/14-standard-library/type-of-in-generic-code-gives-the-calls-type.kav).
