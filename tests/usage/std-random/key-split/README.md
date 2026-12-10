# std.random.Key.split

`key.split(n: Int) -> [Key]`: `n` new keys, each unlike `key` and the others, made with Threefry; `n` is from 0 to 2^32 (a `require`). Spec [14.15](../../../../docs/spec/14-standard-library/15-random.md#keys).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-three-keys](basic-three-keys.kav) | basic | positive | three different keys, none the parent |
| [forms-named-count](forms-named-count.kav) | forms | positive | `n:` by name |
| n/a | layout | | made by the tool from other cases |
| [inputs-a-count-from-a-variable](inputs-a-count-from-a-variable.kav) | inputs | positive | a variable, a length |
| n/a | types | | it takes `Int` and gives `[Key]` only |
| [nest-index-the-keys](nest-index-the-keys.kav) | nest | positive | indexed in a comparison |
| [chain-one-draw-for-each](chain-one-draw-for-each.kav) | chain | positive | `map` to draws that repeat |
| [places-a-module-constant](places-a-module-constant.kav) | places | positive | a module constant |
| [mix-one-task-per-key](mix-one-task-per-key.kav) | mix | positive | one `spawn cores` task per key |
| [mix-with-other-features.matrix.toml](mix-with-other-features.matrix.toml) | mix | positive, 9 combinations | `for` with `enumerate`, a list pattern, a dict, tasks, errors, `match` with a guard, a module constant, a closure, `find` with `if let` |
| [edges-none-and-one](edges-none-and-one.kav) | edges | positive | 0 and 1 keys |
| [misuse-no-count](misuse-no-count.kav) | misuse | negative | no count |
| [fails-a-negative-count](fails-a-negative-count.kav) | fails | failure | -1 |
| [recipes-one-key-per-worker](recipes-one-key-per-worker.kav) | recipes | positive | a key for each worker of a job |
| [recipes-keys-for-three-jobs](recipes-keys-for-three-jobs.kav) | recipes | positive | three different keys for three jobs |
| [recipes-a-die-roll-for-each-player](recipes-a-die-roll-for-each-player.kav) | recipes | positive | a die roll per player from split keys |
| [stages-a-known-negative-count](stages-a-known-negative-count.kav) | stages | negative | -1 known while compiling is refused; worked out while running it panics ([fails-a-negative-count](fails-a-negative-count.kav)) |

Keys unlike each other and unlike `fold`'s, and Threefry's exact keys: conformance [random-split-and-fold-give-new-keys](../../../conformance/14-standard-library/random-split-and-fold-give-new-keys.kav), [random-keys-draw-from-threefry](../../../conformance/14-standard-library/random-keys-draw-from-threefry.kav).
