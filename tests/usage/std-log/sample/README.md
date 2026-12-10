# std.log.sample

`log.sample<E>(every: n) -> LogSampler<E>`: a sampler with `debug`, `info`, `warn` and `error` for events of type `E` only. It counts its calls, at every level together, and writes the first, then each `n`th after it; `n` is 1 or more (a `require`). Copies share the count. Spec [14.12](../../../../docs/spec/14-standard-library/12-log.md#sampling).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-one-in-two](basic-one-in-two.kav) | basic | positive | every 2 |
| n/a | forms | | one way to write it: `log.sample<E>(every: n)` |
| n/a | layout | | made by the tool from other cases |
| [inputs-every-from-a-variable](inputs-every-from-a-variable.kav) | inputs | positive | `every` from a variable |
| n/a | types | | `E` is any type that implements `LogEvent`; another type is in `misuse` |
| [nest-a-copy-in-a-helper](nest-a-copy-in-a-helper.kav) | nest | positive | a copy given to a helper |
| [chain-a-new-sampler-writes-its-first](chain-a-new-sampler-writes-its-first.kav) | chain | positive | a level method called at once |
| [places-inside-a-lambda](places-inside-a-lambda.kav) | places | positive | used in a lambda |
| [mix-calls-below-the-level-still-count](mix-calls-below-the-level-still-count.kav) | mix | positive | with `level = "warn"` |
| [mix-tasks-share-the-count](mix-tasks-share-the-count.kav) | mix | positive | copies given to two spawned tasks count together |
| [mix-an-optional-sampler-field](mix-an-optional-sampler-field.kav) | mix | positive | an optional field called with `?.` |
| [mix-a-level-chosen-by-a-guard](mix-a-level-chosen-by-a-guard.kav) | mix | positive | levels chosen by `match` guards count together |
| [edges-every-one](edges-every-one.kav) | edges | positive | `every: 1` |
| [misuse-a-type-that-isnt-an-event](misuse-a-type-that-isnt-an-event.kav) | misuse | negative | `String` for `E` |
| [fails-every-below-one](fails-every-below-one.kav) | fails | failure | a negative `every` |
| [recipes-a-busy-poll-loop](recipes-a-busy-poll-loop.kav) | recipes | positive | one empty poll in five |
| [recipes-progress-of-a-long-import](recipes-progress-of-a-long-import.kav) | recipes | positive | one progress event in every hundred rows |
| [recipes-one-sampler-for-two-workers](recipes-one-sampler-for-two-workers.kav) | recipes | positive | two workers share one sampler's count |
| [stages-a-known-every-of-zero](stages-a-known-every-of-zero.kav) | stages | negative | a known `every: 0` is refused while compiling (7.7); worked out, it panics |

Levels counted together, `every: 0`, copies, another event type: conformance [log-sample-writes-one-in-every](../../../conformance/14-standard-library/log-sample-writes-one-in-every.kav), [log-sample-every-must-be-positive](../../../conformance/14-standard-library/log-sample-every-must-be-positive.kav), [log-sample-copies-share-the-count](../../../conformance/14-standard-library/log-sample-copies-share-the-count.kav), [log-sample-takes-only-its-event-type](../../../conformance/14-standard-library/log-sample-takes-only-its-event-type.kav).
