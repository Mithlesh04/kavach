# 2. Types: `Unknown`

Conformance tests for spec section [2.23 Unknown](../../../docs/spec/02-types/23-unknown.md): one value of any type, used only after `is` or `match` checks its type. Part of the [02-types](README.md) list; format: [../README.md](../README.md).

| Spec | Test | Rule | Expects |
|---|---|---|---|
| 2.23 | [an-unknown-holds-any-value-checked-by-type.kav](an-unknown-holds-any-value-checked-by-type.kav) | An `Unknown` holds one value of any type, and a `match` on its type uses it. | runs |
| 2.23 | [an-unknown-keeps-the-whole-type-of-its-value.kav](an-unknown-keeps-the-whole-type-of-its-value.kav) | A value keeps its whole type in an `Unknown`: a list its item type, an `Int?` stays an `Int?`, even while it holds a number or `none`. | runs |
| 2.23 | [an-inline-union-goes-into-an-unknown-as-its-member.kav](an-inline-union-goes-into-an-unknown-as-its-member.kav) | An inline union's value goes into an `Unknown` as the member it holds. | runs |
| 2.23, 2.15 | [an-interface-value-goes-into-an-unknown-as-its-value.kav](an-interface-value-goes-into-an-unknown-as-its-value.kav) | An interface value goes into an `Unknown` as the value it holds, with that value's type. | runs |
| 2.23, 2.15, 14.32 | [a-generic-value-in-an-interface-goes-into-an-unknown-whole.kav](a-generic-value-in-an-interface-goes-into-an-unknown-whole.kav) | A generic type's value in an interface value goes into an `Unknown`, and answers `reflect.type_of`, with its whole type |
| 2.23, 2.7 | [an-optional-inline-union-goes-into-an-unknown-whole.kav](an-optional-inline-union-goes-into-an-unknown-whole.kav) | An optional inline union goes into an `Unknown` with its whole type, even while it holds a member or `none`. | runs |
| 2.23, 2.9 | [a-generic-value-goes-into-an-unknown-as-its-calls-type.kav](a-generic-value-goes-into-an-unknown-as-its-calls-type.kav) | Inside a generic function, a value whose type has a type parameter goes into an `Unknown` with the type each call gives it. | runs |
| 2.23, 2.9 | [a-generic-types-value-goes-into-an-unknown-as-its-type.kav](a-generic-types-value-goes-into-an-unknown-as-its-type.kav) | In a generic type's method, a value whose type has the type's parameter, or the method's, goes into an `Unknown` with the type each call gives it. | runs |
| 2.23, 2.21 | [a-generic-function-keeps-a-distinct-type-in-an-unknown.kav](a-generic-function-keeps-a-distinct-type-in-an-unknown.kav) | A generic function given a distinct type and the type it holds puts each into an `Unknown` with its own type, through other generic functions too. | runs |
| 2.23, 2.21 | [a-generic-method-keeps-a-distinct-type-in-an-unknown.kav](a-generic-method-keeps-a-distinct-type-in-an-unknown.kav) | A generic type's method given a distinct type and the type it holds puts each into an `Unknown` with its own type. | runs |
| 2.23 | [a-value-with-no-type-yet-is-not-an-unknown.kav](a-value-with-no-type-yet-is-not-an-unknown.kav) | A value with no type yet, such as `[]` alone, can't go into an `Unknown`: give it its type first. | compile error |
| 2.23 | [an-unknown-is-never-inferred.kav](an-unknown-is-never-inferred.kav) | `Unknown` is never inferred: branches of different types are still a compile error. | compile error |
| 2.23 | [a-list-of-int-is-not-a-list-of-unknown.kav](a-list-of-int-is-not-a-list-of-unknown.kav) | An `[Int]` fits `Unknown` as one value, but isn't an `[Unknown]`. | compile error |
| 2.23 | [a-list-literal-fits-a-list-of-unknown.kav](a-list-literal-fits-a-list-of-unknown.kav) | A list literal written where `[Unknown]` is expected fits item by item, each item keeping its type. | runs |
| 2.23 | [an-unknown-fits-no-other-type.kav](an-unknown-fits-no-other-type.kav) | An `Unknown` doesn't fit where another type is expected; the help line says to check its type first. | compile error |
| 2.23 | [unknowns-compare-by-type-and-value.kav](unknowns-compare-by-type-and-value.kav) | `==` on an `Unknown` is true when both hold the same type and equal values; the other side may be any value. | runs |
| 2.23 | [unknown-equality-never-converts.kav](unknown-equality-never-converts.kav) | Equality of `Unknown`s never converts: one holding `1` is not equal to one holding `1.0`. | runs |
| 2.23 | [an-unknown-prints-as-its-value.kav](an-unknown-prints-as-its-value.kav) | An `Unknown` prints as the value it holds: with `print`, in a template, and with `String(x)`. | runs |
| 2.23, 14.32 | [type-of-an-unknown-gives-the-type-it-holds.kav](type-of-an-unknown-gives-the-type-it-holds.kav) | `reflect.type_of` of an `Unknown` gives the type of the value it holds. | runs |
| 2.23 | [a-method-on-an-unknown-is-a-compile-error.kav](a-method-on-an-unknown-is-a-compile-error.kav) | Calling a method on an `Unknown` is a compile error whose help line says to check its type first. | compile error |
| 2.23 | [an-unknown-is-used-only-after-a-check.kav](an-unknown-is-used-only-after-a-check.kav) | A field, an index, an operator, a call, a `for` and a conversion on an `Unknown` are compile errors until its type is checked. | compile error |
| 2.23 | [is-narrows-an-unknown.kav](is-narrows-an-unknown.kav) | Inside `if x is T`, an `Unknown` named `x` is a `T`; several types joined by `|` make it that inline union. | runs |
| 2.23 | [a-check-on-an-unknown-is-exact.kav](a-check-on-an-unknown-is-exact.kav) | A check on an `Unknown` compares with the whole type the value went in with: an `[Int]` is not an `[Int32]`, an `Int?` not an `Int`. | runs |
| 2.23, 2.9 | [a-check-on-an-unknown-takes-a-type-parameter.kav](a-check-on-an-unknown-takes-a-type-parameter.kav) | Inside a generic function, `x is T` on an `Unknown`, `x is [T]` and an arm `v: T =>` check for the type the running call gives `T`, through other generic functions too. | runs |
| 2.23, 3.4 | [a-check-on-an-unknown-keeps-a-functions-limit.kav](a-check-on-an-unknown-keeps-a-functions-limit.kav) | A function in an `Unknown` keeps its type, `uses` part included, so a check never widens what it may use. | runs |
| 2.23 | [else-does-not-narrow-an-unknown.kav](else-does-not-narrow-an-unknown.kav) | `else` doesn't narrow an `Unknown`: it is still an `Unknown` there. | compile error |
| 2.23 | [an-unknown-is-not-checked-against-an-interface-yet.kav](an-unknown-is-not-checked-against-an-interface-yet.kav) | Checking an `Unknown` against an interface is a compile error for now. | compile error |
| 2.23 | [a-variant-check-on-an-unknown-is-an-error.kav](a-variant-check-on-an-unknown-is-an-error.kav) | `x is Shape.Circle` on an `Unknown` is a compile error: check `x is Shape` first. | compile error |
| 2.23, 4.3 | [a-match-on-an-unknown-takes-type-arms.kav](a-match-on-an-unknown-takes-type-arms.kav) | A `match` on an `Unknown` takes type arms, with or without a guard, and a `_ =>` arm. | runs |
| 2.23 | [a-match-on-an-unknown-needs-a-wildcard-arm.kav](a-match-on-an-unknown-needs-a-wildcard-arm.kav) | A `match` on an `Unknown` needs a `_ =>` arm, as any type may be inside. | compile error |
| 2.23 | [a-value-pattern-on-an-unknown-is-an-error.kav](a-value-pattern-on-an-unknown-is-an-error.kav) | A pattern other than a type arm, such as `42`, is a compile error on an `Unknown`: take the type first. | compile error |
| 2.23 | [an-unknown-can-be-a-dict-key.kav](an-unknown-can-be-a-dict-key.kav) | An `Unknown` may be a dict's key; keys are equal as `==` says, so `1` and `1.0` are two keys. | runs |
| 2.23, 8.7 | [a-secret-stays-secret-in-an-unknown.kav](a-secret-stays-secret-in-an-unknown.kav) | An `Unknown` made from a secret is secret, and so is what a check takes out of it. | compile error |
| 2.23, 8.7 | [a-secret-field-is-hidden-inside-an-unknown.kav](a-secret-field-is-hidden-inside-an-unknown.kav) | A record with a `secret` field prints that field as `<secret>` from inside an `Unknown` too. | runs |
| 2.23, 2.12 | [json-writes-what-an-unknown-holds.kav](json-writes-what-an-unknown-holds.kav) | `json.stringify` writes the value an `Unknown` holds, as it writes that value. | runs |
| 2.23, 2.12 | [json-does-not-decode-into-an-unknown.kav](json-does-not-decode-into-an-unknown.kav) | Decoding JSON into a type that holds an `Unknown` is a compile error whose help says to use `Json`. | compile error |
| 2.23 | [unknown-is-not-a-member-of-an-inline-union.kav](unknown-is-not-a-member-of-an-inline-union.kav) | `Unknown` is not a member of an inline union: it holds every type already. | compile error |
| 2.23, 2.7 | [an-optional-unknown-may-be-none.kav](an-optional-unknown-may-be-none.kav) | `Unknown?` is an optional `Unknown`: `none`, or an `Unknown`. | runs |
| 2.23 | [an-unknown-is-passed-as-it-is.kav](an-unknown-is-passed-as-it-is.kav) | An `Unknown` given where one is expected is passed as it is, never an `Unknown` inside an `Unknown`. | runs |
| 2.23 | [unknown-implements-no-interface.kav](unknown-implements-no-interface.kav) | `Unknown` implements no interface, so it doesn't meet a type parameter's bound. | compile error |
| 2.23 | [a-type-parameter-takes-an-unknown.kav](a-type-parameter-takes-an-unknown.kav) | A type parameter without a bound takes `Unknown`: a `Box<Unknown>` holds any value. | runs |
