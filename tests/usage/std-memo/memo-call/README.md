# std.memo.Memo.call

`m.call(props: P) -> R`: the kept result when `props` is the same as the last call's props; otherwise `f(props)`, which is kept for the next call. The same props are equal ones, as `==` says (1.8), at every depth; a function inside them is the same only when it is the same function value. One result is kept, the last one. A NaN never equals itself, so props holding one always run `f`. Spec [14.37](../../../../docs/spec/14-standard-library/37-memo.md).

Most cases print inside `f`, so the output shows each time it runs.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-same-props-kept](basic-same-props-kept.kav) | basic | positive | run once, then kept |
| [forms-named-props](forms-named-props.kav) | forms | positive | `props:` by name |
| n/a | layout | | made by the tool from other cases |
| [inputs-props-built-anew](inputs-props-built-anew.kav) | inputs | positive | a variable, then equal props built anew |
| [types.cases.toml](types.cases.toml) | types | positive, 7 rows | equal props of each kind of type: kept |
| [types-records.cases.toml](types-records.cases.toml) | types | positive, 2 rows | equal records, and lists of them, as props: kept |
| [types-changed.cases.toml](types-changed.cases.toml) | types | positive, 5 rows | props changed at some depth: run again |
| [types-changed-records.cases.toml](types-changed-records.cases.toml) | types | positive, 1 row | a record's nested field changed: run again |
| [nest-in-a-template](nest-in-a-template.kav) | nest | positive | inside a template |
| [chain-call-then-split](chain-call-then-split.kav) | chain | positive | its result split |
| [places-in-a-map-lambda](places-in-a-map-lambda.kav) | places | positive | inside `map`'s lambda, alternating props |
| [mix-a-frame-loop](mix-a-frame-loop.kav) | mix | positive | a `for` loop of frames |
| [mix-handlers-in-a-list](mix-handlers-in-a-list.kav) | mix | positive | named functions in a list of props |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | empty list, text and dict, `Int`'s largest, Devanagari, 0.0 |
| [edges-nan-always-runs](edges-nan-always-runs.kav) | edges | positive | NaN runs every time |
| [edges-back-to-earlier-props](edges-back-to-earlier-props.kav) | edges | positive | only the last result is kept |
| [edges-same-body-two-functions](edges-same-body-two-functions.kav) | edges | positive | two named functions with one body |
| [edges-lambdas-from-two-places](edges-lambdas-from-two-places.kav) | edges | positive | one lambda written in two places |
| [misuse-props-of-another-type](misuse-props-of-another-type.kav) | misuse | negative | a `String` for `Int` props |
| [misuse-props-compared-outside-memo](misuse-props-compared-outside-memo.kav) | misuse | negative | `==` on props holding a function, outside a memo |
| [fails-the-function-panics](fails-the-function-panics.kav) | fails | failure | `f` divides by zero |
| [recipes-rows-drawn-only-when-changed](recipes-rows-drawn-only-when-changed.kav) | recipes | positive | a memo for each row of a list |
| [recipes-cart-total-label](recipes-cart-total-label.kav) | recipes | positive | a total label drawn only when the cart changed |
| [recipes-status-bar-with-an-optional-user](recipes-status-bar-with-an-optional-user.kav) | recipes | positive | a status bar drawn again only on a change |
| n/a | stages | | props are compared while running; no stage changes it |

Already in the conformance tests: props built anew, a named function named twice, a lambda keeping nothing made twice (in a method too), a lambda keeping values made twice and a copy of one, and copies sharing what is kept ([tests/conformance/14-standard-library](../../../conformance/14-standard-library/README.md), `a-memo*.kav`).
