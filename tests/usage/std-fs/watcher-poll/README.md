# std.fs.Watcher.poll

`w.poll() -> [FileChange]` gives the changes that came since the last call to a watcher from `fs.watch`, without waiting; empty when none did. Each path comes once, in the order of its first change, with the kind of its last ([spec 14.3, Watching for changes](../../../../docs/spec/14-standard-library/03-fs.md#watching-for-changes)). When a change arrives depends on the system, so these cases check only what holds when nothing changes; the conformance tests wait for real changes.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-empty-when-nothing-changed](basic-empty-when-nothing-changed.kav) | basic | positive | `[]`, each time it is called |
| n/a | forms | | it takes no argument: there is one way to write it |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | inputs | | it takes no argument |
| [types-a-list-of-file-changes](types-a-list-of-file-changes.kav) | types | positive | held in a `[FileChange]` |
| [nest-count-in-a-template](nest-count-in-a-template.kav) | nest | positive | inside a template |
| [chain-filter-then-map](chain-filter-then-map.kav) | chain | positive | straight into `filter` and `map` |
| [watch: chain-poll-is-empty](../watch/chain-poll-is-empty.kav) | chain | positive | straight into `is_empty` |
| [places-in-a-frame-loop](places-in-a-frame-loop.kav) | places | positive | once per frame in a loop |
| [mix-match-on-each-kind](mix-match-on-each-kind.kav) | mix | positive | each change's kind in a `match` |
| [edges-a-watched-file](edges-a-watched-file.kav) | edges | positive | a watcher of one file |
| [conformance: fs-watch-hears-a-removed-file](../../../conformance/14-standard-library/fs-watch-hears-a-removed-file.kav) | edges | positive | a change is heard once, with its last kind |
| [misuse-a-time-to-wait](misuse-a-time-to-wait.kav) | misuse | negative | a time to wait given to `poll` |
| n/a | fails | | `poll` never fails; a missing path fails in `fs.watch` ([conformance](../../../conformance/14-standard-library/fs-watch-a-missing-path-is-not-found.kav)) |
| [recipes-rebuild-only-on-a-save](recipes-rebuild-only-on-a-save.kav) | recipes | positive | a dev tool rebuilds only when a source changed |
| [watch: recipes-reload-only-what-changed](../watch/recipes-reload-only-what-changed.kav) | recipes | positive | a frame loop reloads only what changed |
| [watch: stages-fake-disk-sees-no-changes](../watch/stages-fake-disk-sees-no-changes.kav) | stages | positive | under `kavach test` the disk in memory gives no changes, even after writes |
| [conformance: fs-watch-sees-no-changes-under-test](../../../conformance/14-standard-library/fs-watch-sees-no-changes-under-test.kav) | stages | positive | the same, checked by the conformance tests |
