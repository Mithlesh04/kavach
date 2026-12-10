# std.random.Key.fold

`key.fold(i: Int) -> Key`: the key for the number `i`, from 0 up to 2^32 (a `require`): a step, a layer, an item, a task. `key.split(n)[j]` and `key.fold(j)` are different keys. Spec [14.15](../../../../docs/spec/14-standard-library/15-random.md#keys).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-key-for-a-step](basic-a-key-for-a-step.kav) | basic | positive | the same each time, unlike its parent |
| [forms-named-number](forms-named-number.kav) | forms | positive | `i:` by name |
| n/a | layout | | made by the tool from other cases |
| [inputs-a-loop-variable](inputs-a-loop-variable.kav) | inputs | positive | one key per step |
| n/a | types | | it takes `Int` and gives `Key` only |
| [nest-in-a-lambda](nest-in-a-lambda.kav) | nest | positive | inside `map` |
| [chain-fold-twice](chain-fold-twice.kav) | chain | positive | `fold`, `fold`, `uniform` |
| [places-inside-spawned-tasks](places-inside-spawned-tasks.kav) | places | positive | one `spawn cores` task per step |
| [mix-keys-in-a-dict](mix-keys-in-a-dict.kav) | mix | positive | keys kept in a dict |
| [mix-with-other-features.matrix.toml](mix-with-other-features.matrix.toml) | mix | positive, 9 combinations | a `for` loop over a range, `continue`, a generic function with a `Number` bound, a record method, optionals, `match` with a guard, errors, tasks, a tuple |
| [edges-fold-and-split-differ](edges-fold-and-split-differ.kav) | edges | positive | against `split`; 0 and 2^32 - 1 |
| [misuse-a-name-for-a-number](misuse-a-name-for-a-number.kav) | misuse | negative | text is refused |
| [fails-a-negative-number](fails-a-negative-number.kav) | fails | failure | -1 |
| [recipes-noise-for-each-pixel](recipes-noise-for-each-pixel.kav) | recipes | positive | noise for each pixel of an image |
| [recipes-a-key-for-each-batch](recipes-a-key-for-each-batch.kav) | recipes | positive | a key per epoch and batch |
| [recipes-users-in-a-trial](recipes-users-in-a-trial.kav) | recipes | positive | users picked for a trial by their id |
| [stages-a-known-negative-number](stages-a-known-negative-number.kav) | stages | negative | -1 known while compiling is refused; worked out while running it panics ([fails-a-negative-number](fails-a-negative-number.kav)) |
