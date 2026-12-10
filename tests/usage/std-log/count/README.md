# std.log.count

`log.count(name: String, n: Int, attributes: {String: String} = {})`: a sum, `n` added to the counter `name`; `n` is 0 or more (a `require`). Metrics go to the collector `[log.otlp]` names, and without one are kept nowhere. Spec [14.12](../../../../docs/spec/14-standard-library/12-log.md#metrics).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-count-an-order](basic-count-an-order.kav) | basic | positive | one counter |
| n/a | forms | | one way to write it; `attributes:` is in `inputs` |
| n/a | layout | | made by the tool from other cases |
| [inputs-attributes-and-a-variable](inputs-attributes-and-a-variable.kav) | inputs | positive | a variable, attributes in either order |
| n/a | types | | `n` is always an `Int`; a `Float` is in `misuse` |
| [nest-in-a-loop](nest-in-a-loop.kav) | nest | positive | in a loop, an `if` in the attributes |
| n/a | chain | | it gives nothing |
| [places-in-a-spawned-task](places-in-a-spawned-task.kav) | places | positive | in a spawned task |
| [mix-inside-a-span](mix-inside-a-span.kav) | mix | positive | inside a span |
| [mix-a-test-block](mix-a-test-block.kav) | mix | positive | in a function a `test` block checks |
| [mix-skipped-rows-in-a-catch](mix-skipped-rows-in-a-catch.kav) | mix | positive | in a `catch` handler that goes on with `continue` |
| [edges-zero-and-a-large-number](edges-zero-and-a-large-number.kav) | edges | positive | 0 and the largest `Int` |
| [misuse-a-float-for-a-count](misuse-a-float-for-a-count.kav) | misuse | negative | a `Float` |
| [fails-a-negative-number-from-a-difference](fails-a-negative-number-from-a-difference.kav) | fails | failure | a negative `n` breaks the `require` |
| [recipes-items-sold-by-region](recipes-items-sold-by-region.kav) | recipes | positive | one series per region |
| [recipes-failed-logins-by-reason](recipes-failed-logins-by-reason.kav) | recipes | positive | failed logins counted per reason |
| [recipes-bytes-uploaded](recipes-bytes-uploaded.kav) | recipes | positive | bytes counted, negative sizes refused first |
| [stages-a-known-negative-number](stages-a-known-negative-number.kav) | stages | negative | a known `-1` is refused while compiling (7.7); worked out, it panics |

No capability, and a negative number after good ones: conformance [log-metrics-and-spans-need-no-capability](../../../conformance/14-standard-library/log-metrics-and-spans-need-no-capability.kav), [log-count-takes-no-negative-number](../../../conformance/14-standard-library/log-count-takes-no-negative-number.kav).
