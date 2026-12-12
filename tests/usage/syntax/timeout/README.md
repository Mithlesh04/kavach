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

Already in the conformance tests ([tests/conformance/09-concurrency](../../../conformance/09-concurrency/README.md)): `timeouts-end-a-wait` (wait, take and put running out), `a-time-limit-on-any-call-stops-its-work`, `a-time-limit-on-a-call-runs-its-cleanup`, `a-time-limit-is-refused-on-a-call-that-changes-a-place`, `a-type-keeps-its-own-timeout-method`.
