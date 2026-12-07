# hooks

`hook fn use_label(name: String) -> String` marks a hook: a function that keeps something for the place it is called from. Each place gets a stable id, which the hook reads with `site_id()`, and the compiler checks that the call runs every time the code around it runs: never in a branch, a loop, a lambda or a `spawn`, unless the call has a key. A function or method that calls a hook is one too. Spec [3.11](../../../../docs/spec/03-functions.md#311-hooks), [decision 0161](../../../../docs/decisions/0161-hooks-marked-and-checked.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-label-with-its-id](basic-label-with-its-id.kav) | basic | positive | the first place has id 1 |
| [forms-pub-generic-hook](forms-pub-generic-hook.kav) | forms | positive | `pub hook fn` with a type parameter |
| [places-refused.cases.toml](places-refused.cases.toml) | places | negative, 6 rows | `spawn` (with a key too), a `while` condition, an `if let` branch, a `require`, a parameter's default |
| [mix-two-calls-in-a-template](mix-two-calls-in-a-template.kav) | mix | positive | two places in one text template |
| [misuse-hook-mark-on-a-method](misuse-hook-mark-on-a-method.kav) | misuse | negative | `hook` written on a method |
| [misuse-main-marked-hook](misuse-main-marked-hook.kav) | misuse | negative | `hook fn main` |
| [recipes-one-slot-per-row](recipes-one-slot-per-row.kav) | recipes | positive | one keyed slot per row name |
| n/a | layout | | made by the tool from the cases above |
| n/a | stages | | where a hook may be called is checked when compiling, and its ids come from the program's text, the same at every stage and in both engines (3.11) |

Ids with a key are XXH64 hashes, so the cases compare them rather than print them.

Already covered by the conformance tests, so not written again: the places refused in [a-hook-cant-be-called-under-if](../../../conformance/03-functions/a-hook-cant-be-called-under-if.kav), [a-hook-cant-be-called-in-a-loop](../../../conformance/03-functions/a-hook-cant-be-called-in-a-loop.kav), [a-hook-cant-be-called-in-a-match-arm](../../../conformance/03-functions/a-hook-cant-be-called-in-a-match-arm.kav), [a-hook-cant-be-called-in-a-lambda](../../../conformance/03-functions/a-hook-cant-be-called-in-a-lambda.kav), [a-hook-cant-be-called-in-a-catch-handler](../../../conformance/03-functions/a-hook-cant-be-called-in-a-catch-handler.kav), [a-hook-cant-be-called-after-an-early-return](../../../conformance/03-functions/a-hook-cant-be-called-after-an-early-return.kav) and [a-hook-cant-be-called-on-the-right-of-and-or](../../../conformance/03-functions/a-hook-cant-be-called-on-the-right-of-and-or.kav); the places allowed in [a-hook-may-be-called-in-an-ifs-condition](../../../conformance/03-functions/a-hook-may-be-called-in-an-ifs-condition.kav); ids in [a-hooks-caller-gets-an-id-at-each-place](../../../conformance/03-functions/a-hooks-caller-gets-an-id-at-each-place.kav), [a-hook-in-a-hook-combines-the-ids](../../../conformance/03-functions/a-hook-in-a-hook-combines-the-ids.kav) and [a-keys-id-is-the-xxhash-of-the-id-and-the-key](../../../conformance/03-functions/a-keys-id-is-the-xxhash-of-the-id-and-the-key.kav); and [a-hook-isnt-a-function-value](../../../conformance/03-functions/a-hook-isnt-a-function-value.kav), [a-key-is-only-for-a-hooks-call](../../../conformance/03-functions/a-key-is-only-for-a-hooks-call.kav), [a-hooks-key-is-an-int-or-a-string](../../../conformance/03-functions/a-hooks-key-is-an-int-or-a-string.kav) and [site-id-is-only-for-a-hooks-body](../../../conformance/03-functions/site-id-is-only-for-a-hooks-body.kav).
