# shared.get

`s.get()` gives the value a `Shared<T>` holds, as a copy. Inside the function of its own `update`, it gives the value from before that `update`. Spec [6.2](../../../../docs/spec/06-memory.md#62-level-2-shared-state).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-read-the-start-value](basic-read-the-start-value.kav) | basic | positive | the value it was made with |
| n/a | inputs | | takes nothing |
| [nest-in-a-template](nest-in-a-template.kav) | nest | positive | inside arithmetic in a template |
| [chain-into-list-methods](chain-into-list-methods.kav) | chain | positive | `join` and `len` on what it gives |
| [edges-empty-list](edges-empty-list.kav) | edges | positive | an empty list |
| [misuse-push-on-the-copy](misuse-push-on-the-copy.kav) | misuse | negative | `get().push(…)` changes no variable |
| [recipes-count-page-views](recipes-count-page-views.kav) | recipes | positive | tasks count views, `get` reads the total |
| n/a | stages | | a read has nothing known while compiling; reads after many tasks' updates at every core count are update's [mix-from-many-tasks.matrix.toml](../update/mix-from-many-tasks.matrix.toml) |

Already in the conformance tests ([tests/conformance/06-memory](../../../conformance/06-memory/README.md)): `shared-state-is-shared`, `update-inside-update-reads-and-changes-others` (`get` inside `update`).
