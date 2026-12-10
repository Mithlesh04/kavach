# std.random.bool

`random.bool() -> Bool uses Random`: `true` or `false`, each half the time. Spec [14.15](../../../../docs/spec/14-standard-library/15-random.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-coin](basic-a-coin.kav) | basic | positive | one of the two |
| n/a | forms | | one way to write it: a call with no arguments |
| n/a | layout | | made by the tool from other cases |
| n/a | inputs | | it takes no arguments |
| n/a | types | | it gives `Bool` only |
| [nest-in-an-if-expression](nest-in-an-if-expression.kav) | nest | positive | chooses a branch |
| [chain-seeded-flips-repeat](chain-seeded-flips-repeat.kav) | chain | positive | flips under a seed repeat |
| [places-in-a-test-block](places-in-a-test-block.kav) | places | positive | in a `test` block, with the `Random` fake |
| [mix-flip-until-heads](mix-flip-until-heads.kav) | mix | positive | in a `while` condition |
| n/a | edges | | no arguments and two results; how often each comes is a probability, not a fixed output |
| [misuse-a-chance-as-an-argument](misuse-a-chance-as-an-argument.kav) | misuse | negative | a chance given as an argument |
| n/a | fails | | the spec names no failure |
| [recipes-who-starts-the-game](recipes-who-starts-the-game.kav) | recipes | positive | a coin toss picks the first player |
| [recipes-a-hundred-coin-flips](recipes-a-hundred-coin-flips.kav) | recipes | positive | heads and tails of a hundred flips add up |
| [recipes-a-true-or-false-quiz-key](recipes-a-true-or-false-quiz-key.kav) | recipes | positive | a seeded answer key scored two ways |
| n/a | stages | | no arguments and no contract: every stage gives the same |
