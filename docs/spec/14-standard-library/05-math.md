# 14.5 std.math

| Name | Gives |
|---|---|
| `math.pi`, `math.e` | The constants, as `Float` |
| `math.tau` | `2 * pi`, a whole turn in radians, as a `Float` |
| `math.inf`, `math.nan` | Infinity and `NaN`, as `Float`s: `-math.inf` is minus infinity. `NaN` equals nothing, itself too (1.8), so test for it with `x.is_nan()` (14.2) |
| `math.sqrt(x)`, `math.pow(x, y)` | For `Float` or `Float32`, giving the same type; a `Float32` is worked out as a `Float` and rounded once |
| `math.floor(x)`, `math.ceil(x)`, `math.round(x)` | The same; `round` rounds halves away from zero |
| `math.round(x, places)` | For `Float` or `Float32`: `x` rounded to `places` digits after the point, a half away from zero, as `round` rounds: `round(3.14159, 2)` is `3.14`. It rounds the exact value `x` holds, then gives the float nearest the result, rounded once to `x`'s type. A float holds most decimals only nearly: `2.675` is held as a little less, so `round(2.675, 2)` is `2.67`; a `Decimal` and `d.round(places)` (14.2) round amounts as written. `places` below 0 breaks its `require places >= 0`, as for a `Decimal`: a panic |
| `math.round(x, even: true)`, `math.round(x, places, even: true)` | For `Float` or `Float32`: `x` rounded as above, but a half goes to the even neighbour, the bankers' rule, as `d.round_even(places)` rounds a `Decimal` (14.2): `round(2.5, even: true)` is `2.0`, `round(3.5, even: true)` is `4.0`, `round(-2.5, even: true)` is `-2.0`, and `round(0.125, 2, even: true)` is `0.12`. It too rounds the exact value `x` holds, so only a half that `x` holds exactly is a tie. `even: false`, the default, rounds a half away from zero |
| `math.trunc(x)` | The same: `x` with its digits after the point dropped, toward zero: `trunc(-2.7)` is `-2.0`, where `floor(-2.7)` is `-3.0` |
| `math.sign(x)` | The same: `-1.0`, `0.0` or `1.0`, as `x` is below, at or above zero, as WGSL's `sign`: both zeros give `0.0`, and `NaN` gives `NaN` |
| `math.copysign(x, y)` | The same: `x`'s size with `y`'s sign, a zero's sign too: `copysign(3.0, -0.0)` is `-3.0` |
| `math.fma(a, b, c)` | The same: `a * b + c`, rounded once instead of twice, as the processor's fused multiply-add: `fma(0.1, 10.0, -1.0)` is `5.551115123125783e-17`, where `0.1 * 10.0 - 1.0` is `0.0` |
| `math.to_radians(x)`, `math.to_degrees(x)` | The same: an angle in degrees as radians, and back, by one multiplication by `pi / 180` or `180 / pi`: `to_degrees(math.pi)` is `180.0` |
| `math.sin(x)`, `math.cos(x)`, `math.tan(x)` | The same, for an angle `x` in radians: `math.sin(math.pi / 2.0)` is `1.0` |
| `math.asin(x)`, `math.acos(x)`, `math.atan(x)` | The same: the angle, in radians, whose sine, cosine or tangent is `x`; `asin` and `acos` of a number past -1 to 1 is `NaN` |
| `math.atan2(y, x)` | The same: the angle, in radians from -π to π, of the point `(x, y)` from the x axis, as `atan(y / x)` in the right quarter |
| `math.exp(x)`, `math.ln(x)` | The same: `e` to the power `x`, and the natural logarithm; `ln` of 0 is minus infinity, of a negative number `NaN` |
| `math.log10(x)` | The same: the logarithm to base 10; `log10(1000.0)` is `3.0`; of 0 it is minus infinity and of a negative number `NaN`, as for `ln`, and so for `log2` and `log` |
| `math.cbrt(x)` | The same: the cube root, of a negative number too: `cbrt(-8.0)` is `-2.0` |
| `math.hypot(x, y)` | The same: `sqrt(x * x + y * y)`, the length of the vector `(x, y)`, without the squares overflowing or vanishing on the way |
| `math.remainder(x, y)` | The same: IEEE's remainder, `x - n * y` with `n` the whole number nearest `x / y` (an even one at a tie), so it lies between `-y / 2` and `y / 2`; unlike `%`, which keeps `x`'s sign |
| `math.erfc(x)` | The same: the complementary error function, `1 - erf(x)`, exact even where `erf(x)` is near 1 |
| `math.lgamma(x)` | The same: the natural logarithm of the absolute value of the gamma function, so `lgamma(n + 1.0)` is `ln(n!)` without `n!` overflowing |
| `math.log2(x)`, `math.exp2(x)` | The same: the logarithm to base 2, and 2 to the power `x`: `log2(8.0)` is `3.0`, `exp2(10.0)` is `1024.0` |
| `math.log(x, base)` | The same: the logarithm to base `base`. Base 2 and base 10 give `log2(x)` and `log10(x)`; any other base is `ln(x) / ln(base)`, three roundings, so it may be two units in the last place off: `log(1024.0, 2.0)` is `10.0`, `log(243.0, 3.0)` is `5.0` |
| `math.log1p(x)`, `math.expm1(x)` | The same: `ln(1 + x)` and `exp(x) - 1`, exact for an `x` near 0, where `1 + x` would lose its digits: `log1p(1e-20)` is `1e-20`, where `ln(1.0 + 1e-20)` is `0.0` |
| `math.erf(x)` | The same: the error function, `1 - erfc(x)`, from -1 to 1: `erf(0.0)` is `0.0` |
| `math.gamma(x)` | The same: the gamma function, `(x - 1)!` for a whole `x`: `gamma(5.0)` is `24.0`. At a zero it is infinity with the zero's sign, at a negative whole number `NaN`, and above about 171.6 infinity |
| `math.nextafter(x, y)` | For `Float`: the next float after `x` on the way to `y`, and `y` itself when the two are equal: `nextafter(1.0, 2.0)` is `1.0000000000000002`. `NaN` when either is `NaN` |
| `math.ulp(x)` | For `Float`: the unit in the last place, the gap from the size of `x` to the next float above it: `ulp(1.0)` is `2.220446049250313e-16`, `ulp(0.0)` is `5e-324`. For the largest float it is the gap below it, for an infinity infinity, and for `NaN` `NaN` |
| `math.frexp(x)` | For `Float`: its two parts, `(fraction: Float, exponent: Int)`, with `x` equal to `fraction * 2 ** exponent` and the fraction's size from `0.5` up to, not including, `1.0`: `frexp(8.0)` is `(fraction: 0.5, exponent: 4)`. For a zero, an infinity or `NaN` the fraction is `x` and the exponent 0 |
| `math.ldexp(x, exponent)` | For `Float`, with an `Int` exponent: `x * 2 ** exponent`, rounded once, so it puts `frexp`'s parts together again: `ldexp(0.5, 4)` is `8.0`. Past the largest float it is an infinity, and below the smallest a zero, with `x`'s sign |
| `math.sinh(x)`, `math.cosh(x)`, `math.tanh(x)` | The same: the hyperbolic sine, cosine and tangent, `(exp(x) - exp(-x)) / 2`, `(exp(x) + exp(-x)) / 2` and their quotient: `cosh(0.0)` is `1.0`, and `tanh` nears 1 and -1 far out |
| `math.asinh(x)`, `math.acosh(x)`, `math.atanh(x)` | The same: their inverses: `asinh(sinh(1.0))` is `1.0`. `acosh` of a number below 1 and `atanh` of one past -1 to 1 are `NaN`; `atanh(1.0)` is infinity |
| `math.smoothstep(edge0, edge1, x)` | For `Float32`, as a `gpu fn` (15.1): 0 at `edge0` and below, 1 at `edge1` and above, and a smooth step between, `t * t * (3 - 2 * t)` for `t` the part of the way from `edge0` to `edge1`, kept from 0 to 1: `smoothstep(0.0, 1.0, 0.5)` is `0.5` |
| `math.mix(a, b, t)` | For `Float32`, as a `gpu fn`: the point `t` of the way from `a` to `b`, `a + (b - a) * t` |
| `math.fwidth(x)` | For `Float32`, in a `gpu fragment fn` only: how much `x` changes to the next pixel across and down, on the GPU (15.3); 0 on the CPU. Called anywhere else it is a compile error (`gpu`, 13.6) |
| `math.abs(x)`, `math.min(a, b)`, `math.max(a, b)`, `math.clamp(x, lo, hi)` | The methods `x.abs()`, `a.min(b)`, `a.max(b)` and `x.clamp(lo, hi)` (14.2) written as functions: for every number type they take, and the same in every way, overflow, `NaN` and contracts too: `math.abs(-3)` is `3`, `math.min(2.5, 1.0)` is `1.0`, `math.clamp(15, 0, 10)` is `10`. A `gpu fn` may call them on its numbers, as it may the methods (15.1) |
| `math.gcd(a, b)`, `math.lcm(a, b)` | Greatest common divisor and least common multiple of `Int`s; `lcm` is an `Int?`, `none` when it doesn't fit in `Int`. `gcd(0, 0)` is `0`, and `lcm(0, n)` is `0`. Both require `a` and `b` to be 0 or more: a negative one breaks a contract |
| `math.is_prime(n)` | Whether `n` is a prime number; `false` for 0, 1 and every negative number |
| `math.factorial(n)` | `n!`, for `n` from 0 to 20 (larger values don't fit in `Int`). Any other `n` breaks its `require`: `factorial(-1)` panics |
| `math.isqrt(n)` | For an `Int` not below 0: the whole square root, the largest whole number whose square is at most `n`: `isqrt(17)` is `4`. It is worked out in whole numbers, so it is exact for every `Int`, even past the 53 bits a `Float` holds exactly. A negative `n` breaks its contract: a panic |
| `math.comb(n, k)`, `math.perm(n, k)` | For `Int`s not below 0, as an `Int?`: the ways to choose `k` of `n` things, in any order and in order: `comb(5, 2)` is `10`, `perm(5, 2)` is `20`; 0 when `k` is above `n`. A result that doesn't fit in `Int` is `none`, as for `lcm`: `comb(67, 33)` is `none`. A negative `n` or `k` breaks a contract |

The names in the table are the parameters' names, for named arguments (3.2): `math.atan2(y: 1.0, x: 0.0)`, `math.round(2.345, places: 2)`, `math.comb(n: 5, k: 2)`.

A call whose values are known while compiling (1.8) and break a function's `require` always fails, so it is a compile error (`always-fails`, 7.7). The same call with a value worked out while running panics.

```kavach
math.isqrt(-4)          // error: always-fails
math.comb(5, -1)        // error: always-fails
math.factorial(21)      // error: always-fails
math.round(2.5, -1)     // error: always-fails
```

The average of a list is a list method, `xs.mean(x => x)` (14.2); `math.mean(xs)` is a compile error (`not-kavach`, 13.6) that names it ([decision 0135](../../decisions/0135-tables-and-grouping.md)).

What other languages' `math` has and Kavach writes another way is the same compile error, naming what to write:

| Elsewhere | In Kavach |
|---|---|
| `math.fsum(xs)` | `xs.sum(x => x)`, which adds floats exactly and rounds once (14.2) |
| `math.prod(xs)` | `xs.fold(1, (a, b) => a * b)`, or for floats `xs.fold(1.0, (a, b) => a * b)` |
| `math.dist(p, q)` | `math.hypot(x2 - x1, y2 - y1)`, or a vector's `distance` (14.28) |
| `math.isclose(x, y)` | `x.near(y)`, or `test.is_close` for other tolerances (14.7) |
| `math.isnan(x)`, `math.isinf(x)`, `math.isfinite(x)` | `x.is_nan()`, `x.is_infinite()`, `x.is_finite()` |
| `math.fabs(x)`, `math.fmod(x, y)` | `x.abs()`, `x % y` |

`sqrt`, `floor`, `ceil`, `round`, `trunc`, `sign`, `copysign`, `nextafter`, `ulp`, `frexp`, `ldexp`, `fma`, `to_radians` and `to_degrees` are exact: each gives the exact result rounded once (for `to_radians` and `to_degrees`, of their one multiplication), and `round(x, places)` and `round(x, even: true)` are exact as their rows say. The others (`pow`, `sin` to `atan2`, `exp`, `ln`, `log10` to `lgamma`, `log2` to `gamma`, `sinh` to `atanh`) are Kavach's own code, the same on every system, interpreted or native, so each gives the same bits everywhere (2.1, [decision 0122](../../decisions/0122-floats-give-the-same-bits-everywhere.md)); each is within one unit in the last place of the exact result, but for `erfc` far out (its results below about `1e-80`) and `log(x, base)` to another base, within two, `gamma` within ten, and `lgamma` near the numbers below -2 where it is 0, where every C library also misses by a dozen units or more (measured on about 900 numbers each against `long double` results on Linux; a maintainer kept these limits, 2026-12-10).

A whole number written alone fits these functions of floats (2.1): `math.sqrt(4)` is `2.0`, and `math.pow(x, 2)` has `x`'s type. A whole-number variable doesn't: write `math.sqrt(Float(n))`.

**On the GPU.** A `gpu fn` (15.1) may call these on `Float32`, besides `sqrt` to `ln`: `log2`, `exp2`, `sinh` to `atanh`, `trunc`, `sign`, `fma`, `to_radians` and `to_degrees`. As for the others (15.1), the GPU's results may differ from the CPU's in the last bits. `log`, `log1p`, `expm1`, `erf`, `gamma`, `copysign`, `nextafter`, `ulp`, `frexp`, `ldexp`, `round(x, places)` and `round(x, even: true)` are for the CPU only: WGSL has no such functions, so a `gpu fn` that calls one is a compile error.
