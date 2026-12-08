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
| n/a | layout | | made by the tool from the cases above |

Every built-in type through a generic function, plain and with `inout`, is in [fn/forms-declare.matrix.toml](../fn/forms-declare.matrix.toml) and [fn/forms-declare-inout.matrix.toml](../fn/forms-declare-inout.matrix.toml) (form `generic fn`).

Already covered by the conformance tests, so not written again: [type-arguments-are-inferred-or-written](../../../conformance/03-functions/type-arguments-are-inferred-or-written.kav), [generic-functions-are-values](../../../conformance/03-functions/generic-functions-are-values.kav), [generic-functions-call-themselves](../../../conformance/03-functions/generic-functions-call-themselves.kav), [an-explicit-type-argument-must-fit-the-arguments](../../../conformance/03-functions/an-explicit-type-argument-must-fit-the-arguments.kav), and in [02-types](../../../conformance/02-types/README.md): [generics](../../../conformance/02-types/generics.kav), [a-type-argument-nothing-says-is-written-at-the-call](../../../conformance/02-types/a-type-argument-nothing-says-is-written-at-the-call.kav), [a-generic-call-whose-types-grow-is-an-error](../../../conformance/02-types/a-generic-call-whose-types-grow-is-an-error.kav), [interface-bounds-check-built-in-types](../../../conformance/02-types/interface-bounds-check-built-in-types.kav), [number-bounds-do-arithmetic](../../../conformance/02-types/number-bounds-do-arithmetic.kav), [a-fraction-needs-floating](../../../conformance/02-types/a-fraction-needs-floating.kav), [one-type-parameter-is-one-type](../../../conformance/02-types/one-type-parameter-is-one-type.kav), [lambdas-keep-type-parameters](../../../conformance/02-types/lambdas-keep-type-parameters.kav) and [a-functions-number-parameter-has-one-value](../../../conformance/02-types/a-functions-number-parameter-has-one-value.kav).
