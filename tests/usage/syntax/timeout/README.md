# timeout

`.timeout(d)` gives any call, and the waits `task.wait()`, `receive.take()` and `send.put(v)`, a time limit `d`, a `Duration`. It gives `T ! Error`: the call's value or error, or `timed out after <ms> ms` once `d` has passed. On any other call, `x.timeout(d)` is `(spawn x within d).wait()`. Spec [9.6](../../../../docs/spec/09-concurrency/06-timeouts-and-cancellation.md#96-timeouts-and-cancellation).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-call-ends-in-time](basic-call-ends-in-time.kav) | basic | positive | a call that ends in time gives its value |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 5 rows | a call, a wait, a take, a method call; the limit as a name or a sum |
| n/a | layout | | made by the tool |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 8 rows | the limit as seconds, ms, a `const`, a `let`, a whole-number expression with a unit, a call, a difference, a product |
| [inputs-order](inputs-order.kav) | inputs | positive | the limit is worked out first, then the arguments |
| [types.matrix.toml](types.matrix.toml) | types | positive; matrix, pairwise | a call giving every type from values.toml, passed on with `try` or caught |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 6 rows | inside a call given a limit, in an argument of one, in `map`'s lambda, in a spawned block, on the wait of a task given `within`, in a `match` arm |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 4 rows | the value then methods, the last call of a chain given the limit, a default then a method |
| [places-in-a-retry-loop](places-in-a-retry-loop.kav) | places | positive | a longer limit each round |
| [mix-with-match-on-take](mix-with-match-on-take.kav) | mix | positive | a timed-out take falls back to `Taken.Closed` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | a day-long limit, a call that gives nothing, a limit in seconds reported in ms, a type's own `timeout` method |
| [misuse-inside-an-update](misuse-inside-an-update.kav) | misuse | negative | a time limit is a wait, refused inside `update` |
| [fails-passes-the-calls-own-error](fails-passes-the-calls-own-error.kav) | fails | failure | the call's own error comes out |
| [recipes-exchange-rate-or-try-later](recipes-exchange-rate-or-try-later.kav) | recipes | positive | a slow lookup is reported, the rest go on |
| [stages-stuck-call-at-every-core-count.matrix.toml](stages-stuck-call-at-every-core-count.matrix.toml) | stages | positive, matrix | a call that spins, or waits for a `cores` or `thread` task that spins, stopped in run and build, on 1, 2 and all cores |
| [mix-nested-chain-kinds-caught.matrix.toml](mix-nested-chain-kinds-caught.matrix.toml) | mix | positive; matrix, full | a three-deep chain of functions, recursion, closures, lambdas, methods, a generic function or function values × the limit around the outermost call, the middle call, the leaf call or the wait in the leaf: the caller that catches and those above go on |
| [mix-nested-chain-kinds-passed-up.matrix.toml](mix-nested-chain-kinds-passed-up.matrix.toml) | mix | positive; matrix, full | the same chains and places, with `try` at every level: only main catches, and no level prints after its call |
| [mix-nested-chain-two-deep.cases.toml](mix-nested-chain-two-deep.cases.toml) | mix | positive, 8 rows | main, outer and the leaf: the limit at each level, caught or passed up; two limits, inner or outer shorter; equal limits passed up |
| [mix-nested-chain-five-deep.cases.toml](mix-nested-chain-five-deep.cases.toml) | mix | positive, 10 rows | five functions deep: the limit on each call, caught there or passed up some levels; two limits, inner or outer shorter; every call limited |
| [mix-nested-tasks-cancelled-with-the-cut.cases.toml](mix-nested-tasks-cancelled-with-the-cut.cases.toml) | mix | positive, 5 rows | a task the limited call started, two calls down, the parent cancelled or cut by `within` while the inner limit waits, the inner limit shorter: each task's `drop` runs |
| [mix-nested-select-after-in-a-limited-call.cases.toml](mix-nested-select-after-in-a-limited-call.cases.toml) | mix | positive, 3 rows | a `select` with `after` inside a call given `.timeout`: `after` sooner, the limit sooner, `after 0.ms` |
| [mix-nested-optional-default.cases.toml](mix-nested-optional-default.cases.toml) | mix | positive, 2 rows | a call giving an optional: the limit caught as `none` or passed up with `try`, then `??` |
| [mix-nested-wait-reached-inside-an-update](mix-nested-wait-reached-inside-an-update.kav) | mix | failure | a `.timeout` one call down from `update`'s function panics |
| [mix-nested-refused.cases.toml](mix-nested-refused.cases.toml) | mix | negative, 5 rows | one call down: the error not handled, `try` where nothing may fail, a bare number, text or a float as the limit |
| [edges-nested-limits-of-zero-and-a-million-days.cases.toml](edges-nested-limits-of-zero-and-a-million-days.cases.toml) | edges | positive, 7 rows | inside a limited task: `0.ms` on a ready take, an empty take, a put with room, a full put, a second wait, a wait that never ends; a million days on a take |
| [recipes-retry-a-hanging-lookup](recipes-retry-a-hanging-lookup.kav) | recipes | positive | a lookup retried with the same limit until it answers |

Already in the conformance tests ([tests/conformance/09-concurrency](../../../conformance/09-concurrency/README.md)): `timeouts-end-a-wait` (wait, take and put running out), `a-time-limit-on-any-call-stops-its-work`, `a-time-limit-on-a-call-runs-its-cleanup`, `a-time-limit-is-refused-on-a-call-that-changes-a-place`, `a-type-keeps-its-own-timeout-method`.
