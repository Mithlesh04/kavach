# interface.implements

A type promises an interface's methods with `type T: I { … }` or `extend T: I { … }`, and keeps the promise or the program doesn't compile. Its values then fit an interface value `I` and a bound `T: I`. See spec [2.8](../../../../docs/spec/02-types/08-interfaces.md) and [2.15](../../../../docs/spec/02-types/15-interface-values.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-two-methods](basic-two-methods.kav) | basic | positive | Two methods, used through the interface |
| [forms-generic-bound](forms-generic-bound.kav) | forms | positive | A bound `T: Describe` |
| [forms-several-interfaces](forms-several-interfaces.kav) | forms | positive | `type Tea: Describe, Priced` |
| [conformance: generic-interface-values](../../../conformance/02-types/generic-interface-values.kav) | forms | conformance | `Getter<Int>`: already a conformance test, linked, not copied |
| [conformance: built-in-types-implement-with-extend](../../../conformance/02-types/built-in-types-implement-with-extend.kav) | forms | conformance | `extend Int: Describe`: already a conformance test, linked, not copied |
| n/a | layout | | Made by the tool from the other cases |
| [inputs-literal-variable-and-call](inputs-literal-variable-and-call.kav) | inputs | positive | A literal, a variable and a call's result as the interface value |
| n/a | types | | The types that implement it are in [../declare.cases.toml](../declare.cases.toml) |
| [nest-in-a-sum](nest-in-a-sum.kav) | nest | positive | Two method calls added in a template |
| [chain-describe-then-join](chain-describe-then-join.kav) | chain | positive | `map`, `upper` and `join` after the method |
| [places-values-of-a-dict](places-values-of-a-dict.kav) | places | positive | A dict of interface values in a `for` loop |
| [conformance: interface-values-dispatch-at-run-time](../../../conformance/02-types/interface-values-dispatch-at-run-time.kav) | places | conformance | A parameter and a list: already a conformance test, linked, not copied |
| [mix-display-inside-a-list](mix-display-inside-a-list.kav) | mix | positive | `Display` inside a list and a template |
| [mix-generic-bound-gives-an-optional](mix-generic-bound-gives-an-optional.kav) | mix | positive | A generic bound, a lambda, and `?.` with `??` on the optional it gives |
| [mix-record-field-matched-by-type](mix-record-field-matched-by-type.kav) | mix | positive | An interface value as a record's field, matched by type with a guard |
| [mix-failing-method-through-try](mix-failing-method-through-try.kav) | mix | positive | A method that can fail, with `try` through interface values and `catch` |
| [mix-module-constant-and-example](mix-module-constant-and-example.kav) | mix | positive | Interface values in a module constant, with an `example` line |
| [mix-display-bound-with-a-named-default](mix-display-bound-with-a-named-default.kav) | mix | positive | A `Display` bound, with a named argument's default |
| [edges-empty-and-zero](edges-empty-and-zero.kav) | edges | positive | An empty list, and a value whose method gives 0 |
| [misuse-promise-not-kept](misuse-promise-not-kept.kav) | misuse | negative | A method left out |
| [misuse-bound-not-met](misuse-bound-not-met.kav) | misuse | negative | A bound not met |
| [conformance: interfaces-are-explicit](../../../conformance/02-types/interfaces-are-explicit.kav) | misuse | conformance | Having the methods isn't enough: already a conformance test, linked, not copied |
| [conformance: interfaces-need-every-method](../../../conformance/02-types/interfaces-need-every-method.kav) | misuse | conformance | Already a conformance test, linked, not copied |
| [conformance: interface-methods-keep-types](../../../conformance/02-types/interface-methods-keep-types.kav) | misuse | conformance | Already a conformance test, linked, not copied |
| [conformance: interface-methods-keep-inout](../../../conformance/02-types/interface-methods-keep-inout.kav) | misuse | conformance | Already a conformance test, linked, not copied |
| [conformance: interface-methods-take-as-many-values](../../../conformance/02-types/interface-methods-take-as-many-values.kav) | misuse | conformance | Already a conformance test, linked, not copied |
| [conformance: interface-methods-list-their-uses](../../../conformance/02-types/interface-methods-list-their-uses.kav) | misuse | conformance | Already a conformance test, linked, not copied |
| [conformance: interface-values-have-only-the-interfaces-methods](../../../conformance/02-types/interface-values-have-only-the-interfaces-methods.kav) | misuse | conformance | Already a conformance test, linked, not copied |
| [fails-panic-inside-a-method](fails-panic-inside-a-method.kav) | fails | failure | An index past the end inside the method panics |
| [conformance: interface-methods-can-fail](../../../conformance/02-types/interface-methods-can-fail.kav) | fails | conformance | An error through an interface value: already a conformance test, linked, not copied |
| [recipes-notify-by-channel](recipes-notify-by-channel.kav) | recipes | positive | One message sent by email and by SMS |
| [recipes-area-of-mixed-shapes](recipes-area-of-mixed-shapes.kav) | recipes | positive | shapes of two types in one list, by their interface |
| [recipes-discount-rules](recipes-discount-rules.kav) | recipes | positive | discount rules behind one interface, and a generic bound |
| [stages-known-or-checked-while-running](stages-known-or-checked-while-running.kav) | stages | warning | `is` answered while compiling on a known type, checked while running on an interface value |
