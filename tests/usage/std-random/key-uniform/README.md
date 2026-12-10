# std.random.Key.uniform

`key.uniform<T: Floating>() -> T`: a number from `0.0` up to, not including, `1.0`, made exactly from the key's first words. Every draw starts at the beginning of its key's numbers, so two draws from one key are equal. Spec [14.15](../../../../docs/spec/14-standard-library/15-random.md#keys).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-below-one](basic-below-one.kav) | basic | positive | in `0.0 ..< 1.0` |
| n/a | forms | | one way to write it: `key.uniform<T>()` |
| n/a | layout | | made by the tool from other cases |
| n/a | inputs | | it takes no arguments; its type argument is under `types` |
| [types-float-and-float32](types-float-and-float32.kav) | types | positive | `Float` and `Float32` |
| [nest-two-draws-from-one-key](nest-two-draws-from-one-key.kav) | nest | positive | one key, one draw |
| [chain-after-split](chain-after-split.kav) | chain | positive | `split`, then `uniform` |
| [places-a-public-function-without-random](places-a-public-function-without-random.kav) | places | positive | a `pub fn` with no `uses` |
| [mix-in-an-if-expression](mix-in-an-if-expression.kav) | mix | positive | in an `if` condition |
| [mix-with-other-features.matrix.toml](mix-with-other-features.matrix.toml) | mix | positive, 11 combinations | `if`, `match` with guards, `for` with `continue`, `while` with `break`, collections, a record and a union, errors, optionals, a closure, a `Shared` total, a task |
| [edges-a-thousand-keys](edges-a-thousand-keys.kav) | edges | positive | never 1.0 |
| [misuse-a-whole-number-type](misuse-a-whole-number-type.kav) | misuse | negative | `uniform<Int>` |
| n/a | fails | | the spec names no failure: every key gives a number |
| [recipes-a-dropout-mask](recipes-a-dropout-mask.kav) | recipes | positive | a dropout mask for training |
| [recipes-noise-on-a-sensor](recipes-noise-on-a-sensor.kav) | recipes | positive | noise within half a degree |
| [recipes-a-b-test-buckets](recipes-a-b-test-buckets.kav) | recipes | positive | users split into A and B |
| n/a | stages | | no arguments and no contract; the `Random` fake doesn't change keyed draws, so every stage gives the same |

The range and the exact bits: conformance [random-key-uniform-stays-below-one](../../../conformance/14-standard-library/random-key-uniform-stays-below-one.kav), [random-keys-draw-from-threefry](../../../conformance/14-standard-library/random-keys-draw-from-threefry.kav).
