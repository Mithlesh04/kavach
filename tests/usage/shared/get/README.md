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
| [recipes-total-words-of-documents](recipes-total-words-of-documents.kav) | recipes | positive | word counts added by tasks, read at the end |
| [recipes-settings-before-and-after](recipes-settings-before-and-after.kav) | recipes | positive | a copy read before a task's change keeps the old value |
| n/a | stages | | a read has nothing known while compiling; reads after many tasks' updates at every core count are update's [mix-from-many-tasks.matrix.toml](../update/mix-from-many-tasks.matrix.toml) |
| n/a | forms | | one way to write it: a method call |
| n/a | layout | | made by the tool from the other cases |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | a `Shared` of each built-in value type, `const` or `let` |
| n/a | places | | a method call goes wherever its `Shared` does; update's [mix-from-many-tasks.matrix.toml](../update/mix-from-many-tasks.matrix.toml) runs it in tasks of every spawn kind |
| [mix.cases.toml](mix.cases.toml) | mix | positive, 7 rows | as a guarded `match` subject, a record field, an optional with `?.` and `??`, in a `map` lambda, after tasks with `within`, counters in a dict, a `while` condition |
| n/a | fails | | it never fails: a read, which inside its own `update` gives the value from before (6.2) |

Already in the conformance tests ([tests/conformance/06-memory](../../../conformance/06-memory/README.md)): `shared-state-is-shared`, `update-inside-update-reads-and-changes-others` (`get` inside `update`).
