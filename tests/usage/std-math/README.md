# std-math

Usage cases for `std.math`, the math functions and constants ([14.5](../../../docs/spec/14-standard-library/05-math.md)). Every case brings the module in with `use std.math` and calls through its name: `math.sqrt(x)`. One folder per function or constant; its README lists the cases and links the conformance tests that already cover it.

Results the spec doesn't give to the last bit (most of `sin` to `gamma`, which are within one unit in the last place) are checked with `x.near(y)` (14.2) against the exact mathematical value. Exact functions and the spec's own examples print their results.

| Item or file | Category or dimension | Cases | About |
|---|---|---|---|
| [forms-named-arguments.cases.toml](forms-named-arguments.cases.toml) | forms | 8 rows | functions of several arguments called with their names |
| [types-generic-floating.cases.toml](types-generic-floating.cases.toml) | types | 23 rows | float functions in code generic over `Floating`, for `Float` and `Float32` |
| [places-module-constant.cases.toml](places-module-constant.cases.toml) | places | 31 rows | a function or constant working out a module constant |
| [mix-for-loop.cases.toml](mix-for-loop.cases.toml) | mix | 31 rows | a function in an `if` inside a `for` loop |
| [stages-known.cases.toml](stages-known.cases.toml) | stages | 5 rows | a contract broken by values known while compiling: a compile error (7.7) |
| [stages-running.cases.toml](stages-running.cases.toml) | stages | 5 rows | the same values through parameters: a panic |
| [stages-same.cases.toml](stages-same.cases.toml) | stages | 52 rows | a module constant and a value worked out while running agree |
| [mix-match-guard.cases.toml](mix-match-guard.cases.toml) | mix | 46 rows | a float function's result matched by arms with guards |
| [mix-while-break.cases.toml](mix-while-break.cases.toml) | mix | 46 rows | a float function tested in a `while` loop that ends with `break` |
| [mix-fail-try-catch.cases.toml](mix-fail-try-catch.cases.toml) | mix | 10 rows | a NaN or infinite result as an error, with `fail`, `try` and `catch` |
| [mix-optional-field.cases.toml](mix-optional-field.cases.toml) | mix | 45 rows | a float function on a record's optional field, with `if let` and `??` |
| [mix-lambda-closure.cases.toml](mix-lambda-closure.cases.toml) | mix | 45 rows | a float function in a lambda that keeps a copy of a local |
| [mix-record-method.cases.toml](mix-record-method.cases.toml) | mix | 45 rows | a float function in a record's method, over a frozen list |
| [mix-named-defaults.cases.toml](mix-named-defaults.cases.toml) | mix | 45 rows | a float function in a function with defaults, called with named arguments |
| [mix-dict-of-tuples.cases.toml](mix-dict-of-tuples.cases.toml) | mix | 45 rows | a float function's results as tuples in a dict, printed whole |
| [mix-union-payload.cases.toml](mix-union-payload.cases.toml) | mix | 45 rows | a float function on a union variant's field, in a `match` arm |
| [mix-spawn-wait.cases.toml](mix-spawn-wait.cases.toml) | mix | 45 rows | a float function in spawned tasks, waited for in order |
| [mix-module-constant-example.cases.toml](mix-module-constant-example.cases.toml) | mix | 45 rows | a float function with an `example` on a module constant |
| [mix-for-continue-block.cases.toml](mix-for-continue-block.cases.toml) | mix | 45 rows | a float function in a `for` loop with `continue` and a block's value |
| [mix-int-match-guard.cases.toml](mix-int-match-guard.cases.toml) | mix | 7 rows | a whole-number function's result matched by literal arms and a guard |
| [mix-int-optional.cases.toml](mix-int-optional.cases.toml) | mix | 3 rows | an `Int?` result matched with `none`, and read through `?.` and `??` |
| [mix-int-fail-catch.cases.toml](mix-int-fail-catch.cases.toml) | mix | 11 rows | a whole-number function behind a `fail` that guards its contract, with `catch` |
| [mix-int-spawn-wait.cases.toml](mix-int-spawn-wait.cases.toml) | mix | 11 rows | a whole-number function in spawned tasks, waited for in order |
| [mix-int-module-constant-example.cases.toml](mix-int-module-constant-example.cases.toml) | mix | 11 rows | a whole-number function with `require` and an `example` on a module constant |
| [mix-int-lambda-closure.cases.toml](mix-int-lambda-closure.cases.toml) | mix | 11 rows | a whole-number function in a lambda that keeps a copy of a local |
| [mix-int-while-break.cases.toml](mix-int-while-break.cases.toml) | mix | 8 rows | a whole-number function tested in a `while` loop that ends with `break` |
| [mix-int-record-dict.cases.toml](mix-int-record-dict.cases.toml) | mix | 11 rows | a whole-number function in a record's method, stored in a dict |
| [mix-float32-record-method.cases.toml](mix-float32-record-method.cases.toml) | mix | 2 rows | the `Float32` functions in a record's method, with `if`/`else` in a loop |
| [pi/](pi/README.md) | constant | 8 cases | π |
| [e/](e/README.md) | constant | 8 cases | Euler's number |
| [tau/](tau/README.md) | constant | 8 cases | a whole turn, 2π |
| [inf/](inf/README.md) | constant | 18 cases | infinity |
| [nan/](nan/README.md) | constant | 8 cases | NaN |
| [sqrt/](sqrt/README.md) | function | 10 cases | the square root |
| [pow/](pow/README.md) | function | 10 cases | a power of floats |
| [floor/](floor/README.md) | function | 18 cases | the whole number at or below |
| [ceil/](ceil/README.md) | function | 17 cases | the whole number at or above |
| [round/](round/README.md) | function | 12 cases | rounding, to places, half to even |
| [trunc/](trunc/README.md) | function | 10 cases | the digits after the point dropped |
| [sign/](sign/README.md) | function | 10 cases | -1.0, 0.0 or 1.0 |
| [copysign/](copysign/README.md) | function | 16 cases | one number's size with another's sign |
| [fma/](fma/README.md) | function | 15 cases | a * b + c, rounded once |
| [to-radians/](to-radians/README.md) | function | 10 cases | degrees to radians |
| [to-degrees/](to-degrees/README.md) | function | 10 cases | radians to degrees |
| [sin/](sin/README.md) | function | 10 cases | sine |
| [cos/](cos/README.md) | function | 17 cases | cosine |
| [tan/](tan/README.md) | function | 10 cases | tangent |
| [asin/](asin/README.md) | function | 16 cases | inverse sine |
| [acos/](acos/README.md) | function | 15 cases | inverse cosine |
| [atan/](atan/README.md) | function | 14 cases | inverse tangent |
| [atan2/](atan2/README.md) | function | 15 cases | the angle of a point |
| [exp/](exp/README.md) | function | 16 cases | e to a power |
| [ln/](ln/README.md) | function | 10 cases | the natural logarithm |
| [log10/](log10/README.md) | function | 10 cases | the logarithm to base 10 |
| [log2/](log2/README.md) | function | 10 cases | the logarithm to base 2 |
| [exp2/](exp2/README.md) | function | 15 cases | 2 to a power |
| [log/](log/README.md) | function | 10 cases | the logarithm to any base |
| [log1p/](log1p/README.md) | function | 10 cases | ln(1 + x), exact near 0 |
| [expm1/](expm1/README.md) | function | 15 cases | exp(x) - 1, exact near 0 |
| [cbrt/](cbrt/README.md) | function | 15 cases | the cube root |
| [hypot/](hypot/README.md) | function | 17 cases | the length of a vector |
| [remainder/](remainder/README.md) | function | 10 cases | IEEE's remainder |
| [erf/](erf/README.md) | function | 15 cases | the error function |
| [erfc/](erfc/README.md) | function | 14 cases | the complementary error function |
| [gamma/](gamma/README.md) | function | 18 cases | the gamma function |
| [lgamma/](lgamma/README.md) | function | 10 cases | the logarithm of gamma |
| [sinh/](sinh/README.md) | function | 10 cases | hyperbolic sine |
| [cosh/](cosh/README.md) | function | 15 cases | hyperbolic cosine |
| [tanh/](tanh/README.md) | function | 10 cases | hyperbolic tangent |
| [asinh/](asinh/README.md) | function | 14 cases | inverse hyperbolic sine |
| [acosh/](acosh/README.md) | function | 16 cases | inverse hyperbolic cosine |
| [atanh/](atanh/README.md) | function | 16 cases | inverse hyperbolic tangent |
| [smoothstep/](smoothstep/README.md) | function | 9 cases | a smooth step, for Float32 |
| [mix/](mix/README.md) | function | 9 cases | a point between two values, for Float32 |
| [fwidth/](fwidth/README.md) | function | 3 cases | change to the next pixel, 0 on the CPU |
| [abs/](abs/README.md) | function | 21 cases | the method `abs` as a function |
| [min/](min/README.md) | function | 11 cases | the method `min` as a function |
| [max/](max/README.md) | function | 11 cases | the method `max` as a function |
| [clamp/](clamp/README.md) | function | 19 cases | the method `clamp` as a function |
| [gcd/](gcd/README.md) | function | 15 cases | greatest common divisor |
| [lcm/](lcm/README.md) | function | 15 cases | least common multiple, an `Int?` |
| [is-prime/](is-prime/README.md) | function | 15 cases | whether a number is prime |
| [factorial/](factorial/README.md) | function | 13 cases | n! up to 20 |
| [isqrt/](isqrt/README.md) | function | 17 cases | the whole square root |
| [comb/](comb/README.md) | function | 21 cases | choices in any order, an `Int?` |
| [perm/](perm/README.md) | function | 10 cases | choices in order, an `Int?` |
| [mean/](mean/README.md) | removed | 1 case | a compile error naming `xs.mean(x => x)` |

Counts are hand-written cases plus table rows.
