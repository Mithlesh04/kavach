# std.memo.new

`memo.new(f: fn(P) -> R) -> Memo<P, R>`: a memo of `f` that keeps nothing yet. `f` may do anything a function may, `uses` and all, but it can't fail. A `Memo` holds a `Shared` (6.2), so its copies share what is kept, and a module constant can't hold one (1.13). Spec [14.37](../../../../docs/spec/14-standard-library/37-memo.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-named-function](basic-a-named-function.kav) | basic | positive | a memo of a named function |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 3 rows | a named function, `f:`, a lambda that calls one |
| n/a | layout | | made by the tool from other cases |
| [inputs-a-function-from-a-call](inputs-a-function-from-a-call.kav) | inputs | positive | a function a call gave |
| [types.cases.toml](types.cases.toml) | types | positive, 6 rows | props and results of many types |
| [types-records.cases.toml](types-records.cases.toml) | types | positive, 2 rows | a record as the props or the result |
| [nest-in-a-record-field](nest-in-a-record-field.kav) | nest | positive | made inside a constructor, kept in a `memo.Memo<P, R>` field |
| [chain-new-then-call](chain-new-then-call.kav) | chain | positive | made and called in one chain |
| [places-passed-to-a-task](places-passed-to-a-task.kav) | places | positive | given to a spawned task: what is kept is shared |
| n/a | mix | | [places-passed-to-a-task](places-passed-to-a-task.kav) mixes it with `spawn` |
| n/a | edges | | it takes one function; the edges are of the props, in [memo-call](../memo-call/README.md) |
| [misuse-a-module-constant](misuse-a-module-constant.kav) | misuse | negative | a memo in a module constant |
| [misuse-a-function-that-can-fail](misuse-a-function-that-can-fail.kav) | misuse | negative | `f` with `!` |
| [misuse-two-parameters](misuse-two-parameters.kav) | misuse | negative | `f` of two parameters |
| [misuse-two-memos-compared](misuse-two-memos-compared.kav) | misuse | negative | `==` on two memos |
| n/a | fails | | making a memo runs nothing, so nothing fails |
| [recipes-tax-table-for-the-country](recipes-tax-table-for-the-country.kav) | recipes | positive | a tax table built only when the country changes |
| [recipes-parts-of-a-screen](recipes-parts-of-a-screen.kav) | recipes | positive | a memo for each part of a screen |
| [recipes-markdown-preview-on-each-key](recipes-markdown-preview-on-each-key.kav) | recipes | positive | a preview rendered only when the text changed |
| n/a | stages | | a memo is made while running; no stage changes it |

Copies sharing what is kept: conformance [a-memos-copies-share-what-is-kept](../../../conformance/14-standard-library/a-memos-copies-share-what-is-kept.kav).
