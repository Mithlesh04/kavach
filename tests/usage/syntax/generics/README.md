# generics

`fn first<T>(items: [T]) -> T?` is a generic function: `T` stands for any type, worked out from the arguments and from where the result goes, or written at the call (`first<String>(…)`). A bound limits it: `<T: Comparable>`, `<T: Number>`, `<T: Floating>`. A function may also take numbers, `<n: Int>`. Each generic function is compiled once for each type it is called with. This item covers generic functions; generic types are the type families' cases. Spec [2.9](../../../../docs/spec/02-types/09-generics.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-repeat-twice](basic-repeat-twice.kav) | basic | positive | one generic function called with a String and an Int |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 6 rows | one or two type parameters, a type written at the call, an interface bound, a number bound, a number parameter |
| [forms-print-an-unbounded-type](forms-print-an-unbounded-type.kav) | forms | positive | a `T` with no bound printed and put in a template |
| [places.cases.toml](places.cases.toml) | places | positive, 6 rows | a module constant, a lambda, a task, a loop, another generic function, a method |
| [mix-generic-with-a-lambda](mix-generic-with-a-lambda.kav) | mix | positive | a parameter `fn(T) -> T` given a lambda |
| [misuse-bound-not-met-by-a-record](misuse-bound-not-met-by-a-record.kav) | misuse | negative | a record that doesn't implement `Comparable` |
| [misuse-method-on-an-unbounded-type](misuse-method-on-an-unbounded-type.kav) | misuse | negative | a method on a `T` with no bound: `no-method` |
| [recipes-count-matching](recipes-count-matching.kav) | recipes | positive | a generic `count_where` |
| [stages-test-fills-in-built-in-types](stages-test-fills-in-built-in-types.kav) | stages | positive; failure under test | right for main's one-item list; `kavach test` fills `T` with `Int` and `String` and finds the bug |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 10 rows | `T` from a list literal, a `const`, a call, a typed list, written at the call, where the result goes, a function type, lists of records, lists and optionals |
| [types.matrix.toml](types.matrix.toml) | types | positive; matrix, pairwise | every type of values.toml through `same<T>`, `same<Type>(…)`, a list of `T`, `Box<T>` with a method, a pair of two type parameters |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 6 rows | a box in a box, calls in calls, a box of a list of boxes, of an optional, a dict of boxes, printed |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 6 rows | a generic result then `??` and `upper`, `len`, another generic, `map` and `+`, `?.`, `sort` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 8 rows | a type written when nothing says it, an empty list, `T` a function, `T` an optional, swapped parameters calling itself, a `Number` sum at `Int8`'s largest and of no items, an unbounded `T` in a template |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 3 rows | overflow of `Int8` and `UInt8` and a division by zero in `T: Number` code |
| [forms-floating-bound](forms-floating-bound.kav) | forms | positive | `T: Floating` calls `math.sqrt` on a `Float32` and gives a `Float32` |
| [forms-method-bound-with-where](forms-method-bound-with-where.kav) | forms | positive | a method with `where T: Floating` beside one every number type has |
| [forms-text-of-a-number.cases.toml](forms-text-of-a-number.cases.toml) | forms | positive, 6 rows | `x.text(places:, thousands:)` on a `T: Number`: Int, Int8, UInt64, Float, Float32, Decimal |
| [mix-text-in-a-price-list](mix-text-in-a-price-list.kav) | mix | positive | one generic function lines up Decimal prices and Int counts |
| [inputs-number-parameter-from-a-literal](inputs-number-parameter-from-a-literal.kav) | inputs | positive | `n` of `dot<n: Int>` from a list literal's length |
| [misuse-whole-literals-for-a-floating-method](misuse-whole-literals-for-a-floating-method.kav) | misuse | negative | `Pair(a: 1, b: 2).mean()`: a whole literal given for a type parameter is an Int |
| [misuse-text-without-the-number-bound.cases.toml](misuse-text-without-the-number-bound.cases.toml) | misuse | negative, 2 rows | `text` on a `T` with no bound, or only `Comparable` |
| [layout.matrix.toml](layout.matrix.toml) | layout | positive; matrix, pairwise | 1, 2 and 4 type parameters × every type × 9 layouts: breaks after `,` and comments in the declaration's `<…>`; breaks before `<`, after `<`, before `>` and comments in a call inside `print( … )` |
| [layout-call-breaks-refused.cases.toml](layout-call-breaks-refused.cases.toml) | layout | negative, 2 rows | a generic call at the start of a statement broken after `<` or before `>` |

Every built-in type through a generic function, plain and with `inout`, is in [fn/forms-declare.matrix.toml](../fn/forms-declare.matrix.toml) and [fn/forms-declare-inout.matrix.toml](../fn/forms-declare-inout.matrix.toml) (form `generic fn`).

Already covered by the conformance tests, so not written again: [type-arguments-are-inferred-or-written](../../../conformance/03-functions/type-arguments-are-inferred-or-written.kav), [generic-functions-are-values](../../../conformance/03-functions/generic-functions-are-values.kav), [generic-functions-call-themselves](../../../conformance/03-functions/generic-functions-call-themselves.kav), [an-explicit-type-argument-must-fit-the-arguments](../../../conformance/03-functions/an-explicit-type-argument-must-fit-the-arguments.kav), and in [02-types](../../../conformance/02-types/README.md): [generics](../../../conformance/02-types/generics.kav), [a-type-argument-nothing-says-is-written-at-the-call](../../../conformance/02-types/a-type-argument-nothing-says-is-written-at-the-call.kav), [a-generic-call-whose-types-grow-is-an-error](../../../conformance/02-types/a-generic-call-whose-types-grow-is-an-error.kav), [interface-bounds-check-built-in-types](../../../conformance/02-types/interface-bounds-check-built-in-types.kav), [number-bounds-do-arithmetic](../../../conformance/02-types/number-bounds-do-arithmetic.kav), [a-fraction-needs-floating](../../../conformance/02-types/a-fraction-needs-floating.kav), [one-type-parameter-is-one-type](../../../conformance/02-types/one-type-parameter-is-one-type.kav), [lambdas-keep-type-parameters](../../../conformance/02-types/lambdas-keep-type-parameters.kav) and [a-functions-number-parameter-has-one-value](../../../conformance/02-types/a-functions-number-parameter-has-one-value.kav).
