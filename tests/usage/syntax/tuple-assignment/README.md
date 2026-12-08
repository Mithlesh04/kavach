# tuple-assignment

One `=` sets several places, written as a tuple on each side: `(a, b) = (b, a)`. The right side is worked out first, then the places are set left to right.

Spec: [1.14 Tuple assignment](../../../../docs/spec/01-basics/14-tuple-assignment.md). Usage cases written from the spec; the rules themselves are checked in [tests/conformance/01-basics](../../../conformance/01-basics/).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-rotate-three](basic-rotate-three.kav) | basic | positive | One tuple assignment moves three values around with no temporary variable. |
| [forms-nested](forms-nested.kav) | forms | positive | Tuples nest on both sides of a tuple assignment. |
| [forms-tuple-value](forms-tuple-value.kav) | forms | positive | The right side may be a const that holds a tuple, not only a tuple written out. |
| [places-loop-fibonacci](places-loop-fibonacci.kav) | places | positive | Inside a loop, a tuple assignment steps two values of a sequence at once. |
| [places-while-gcd](places-while-gcd.kav) | places | positive | Inside a while loop, a tuple assignment runs Euclid's steps for the greatest common divisor. |
| [mix-swap-list-items-in-loop](mix-swap-list-items-in-loop.kav) | mix | positive | One pass of a bubble sort swaps neighbouring list items with tuple assignment inside an if. |
| [misuse-parameter-place](misuse-parameter-place.kav) | misuse | negative | A parameter can't be a place in a tuple assignment, as it can't be given a value with `=`. |
| [recipes-order-a-span](recipes-order-a-span.kav) | recipes | positive | Two ends given in either order are put low first with one tuple assignment. |
| [stages-known-values-stay-known](stages-known-values-stay-known.kav) | stages | negative | a let set by a tuple assignment of known values stays known (1.14) |
