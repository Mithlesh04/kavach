# set.is_full

`s.is_full() -> Bool` says whether a set with a limit, `Set<T, max: n>` or one made by `Set.capacity(n)`, holds `n` values ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md), [2.2](../../../../docs/spec/02-types/02-collections.md)). Equal values count once.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-sizes](basic-sizes.kav) | basic | positive | false, then true after an add |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs-capacity](inputs-capacity.kav) | inputs | positive | a set made by `Set.capacity` |
| n/a | types | | the item types it takes are in edges and in the group's shapes matrix |
| [nest-in-while](nest-in-while.kav) | nest | positive | the test of a `while` |
| n/a | chain | | it gives a `Bool`, which has no methods to chain |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-a-while-loop-over-a-module-constant.cases.toml](mix-a-while-loop-over-a-module-constant.cases.toml) | mix | positive, 5 rows | a `while` loop over a module constant list |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | max 0, equal values, inferred type, 0.0 and -0.0 |
| [misuse-argument](misuse-argument.kav) | misuse | negative | an argument given |
| n/a | fails | | it never fails while running |
| [recipes-pick-a-team](recipes-pick-a-team.kav) | recipes | positive | a team of three |
| [recipes-limited-beta-signups](recipes-limited-beta-signups.kav) | recipes | positive | a beta of three people and a waiting list |
| [recipes-sticker-album](recipes-sticker-album.kav) | recipes | positive | packs opened until a sticker album is full |
| n/a | stages | | the spec checks none of its values while compiling (1.8 covers operators, indexes and `unwrap`, not this method), so values known while compiling and values worked out while running give the same result in every stage |
| [conformance: a-limit-in-the-type-holds-at-most-max](../../../conformance/02-types/a-limit-in-the-type-holds-at-most-max.kav) | basic | positive | `Set.of(7, 7)` in a set of at most 2 |
| [conformance: capacity-holds-at-most-n](../../../conformance/02-types/capacity-holds-at-most-n.kav) | inputs | positive | `Set.capacity(n, first)` |
