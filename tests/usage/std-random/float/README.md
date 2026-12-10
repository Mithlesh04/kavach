# std.random.float

`random.float() -> Float uses Random`: a number from `0.0` up to, not including, `1.0`. Spec [14.15](../../../../docs/spec/14-standard-library/15-random.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-below-one](basic-below-one.kav) | basic | positive | in `0.0 ..< 1.0` |
| n/a | forms | | one way to write it: a call with no arguments |
| n/a | layout | | made by the tool from other cases |
| n/a | inputs | | it takes no arguments |
| n/a | types | | it gives `Float` only |
| [nest-scaled-in-a-comparison](nest-scaled-in-a-comparison.kav) | nest | positive | scaled inside a comparison |
| [chain-seeded-draws-repeat](chain-seeded-draws-repeat.kav) | chain | positive | draws under a seed repeat |
| [places-inside-a-spawned-task](places-inside-a-spawned-task.kav) | places | positive | in a `spawn` |
| [mix-count-in-a-for-loop](mix-count-in-a-for-loop.kav) | mix | positive | counted in a `for` loop |
| [edges-a-thousand-draws](edges-a-thousand-draws.kav) | edges | positive | never 1.0 |
| [misuse-a-range-as-arguments](misuse-a-range-as-arguments.kav) | misuse | negative | a range given as arguments |
| n/a | fails | | the spec names no failure: it always gives a number |
| [recipes-a-one-in-ten-discount](recipes-a-one-in-ten-discount.kav) | recipes | positive | a discount for one visitor in ten |
| [recipes-estimate-pi-from-a-seed](recipes-estimate-pi-from-a-seed.kav) | recipes | positive | pi estimated from seeded points |
| [recipes-send-most-requests-to-the-primary](recipes-send-most-requests-to-the-primary.kav) | recipes | positive | requests split between two servers, each counted |
| n/a | stages | | no arguments and no contract: every stage gives the same |
