# argument-order

Everything is worked out once, left to right, as it is written: a call's arguments, named ones too, then the defaults left out, in the parameters' order; a method's value before its arguments; an operator's left operand before its right; the items of a list, tuple, dict or template. `and`, `or` and `??` work out their right side only when it is needed. So code that prints does it in the order it reads, in the interpreter and in native code. Spec [3.10](../../../../docs/spec/03-functions.md#310-the-order-things-are-worked-out-in).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-list-items-in-order](basic-list-items-in-order.kav) | basic | positive | a list literal's items, left to right |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 12 rows | positional, named in reverse, defaults last, nested calls, an operator, a method's value, list, tuple, dict and template parts, `or` and `and` |
| [forms-method-function-operator-record](forms-method-function-operator-record.kav) | forms | positive | a method's value before its argument, a call's arguments, an operator's sides, a record's fields written in another order than declared |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 8 rows | each argument a call, a method on a call, a field of a call, an item with a called key, arithmetic, an `if`, a template, a block |
| [types.cases.toml](types.cases.toml) | types | positive, values.toml rows | an argument of each built-in type, then an `Int` one |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 7 rows | calls three deep, in a list, a record, a record with fields reversed, method arguments, dicts in a list, a tuple |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 3 rows | number, list and text methods: each value before its method's argument |
| [places-spawn-arguments](places-spawn-arguments.kav) | places | positive | a spawned call's arguments, before the task starts |
| [mix-try-stops-later-arguments](mix-try-stops-later-arguments.kav) | mix | positive | a `try` that fails in an argument stops the rest |
| [fails-panic-stops-later-arguments](fails-panic-stops-later-arguments.kav) | fails | failure | a panic in the first argument; the second is never worked out |
| [recipes-questions-asked-in-order](recipes-questions-asked-in-order.kav) | recipes | positive | questions asked inside a call, in the order written, not the parameters' order |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 8 rows | only defaults, the second written and the first defaulted, a function from an expression, `and`, `or` and `??` that skip their right, ten arguments, one |
| n/a | misuse | | the order is a rule of running: no code is refused for it |
| [layout-over-lines.matrix.toml](layout-over-lines.matrix.toml) | layout | positive; matrix, pairwise | positional, named reversed, mixed and nested calls × every type × 7 layouts over lines: the order stays as written |
| n/a | stages | | the order is a rule of running, the same in the interpreter and in native code (3.10); nothing in it is worked out while compiling |

`inout` arguments are worked out with the others, in [conformance](../../../conformance/03-functions/an-inout-arguments-keys-are-worked-out-once.kav). Hook calls in a template are numbered in this order: [hooks/mix-two-calls-in-a-template](../hooks/mix-two-calls-in-a-template.kav).

Already covered by the conformance tests, so not written again: [arguments-are-worked-out-as-written](../../../conformance/03-functions/arguments-are-worked-out-as-written.kav), [operands-are-worked-out-left-to-right](../../../conformance/03-functions/operands-are-worked-out-left-to-right.kav), [a-functions-expression-comes-before-its-arguments](../../../conformance/03-functions/a-functions-expression-comes-before-its-arguments.kav), [record-fields-are-worked-out-as-written](../../../conformance/03-functions/record-fields-are-worked-out-as-written.kav), [a-places-keys-come-before-the-value](../../../conformance/03-functions/a-places-keys-come-before-the-value.kav), [a-changed-places-keys-are-worked-out-once](../../../conformance/03-functions/a-changed-places-keys-are-worked-out-once.kav), [a-prints-values-come-before-its-line](../../../conformance/03-functions/a-prints-values-come-before-its-line.kav) and the receiver-first cases for [numbers](../../../conformance/03-functions/a-number-methods-receiver-comes-before-its-argument.kav), [text](../../../conformance/03-functions/a-text-methods-receiver-comes-before-its-argument.kav), [lists](../../../conformance/03-functions/a-list-methods-receiver-comes-before-its-argument.kav) and [a program's own methods](../../../conformance/03-functions/an-own-methods-receiver-comes-before-its-argument.kav).
