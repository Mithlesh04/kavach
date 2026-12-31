# 2. Types: generics

Conformance tests for spec section [2.9 Generics](../../../docs/spec/02-types/09-generics.md): functions and types with type and number parameters. Part of the [02-types](README.md) list; format: [../README.md](../README.md).

| Spec | Test | Rule | Expects |
|---|---|---|---|
| 2.9 | [a-number-in-a-type-has-a-name.kav](a-number-in-a-type-has-a-name.kav) | A number in a type without its name is a compile error that shows the name. | compile error |
| 2.9 | [a-conversion-into-a-limit-needs-try.kav](a-conversion-into-a-limit-needs-try.kav) | `List<Int, max: 2>(xs)` without `try` or `catch` is a compile error. | compile error |
| 2.9 | [try-into-a-limit-fails-with-a-size-error.kav](try-into-a-limit-fails-with-a-size-error.kav) | `try List<Int, max: 2>(xs)` fails with a `SizeError` when `xs` doesn't fit; one that fits keeps the limit. | runs |
| 2.9 | [two-numbers-make-two-types.kav](two-numbers-make-two-types.kav) | A type given where the same type with other numbers is expected is a compile error. | compile error |
| 2.9 | [a-type-takes-number-parameters.kav](a-type-takes-number-parameters.kav) | A program's own type may take numbers, named after its types; inside, a number parameter is a constant `Int`. | runs |
| 2.9 | [number-arguments-are-named-in-any-order.kav](number-arguments-are-named-in-any-order.kav) | Number arguments go by name, in any order: the names count, not the order. | runs |
| 2.9 | [a-number-argument-without-its-name-is-an-error.kav](a-number-argument-without-its-name-is-an-error.kav) | `Grid<Float, 2, 3>` is a compile error that shows `width: 2, height: 3`. | compile error |
| 2.9 | [a-type-argument-with-a-name-is-an-error.kav](a-type-argument-with-a-name-is-an-error.kav) | A type argument written with a name is a compile error. | compile error |
| 2.9 | [a-missing-number-argument-is-an-error.kav](a-missing-number-argument-is-an-error.kav) | A number parameter with no default must be given where the type is written. | compile error |
| 2.9 | [a-number-parameter-may-have-a-default.kav](a-number-parameter-may-have-a-default.kav) | A number parameter may have a default, used when it isn't given. | runs |
| 2.9 | [a-number-argument-known-only-while-running-is-an-error.kav](a-number-argument-known-only-while-running-is-an-error.kav) | A number argument is a literal, a constant or a number parameter; a variable is a compile error. | compile error |
| 2.9 | [a-number-argument-may-be-a-constant.kav](a-number-argument-may-be-a-constant.kav) | A constant worked out while compiling may be a number argument. | runs |
| 2.9 | [a-functions-number-parameter-is-worked-out.kav](a-functions-number-parameter-is-worked-out.kav) | A function's number parameter is worked out from its arguments, and is a constant inside. | runs |
| 2.9 | [a-functions-number-parameter-has-one-value.kav](a-functions-number-parameter-has-one-value.kav) | Arguments that give a number parameter two values are a compile error. | compile error |
| 2.9 | [a-functions-number-parameter-written-at-the-call.kav](a-functions-number-parameter-written-at-the-call.kav) | A number parameter nothing shows is written at the call, with its name. | runs |
| 2.9 | [generic-type-methods-know-their-type-arguments.kav](generic-type-methods-know-their-type-arguments.kav) | Inside a generic type's methods, its type parameter is the type the value was made with, so `json.decode<I>` decodes into it. | runs |
| 2.9 | [generics.kav](generics.kav) | Functions and types can be generic. | runs |
| 2.9, 2.5 | [methods-have-type-parameters.kav](methods-have-type-parameters.kav) | A method may have type parameters of its own, like a function, and each call fills them in. | runs |
| 2.9, 3.3 | [lambdas-keep-type-parameters.kav](lambdas-keep-type-parameters.kav) | A lambda made inside a generic function keeps that call's type arguments wherever it is called later. | runs |
| 2.9, 2.12 | [generic-methods-know-their-type-arguments.kav](generic-methods-know-their-type-arguments.kav) | A generic method runs with the type arguments of its call, written or inferred, as a generic function does. | runs |
| 2.9, 3.4 | [type-arguments-come-through-function-arguments.kav](type-arguments-come-through-function-arguments.kav) | A type parameter shown only by a function-typed argument is found from that function's type. | runs |
| 2.9 | [generic-types-have-methods.kav](generic-types-have-methods.kav) | Methods of a generic type work for every type argument. | runs |
| 2.9 | [number-bounds-do-arithmetic.kav](number-bounds-do-arithmetic.kav) | `T: Number` and `T: Floating` let generic code do arithmetic, use literals and `T(x)`, and call `std.math` on `T`; each type it is used with gets its own copy. | runs |
| 2.9 | [a-number-bound-takes-only-numbers.kav](a-number-bound-takes-only-numbers.kav) | A type given for a parameter with a number bound must be a number type; for `Floating`, `Float` or `Float32`. | compile error |
| 2.9 | [a-fraction-needs-floating.kav](a-fraction-needs-floating.kav) | A literal with a fraction is a `T` only when `T` is `Floating`. | compile error |
| 2.9 | [a-method-can-add-a-bound.kav](a-method-can-add-a-bound.kav) | A method may add a bound to its type's parameter with `where`; a bare float literal becomes a `Float` there. | runs |
| 2.9 | [a-method-bound-must-be-met.kav](a-method-bound-must-be-met.kav) | Calling a method whose `where` bound isn't met is a compile error. | compile error |
| 2.9 | [a-type-argument-nothing-fills-is-an-error.kav](a-type-argument-nothing-fills-is-an-error.kav) | A type argument no field holds and nothing else fixes must be written: `Box(raw: text)` alone is a compile error. | compile error |
| 2.9 | [a-type-argument-nothing-says-is-written-at-the-call.kav](a-type-argument-nothing-says-is-written-at-the-call.kav) | A generic function's type argument that nothing works out must be written at the call: `print(zero())` is a compile error. | compile error |
| 2.9 | [a-function-value-has-its-type-arguments.kav](a-function-value-has-its-type-arguments.kav) | A generic function used as a value needs something that says its type arguments: with nothing to say one, it is a compile error. | compile error |
| 2.9 | [a-number-is-not-a-type-argument.kav](a-number-is-not-a-type-argument.kav) | A number written as a call's type argument, where a type goes, is a compile error. | compile error |
| 2.9 | [a-generic-type-in-a-signature-has-its-arguments.kav](a-generic-type-in-a-signature-has-its-arguments.kav) | A generic type in a signature is written with its type arguments: `fn launder(p: Pair)` is a compile error. | compile error |
| 2.9 | [a-generic-type-takes-its-number-of-type-arguments.kav](a-generic-type-takes-its-number-of-type-arguments.kav) | A generic type is written with as many type arguments as it has parameters. | compile error |
| 2.9 | [a-generic-types-bound-must-be-met.kav](a-generic-types-bound-must-be-met.kav) | A generic type's bound must be met by the type it is made with: a record that doesn't implement `Comparable` can't fill `T: Comparable`. | compile error |
| 2.9 | [a-generic-types-interface-bound-must-be-met.kav](a-generic-types-interface-bound-must-be-met.kav) | A generic type's interface bound must be met by the type it is made with: `Int` doesn't implement `Describe`, so it can't fill `T: Describe`. | compile error |
| 2.9, 2.10 | [a-written-generic-type-meets-its-interface-bound.kav](a-written-generic-type-meets-its-interface-bound.kav) | A generic type written with its arguments must meet its interface bounds, in a signature as anywhere. | compile error |
| 2.9 | [a-written-type-meets-its-number-bound.kav](a-written-type-meets-its-number-bound.kav) | A generic type's number bound holds wherever the type is written: in a signature, a field's type or a variable's type, and for a type parameter given there. | compile error |
| 2.9 | [a-type-parameter-given-to-a-bounded-type-needs-the-bound.kav](a-type-parameter-given-to-a-bounded-type-needs-the-bound.kav) | A type parameter given to a generic type with an interface bound must have that bound itself. | compile error |
| 2.9 | [a-generic-types-interface-bound-can-be-used.kav](a-generic-types-interface-bound-can-be-used.kav) | Inside a generic type, a type parameter with an interface bound has that interface's methods. | runs |
| 2.9 | [a-generic-call-whose-types-grow-is-an-error.kav](a-generic-call-whose-types-grow-is-an-error.kav) | A generic function that calls itself with a type made from its own type parameter, as `[T]` for `T`, is a compile error: its copies would never end. | compile error |
| 2.9 | [generic-calls-that-grow-through-each-other-are-an-error.kav](generic-calls-that-grow-through-each-other-are-an-error.kav) | Generic functions that call each other in a circle are a compile error when a call on the circle gives a type made from a type parameter. | compile error |
| 2.9 | [generic-calls-whose-types-dont-grow-run.kav](generic-calls-whose-types-dont-grow-run.kav) | A generic function may call itself, directly or through others, with its own type parameters, in any order, or with types written out. | runs |
| 2.9 | [a-number-bound-is-floating-not-float.kav](a-number-bound-is-floating-not-float.kav) | A bound is an interface: `Float` is a type, so `<T: Float>` is an error, and the bound for floating-point numbers is `Floating`. | compile error |
| 2.9 | [a-where-bound-is-a-number-bound.kav](a-where-bound-is-a-number-bound.kav) | A method's `where` bound is `Number`, `Floating` or an operator's interface; another interface there is an error. | compile error |
| 2.9 | [where-is-only-on-a-method.kav](where-is-only-on-a-method.kav) | Only a method of a generic type has `where`; a function writes its bounds in `<T: …>`. | compile error |
| 2.9 | [one-type-parameter-is-one-type.kav](one-type-parameter-is-one-type.kav) | Every use of a type parameter in one call is the same type: `same(1, "one")` finds no `T`. | compile error |
| 2.9 | [a-type-parameter-is-not-a-value.kav](a-type-parameter-is-not-a-value.kav) | A type parameter names a type, not a value: using it as a value is a compile error. | compile error |
| 2.9 | [an-interface-bound-is-met-by-a-type-parameters-bounds.kav](an-interface-bound-is-met-by-a-type-parameters-bounds.kav) | A type parameter meets an interface bound only when its own bounds include that interface. | compile error |
| 2.9 | [an-interface-bound-is-checked-once-the-type-is-known.kav](an-interface-bound-is-checked-once-the-type-is-known.kav) | An interface bound on a type not known yet is checked once it is known: a lambda's parameter that turns out an `Int` doesn't meet `Describe`. | compile error |
| 2.9 | [where-is-a-name-elsewhere.kav](where-is-a-name-elsewhere.kav) | `where` is a keyword only after a method's result type: elsewhere it may be a name. | runs |
| 2.9 | [whole-number-overflow-panics-in-generic-code.kav](whole-number-overflow-panics-in-generic-code.kav) | Whole-number overflow panics in generic code as it does elsewhere. | panic |
| 2.9 | [generic-code-may-print-any-type.kav](generic-code-may-print-any-type.kav) | Generic code may print a value of a type parameter with no bound. | runs |
| 2.9 | [a-method-on-an-unbounded-type-parameter-is-an-error.kav](a-method-on-an-unbounded-type-parameter-is-an-error.kav) | A type parameter with no bound has no methods. | compile error |
| 2.9 | [a-number-that-differs-is-dropped-where-values-meet.kav](a-number-that-differs-is-dropped-where-values-meet.kav) | Where values meet whose types differ only in a collection's own number, the result has no number there. | runs |
| 2.9 | [an-equal-number-is-kept-where-values-meet.kav](an-equal-number-is-kept-where-values-meet.kav) | Where values meet whose types have the same collection's own number, the result keeps it. | runs |
| 2.9 | [a-number-one-value-lacks-is-dropped.kav](a-number-one-value-lacks-is-dropped.kav) | A collection's own number that one of the values meeting doesn't have is dropped. | compile error |
| 2.9 | [a-number-types-numbers-are-not-dropped.kav](a-number-types-numbers-are-not-dropped.kav) | `Int<range: …>`, `Int<bits: n>` and `Decimal<…>` types that differ don't meet in one literal. | compile error |
| 2.9 | [a-call-keeps-the-size-its-function-gives.kav](a-call-keeps-the-size-its-function-gives.kav) | The type a call works out from a function it is given has that function's fixed size: `texts.map(digest)` is a list of `Bytes<len: 2>`. | runs |
| 2.9 | [generic-functions-work-out-types-through-built-in-ones.kav](generic-functions-work-out-types-through-built-in-ones.kav) | A generic function's type arguments are worked out from its arguments through every built-in generic type: a `Task`, a channel's ends, a stream, a `Weak`, a ring, a frozen value, an anonymous record, and an interface's arguments. | runs |
| 2.9 | [generic-codes-numbers-are-in-its-type-however-it-is-reached.kav](generic-codes-numbers-are-in-its-type-however-it-is-reached.kav) | A number written in generic code is a `T` however the code is reached: by a call, as a function value, through an interface, or as the default of a field. | runs |
| 2.9, 14.2 | [a-generic-number-has-text.kav](a-generic-number-has-text.kav) | `x.text(places:, thousands:)` may be called on a `T: Number`. | runs |
| 2.9 | [a-let-tuple-keeps-no-number-of-its-parts.kav](a-let-tuple-keeps-no-number-of-its-parts.kav) | A `let` with no written type, set to a tuple, takes each part's type without the collection's own number, as it may change. | runs |
