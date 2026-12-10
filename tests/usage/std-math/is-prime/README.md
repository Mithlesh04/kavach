# std.math.is_prime

`math.is_prime(n)` says whether the `Int` `n` is a prime number ([14.5](../../../../docs/spec/14-standard-library/05-math.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-small-prime](basic-small-prime.kav) | basic | positive | 97 is prime |
| [conformance: math-module](../../../conformance/14-standard-library/math-module.kav) | basic | conformance | already a conformance test, linked, not copied |
| n/a | forms |  | one argument, written one way; only `abs`, `min`, `max` and `clamp` have a method form too |
| n/a | layout |  | made by the tool from the other cases |
| [inputs-list-items](inputs-list-items.kav) | inputs | positive | each item in a filter's lambda |
| n/a | types |  | takes and gives `Int` only; another type is misuse |
| [nest-in-condition](nest-in-condition.kav) | nest | positive | inside `and` |
| [chain-count](chain-count.kav) | chain | positive | counted over a range |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | in a module constant |
| [mix-for-loop.cases.toml](../mix-for-loop.cases.toml) | mix | positive, 1 row | in an `if` inside a `for` loop |
| [mix-int-fail-catch.cases.toml](../mix-int-fail-catch.cases.toml) | mix | positive, 1 row | the row `is-prime`: in a `! Error` function that fails before a contract would break, caught with a fallback |
| [mix-int-spawn-wait.cases.toml](../mix-int-spawn-wait.cases.toml) | mix | positive, 1 row | the row `is-prime`: in two spawned tasks, waited for in order |
| [mix-int-module-constant-example.cases.toml](../mix-int-module-constant-example.cases.toml) | mix | positive, 1 row | the row `is-prime`: in a function with `require` and an `example` that reads a module constant |
| [mix-int-lambda-closure.cases.toml](../mix-int-lambda-closure.cases.toml) | mix | positive, 1 row | the row `is-prime`: in a lambda that keeps a copy of a local, given to `map` |
| [mix-int-while-break.cases.toml](../mix-int-while-break.cases.toml) | mix | positive, 1 row | the row `is-prime`: the test of an `if` in a `while` loop that ends with `break` |
| [mix-int-record-dict.cases.toml](../mix-int-record-dict.cases.toml) | mix | positive, 1 row | the row `is-prime`: in a record's method, its results stored in a dict |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | 3, 4, 25, the largest prime below 2^63, the Int ends |
| [conformance: math-is-prime-at-the-edges](../../../conformance/14-standard-library/math-is-prime-at-the-edges.kav) | edges | conformance | already a conformance test, linked, not copied |
| [misuse-float-argument](misuse-float-argument.kav) | misuse | negative | a Float argument |
| n/a | fails |  | the spec names no input that fails |
| [recipes-next-prime](recipes-next-prime.kav) | recipes | positive | a hash table's size is the first prime at or above the size asked for |
| [recipes-hash-table-size](recipes-hash-table-size.kav) | recipes | positive | a prime-sized hash table |
| [recipes-twin-primes](recipes-twin-primes.kav) | recipes | positive | twin primes below 100 |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
