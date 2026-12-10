# std.log.histogram

`log.histogram(name: String, value: Float, attributes: {String: String} = {}, bounds: [Float] = …)`: how the values of `name` spread. Without `bounds`, OpenTelemetry's default buckets for milliseconds; `bounds` must be in strictly increasing order, no bound twice (a `require`). A series' first value sets its bounds. Spec [14.12](../../../../docs/spec/14-standard-library/12-log.md#metrics).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-request-time](basic-a-request-time.kav) | basic | positive | one value |
| n/a | forms | | one way to write it; `bounds:` and `attributes:` are in `inputs` |
| n/a | layout | | made by the tool from other cases |
| [inputs-bounds-and-attributes](inputs-bounds-and-attributes.kav) | inputs | positive | bounds for seconds, attributes |
| n/a | types | | `value` is always a `Float` |
| [nest-a-measured-time](nest-a-measured-time.kav) | nest | positive | a conversion inside the call |
| n/a | chain | | it gives nothing |
| [places-inside-a-lambda](places-inside-a-lambda.kav) | places | positive | in a lambda given to `for_each` |
| [mix-inside-a-span](mix-inside-a-span.kav) | mix | positive | inside a span, with both named arguments |
| [mix-bounds-from-a-module-constant](mix-bounds-from-a-module-constant.kav) | mix | positive | bounds from a module constant, attributes from records |
| [edges-one-bound-and-zero](edges-one-bound-and-zero.kav) | edges | positive | one bound, `0.0`, a value past the last bound |
| [misuse-one-bound-not-a-list](misuse-one-bound-not-a-list.kav) | misuse | negative | one bound not in a list |
| [fails-bounds-out-of-order](fails-bounds-out-of-order.kav) | fails | failure | a bound smaller than the one before |
| [fails-a-bound-written-twice](fails-a-bound-written-twice.kav) | fails | failure | a bound equal to the one before |
| [recipes-time-each-route](recipes-time-each-route.kav) | recipes | positive | one series per route pattern |
| [recipes-query-seconds-with-own-bounds](recipes-query-seconds-with-own-bounds.kav) | recipes | positive | query times in seconds with their own `bounds` |
| [recipes-request-body-sizes](recipes-request-body-sizes.kav) | recipes | positive | body sizes in bytes, the median and the largest |
| n/a | stages | | its `require` orders the bounds; it doesn't compare a parameter with a number, so 7.7 doesn't refuse known bounds while compiling, and every stage panics as `fails` shows |

Decreasing bounds after good ones: conformance [log-histogram-bounds-must-increase](../../../conformance/14-standard-library/log-histogram-bounds-must-increase.kav).
