# 2. Types: `if` and `for` inside list literals

Conformance tests for the `if` and `for` items of a list literal, in spec section [2.2 Collections](../../../docs/spec/02-types/02-collections.md). Part of the [02-types](README.md) list; format: [../README.md](../README.md).

| Spec | Test | Rule | Expects |
|---|---|---|---|
| 2.2 | [list-items-come-in-order.kav](list-items-come-in-order.kav) | A list literal may hold `if` and `for` items among its plain ones; the items come in the order written. | runs |
| 2.2 | [a-list-if-without-else-gives-no-item.kav](a-list-if-without-else-gives-no-item.kav) | An `if` inside a list literal with no `else` gives no item when its condition is false. | runs |
| 2.2 | [a-list-if-let-gives-the-value-inside.kav](a-list-if-let-gives-the-value-inside.kav) | An `if let` inside a list literal gives its item only when the optional holds a value. | runs |
| 2.2 | [a-list-for-may-hold-a-for.kav](a-list-for-may-hold-a-for.kav) | The last line of a list literal's `for` body may be an `if` or a `for` again. | runs |
| 2.2 | [a-list-for-body-runs-its-lines-first.kav](a-list-for-body-runs-its-lines-first.kav) | A list literal's `for` body is a block: its lines run in order each round, and its last line is the item. | runs |
| 2.2 | [a-list-item-of-another-type-is-an-error.kav](a-list-item-of-another-type-is-an-error.kav) | Each item an `if` or `for` gives has the list's item type. | compile error |
| 2.2 | [break-cannot-leave-a-list-for.kav](break-cannot-leave-a-list-for.kav) | `break` and `continue` can't leave a list literal's `for`. | compile error |
