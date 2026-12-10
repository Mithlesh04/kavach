# std.log.gauge

`log.gauge(name: String, value: Float, attributes: {String: String} = {})`: the latest `value` of `name`, such as a queue's length. Spec [14.12](../../../../docs/spec/14-standard-library/12-log.md#metrics).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-queue-length](basic-a-queue-length.kav) | basic | positive | one value |
| n/a | forms | | one way to write it; `attributes:` is in `inputs` |
| n/a | layout | | made by the tool from other cases |
| [inputs-a-converted-length](inputs-a-converted-length.kav) | inputs | positive | a converted length, attributes |
| n/a | types | | `value` is always a `Float`; an `Int` is in `misuse` |
| [nest-in-a-function-called-in-a-loop](nest-in-a-function-called-in-a-loop.kav) | nest | positive | in a helper called in a loop |
| n/a | chain | | it gives nothing |
| [places-inside-a-lambda](places-inside-a-lambda.kav) | places | positive | in a lambda given to `for_each` |
| [mix-one-series-for-each-queue](mix-one-series-for-each-queue.kav) | mix | positive | a series per record in a `for` loop |
| [mix-an-example-line](mix-an-example-line.kav) | mix | positive | in a function with an `example` line |
| [mix-a-while-loop](mix-a-while-loop.kav) | mix | positive | in a `while` loop |
| [edges-special-floats](edges-special-floats.kav) | edges | positive | negative, `0.0`, `-0.0` |
| [misuse-an-int-variable](misuse-an-int-variable.kav) | misuse | negative | an `Int` |
| n/a | fails | | the spec gives `gauge` no `require` |
| [recipes-report-memory-in-use](recipes-report-memory-in-use.kav) | recipes | positive | how full a cache is |
| [recipes-a-draining-queue](recipes-a-draining-queue.kav) | recipes | positive | the queue's length after each order taken |
| [recipes-room-temperatures](recipes-room-temperatures.kav) | recipes | positive | a temperature per room, then the mean and the warmest |
| n/a | stages | | the spec gives `gauge` no `require`, so a known value is never refused while compiling |
