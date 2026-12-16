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
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 9 rows | a hook given a literal, a `const`, a changed `let`, a call, a field, an `if`, a `match`, a template, a named argument |
| [inputs-keys.cases.toml](inputs-keys.cases.toml) | inputs | positive, 5 rows | keys from an `Int`, a `String`, each worked out, a field: the same key keeps its id at one place |
| [types.matrix.toml](types.matrix.toml) | types | positive; matrix, pairwise | a hook written for every type of values.toml, and a generic one, giving the value and its id |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 6 rows | a hook in a hook (`outer * 1_000_003 + n`), an unmarked function and a method that become hooks, a hook in an `if` condition, a `match` value, a `for` list |
| [nest-a-hook-in-an-argument](nest-a-hook-in-an-argument.kav) | nest | positive | the hook in the argument is numbered first |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 4 rows | a hook's result then `upper`, `split` and `len`, `ends_with`, `map` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | places numbered in written order, one place run by two callers, one key twice in a loop, the id kept in a `const` for a lambda |
| n/a | fails | | a hook's rules are checked when compiling (3.11), and its ids come from the program's text, so a hook adds no failure while running; its refused places are the `places` and `misuse` cases |
| [mix-keys-and-places.cases.toml](mix-keys-and-places.cases.toml) | mix | positive, 13 rows | keyed calls in an `if` in a `for`, `match` arms with a guard, a `catch` handler, after an early `return`, right of `??`, a `while`, an `if let`, a labeled loop; a generic hook with a bound, a default, a dict literal, a record field, a block |
| [mix-called-in-a-test-block](mix-called-in-a-test-block.kav) | mix | positive | a test block calls a hook in its straight-line code, numbered after `main`'s call |
| [misuse-a-key-does-not-help.cases.toml](misuse-a-key-does-not-help.cases.toml) | misuse | negative, 4 rows | without a key after an early `fail`; with a key in a `require`, an `example`, a parameter's default |
| [misuse-in-a-list-literal.cases.toml](misuse-in-a-list-literal.cases.toml) | misuse | negative, 2 rows | without a key in a list literal's `if` item and `for` item |
| n/a | layout | | made by the tool from the cases above |
| n/a | stages | | where a hook may be called is checked when compiling, and its ids come from the program's text, the same at every stage and in both engines (3.11) |

Ids with a key are XXH64 hashes, so the cases compare them rather than print them.

Already covered by the conformance tests, so not written again: the places refused in [a-hook-cant-be-called-under-if](../../../conformance/03-functions/a-hook-cant-be-called-under-if.kav), [a-hook-cant-be-called-in-a-loop](../../../conformance/03-functions/a-hook-cant-be-called-in-a-loop.kav), [a-hook-cant-be-called-in-a-match-arm](../../../conformance/03-functions/a-hook-cant-be-called-in-a-match-arm.kav), [a-hook-cant-be-called-in-a-lambda](../../../conformance/03-functions/a-hook-cant-be-called-in-a-lambda.kav), [a-hook-cant-be-called-in-a-catch-handler](../../../conformance/03-functions/a-hook-cant-be-called-in-a-catch-handler.kav), [a-hook-cant-be-called-after-an-early-return](../../../conformance/03-functions/a-hook-cant-be-called-after-an-early-return.kav) and [a-hook-cant-be-called-on-the-right-of-and-or](../../../conformance/03-functions/a-hook-cant-be-called-on-the-right-of-and-or.kav); the places allowed in [a-hook-may-be-called-in-an-ifs-condition](../../../conformance/03-functions/a-hook-may-be-called-in-an-ifs-condition.kav); ids in [a-hooks-caller-gets-an-id-at-each-place](../../../conformance/03-functions/a-hooks-caller-gets-an-id-at-each-place.kav), [a-hook-in-a-hook-combines-the-ids](../../../conformance/03-functions/a-hook-in-a-hook-combines-the-ids.kav) and [a-keys-id-is-the-xxhash-of-the-id-and-the-key](../../../conformance/03-functions/a-keys-id-is-the-xxhash-of-the-id-and-the-key.kav); and [a-hook-isnt-a-function-value](../../../conformance/03-functions/a-hook-isnt-a-function-value.kav), [a-key-is-only-for-a-hooks-call](../../../conformance/03-functions/a-key-is-only-for-a-hooks-call.kav), [a-hooks-key-is-an-int-or-a-string](../../../conformance/03-functions/a-hooks-key-is-an-int-or-a-string.kav) and [site-id-is-only-for-a-hooks-body](../../../conformance/03-functions/site-id-is-only-for-a-hooks-body.kav).
